// SPDX-License-Identifier: GPL-3.0-or-later

use crate::audio::{self, AudioDevice};
use crate::autostart;
use crate::display::{self, CapturedDisplayConfig, ResolutionModes};
use crate::hotkeys::HotkeyManager;
use crate::icons;
use crate::profile::{
    self, AppSettings, CloseBehavior, DisplayProfile, HotkeyBinding, MonitorSummary,
};
use crate::tray::TrayManager;
use crossbeam_channel::Receiver;
use eframe::egui::{
    self, Align, Color32, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily,
    FontId, Key, Layout, Margin, Pos2, Rect, ResizeDirection, RichText, Sense, Stroke, StrokeKind,
    Vec2, ViewportCommand,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum AppEvent {
    ShowWindow,
    QuickSave,
    SoloPrimary,
    ExtendAll,
    CloneAll,
    DisplayTopologyChanged,
    ApplyProfileById(String),
    TurnOffMonitors,
    QuitApp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SettingsTab {
    General,
    Hotkeys,
    Appearance,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum HotkeyTarget {
    Profile(String),
    NextProfile,
    TurnOffMonitors,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ViewSelection {
    LiveState,
    Profile(String),
}

struct ToastMessage {
    text: String,
    is_error: bool,
    expires_at: Instant,
}

struct PendingRevert {
    previous_config: CapturedDisplayConfig,
    deadline: Instant,
}

#[derive(Clone, Copy)]
struct Palette {
    light: bool,
    bg_desk: Color32,
    bg_workspace: Color32,
    bg_chrome: Color32,
    bg_elevated: Color32,
    bg_hover: Color32,
    bg_row_active: Color32,
    hairline: Color32,
    ink_primary: Color32,
    ink_secondary: Color32,
    ink_muted: Color32,
    accent: Color32,
    danger: Color32,
}

const ACCENT_PRESETS: &[(&str, &str, Color32, Color32)] = &[
    ("orange", "Naranja", Color32::from_rgb(232, 106, 51), Color32::from_rgb(212, 85, 32)),
    ("amber", "Ámbar", Color32::from_rgb(217, 155, 38), Color32::from_rgb(180, 120, 16)),
    ("gold", "Oro", Color32::from_rgb(234, 179, 8), Color32::from_rgb(161, 120, 0)),
    ("lime", "Lima", Color32::from_rgb(132, 204, 22), Color32::from_rgb(77, 138, 12)),
    ("emerald", "Verde", Color32::from_rgb(47, 179, 128), Color32::from_rgb(24, 145, 98)),
    ("teal", "Turquesa", Color32::from_rgb(20, 184, 166), Color32::from_rgb(13, 148, 136)),
    ("cobalt", "Cobalto", Color32::from_rgb(74, 134, 232), Color32::from_rgb(45, 104, 204)),
    ("indigo", "Índigo", Color32::from_rgb(99, 102, 241), Color32::from_rgb(79, 70, 229)),
    ("violet", "Violeta", Color32::from_rgb(168, 85, 247), Color32::from_rgb(126, 34, 206)),
    ("magenta", "Magenta", Color32::from_rgb(236, 72, 153), Color32::from_rgb(190, 24, 93)),
    ("crimson", "Carmesí", Color32::from_rgb(217, 75, 90), Color32::from_rgb(190, 48, 64)),
    ("silver", "Plata", Color32::from_rgb(161, 161, 170), Color32::from_rgb(82, 82, 91)),
];

fn parse_hex_color(s: &str) -> Option<Color32> {
    let hex = s.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Color32::from_rgb(r, g, b))
}

impl Palette {
    fn from_settings(s: &AppSettings) -> Self {
        let custom = parse_hex_color(&s.accent_color);
        let (_, _, dark_acc, light_acc) = ACCENT_PRESETS
            .iter()
            .find(|(k, _, _, _)| *k == s.accent_color)
            .copied()
            .unwrap_or(ACCENT_PRESETS[0]);
        let chosen_dark = custom.unwrap_or(dark_acc);
        let chosen_light = custom.unwrap_or(light_acc);

        if s.light_mode {
            Self {
                light: true,
                bg_desk: Color32::from_rgb(232, 230, 224),
                bg_workspace: Color32::from_rgb(244, 243, 239),
                bg_chrome: Color32::from_rgb(252, 252, 250),
                bg_elevated: Color32::from_rgb(255, 255, 255),
                bg_hover: Color32::from_rgb(234, 232, 226),
                bg_row_active: Color32::from_rgb(236, 234, 228),
                hairline: Color32::from_rgb(216, 214, 207),
                ink_primary: Color32::from_rgb(24, 24, 27),
                ink_secondary: Color32::from_rgb(82, 82, 91),
                ink_muted: Color32::from_rgb(113, 113, 122),
                accent: chosen_light,
                danger: Color32::from_rgb(196, 52, 52),
            }
        } else {
            Self {
                light: false,
                bg_desk: Color32::from_rgb(14, 14, 16),
                bg_workspace: Color32::from_rgb(18, 18, 21),
                bg_chrome: Color32::from_rgb(23, 23, 26),
                bg_elevated: Color32::from_rgb(30, 30, 34),
                bg_hover: Color32::from_rgb(38, 38, 44),
                bg_row_active: Color32::from_rgb(34, 34, 39),
                hairline: Color32::from_rgb(38, 38, 44),
                ink_primary: Color32::from_rgb(236, 234, 228),
                ink_secondary: Color32::from_rgb(155, 153, 146),
                ink_muted: Color32::from_rgb(112, 110, 104),
                accent: chosen_dark,
                danger: Color32::from_rgb(214, 69, 69),
            }
        }
    }
}

pub struct DisplayDeckApp {
    pub shared_profiles: Arc<Mutex<Vec<DisplayProfile>>>,
    pub shared_settings: Arc<Mutex<AppSettings>>,
    pub settings: AppSettings,
    pub live_config: Option<CapturedDisplayConfig>,
    pub hotkey_manager: Option<HotkeyManager>,
    pub tray_manager: Option<TrayManager>,
    pub event_rx: Receiver<AppEvent>,
    pub window_visible: Arc<AtomicBool>,
    pub last_applied_profile_id: Arc<Mutex<Option<String>>>,
    pub should_quit: bool,

    palette: Palette,
    selection: ViewSelection,
    working_monitors: Vec<MonitorSummary>,
    selected_monitor_idx: Option<usize>,
    has_unsaved_edits: bool,
    dragging_monitor_idx: Option<usize>,
    drag_origin_world: (i32, i32),
    drag_origin_pointer: Pos2,
    available_modes_cache: HashMap<String, Vec<ResolutionModes>>,
    audio_devices_cache: Vec<AudioDevice>,

    creating_profile: bool,
    new_profile_name: String,
    rename_buffer: String,
    focus_rename_next: bool,

    show_settings_modal: bool,
    settings_tab: SettingsTab,
    show_close_modal: bool,
    remember_close_choice: bool,
    hotkey_modal_target: Option<HotkeyTarget>,
    hotkey_draft: HotkeyBinding,
    hotkey_listening: bool,

    pending_revert: Option<PendingRevert>,
    toast: Option<ToastMessage>,
}

const HOTKEY_CHOICES: &[(&str, &str)] = &[
    ("Digit1", "1"),
    ("Digit2", "2"),
    ("Digit3", "3"),
    ("Digit4", "4"),
    ("Digit5", "5"),
    ("Digit6", "6"),
    ("Digit7", "7"),
    ("Digit8", "8"),
    ("Digit9", "9"),
    ("Digit0", "0"),
    ("F1", "F1"),
    ("F2", "F2"),
    ("F3", "F3"),
    ("F4", "F4"),
    ("F5", "F5"),
    ("F6", "F6"),
    ("F7", "F7"),
    ("F8", "F8"),
    ("F9", "F9"),
    ("F10", "F10"),
    ("F11", "F11"),
    ("F12", "F12"),
    ("KeyA", "A"),
    ("KeyB", "B"),
    ("KeyC", "C"),
    ("KeyD", "D"),
    ("KeyE", "E"),
    ("KeyF", "F"),
    ("KeyG", "G"),
    ("KeyH", "H"),
    ("KeyI", "I"),
    ("KeyJ", "J"),
    ("KeyK", "K"),
    ("KeyL", "L"),
    ("KeyM", "M"),
    ("KeyN", "N"),
    ("KeyO", "O"),
    ("KeyP", "P"),
    ("KeyQ", "Q"),
    ("KeyR", "R"),
    ("KeyS", "S"),
    ("KeyT", "T"),
    ("KeyU", "U"),
    ("KeyV", "V"),
    ("KeyW", "W"),
    ("KeyX", "X"),
    ("KeyY", "Y"),
    ("KeyZ", "Z"),
    ("Numpad1", "Num 1"),
    ("Numpad2", "Num 2"),
    ("Numpad3", "Num 3"),
    ("Numpad4", "Num 4"),
    ("Numpad5", "Num 5"),
    ("Numpad6", "Num 6"),
    ("Numpad7", "Num 7"),
    ("Numpad8", "Num 8"),
    ("Numpad9", "Num 9"),
    ("Numpad0", "Num 0"),
];

impl DisplayDeckApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        shared_profiles: Arc<Mutex<Vec<DisplayProfile>>>,
        shared_settings: Arc<Mutex<AppSettings>>,
        hotkey_manager: Option<HotkeyManager>,
        tray_manager: Option<TrayManager>,
        event_rx: Receiver<AppEvent>,
        window_visible: Arc<AtomicBool>,
        last_applied_profile_id: Arc<Mutex<Option<String>>>,
    ) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        setup_fonts(&cc.egui_ctx);
        let settings = shared_settings.lock().unwrap().clone();
        let palette = Palette::from_settings(&settings);
        apply_palette_theme(&cc.egui_ctx, &palette);

        let live_config = display::capture_current_config().ok();
        let audio_devices_cache = audio::list_playback_devices();
        let (initial_selection, working_monitors, rename_buffer) = {
            let guard = shared_profiles.lock().unwrap();
            if let Some(first) = guard.first() {
                (
                    ViewSelection::Profile(first.id.clone()),
                    first.monitors.clone(),
                    first.name.clone(),
                )
            } else {
                let mons = live_config
                    .as_ref()
                    .map(|c| c.monitors.clone())
                    .unwrap_or_default();
                (ViewSelection::LiveState, mons, String::new())
            }
        };

        let selected_monitor_idx = if working_monitors.is_empty() {
            None
        } else {
            Some(0)
        };

        Self {
            shared_profiles,
            shared_settings,
            settings,
            live_config,
            hotkey_manager,
            tray_manager,
            event_rx,
            window_visible,
            last_applied_profile_id,
            should_quit: false,
            palette,
            selection: initial_selection,
            working_monitors,
            selected_monitor_idx,
            has_unsaved_edits: false,
            dragging_monitor_idx: None,
            drag_origin_world: (0, 0),
            drag_origin_pointer: Pos2::ZERO,
            available_modes_cache: HashMap::new(),
            audio_devices_cache,
            creating_profile: false,
            new_profile_name: String::new(),
            rename_buffer,
            focus_rename_next: false,
            show_settings_modal: false,
            settings_tab: SettingsTab::General,
            show_close_modal: false,
            remember_close_choice: false,
            hotkey_modal_target: None,
            hotkey_draft: HotkeyBinding {
                ctrl: true,
                alt: true,
                shift: false,
                super_key: false,
                key: "Digit1".to_string(),
            },
            hotkey_listening: false,
            pending_revert: None,
            toast: None,
        }
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.window_visible.store(false, Ordering::Relaxed);
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        crate::trim_process_memory();
    }

    fn handle_close_action(&mut self, ctx: &egui::Context) {
        match self.settings.close_behavior {
            CloseBehavior::Ask => {
                self.show_close_modal = true;
                self.remember_close_choice = false;
            }
            CloseBehavior::MinimizeToTray => {
                self.hide_to_tray(ctx);
            }
            CloseBehavior::Exit => {
                self.should_quit = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            is_error,
            expires_at: Instant::now() + Duration::from_secs(4),
        });
    }

    fn load_working_from_selection(&mut self) {
        match &self.selection {
            ViewSelection::LiveState => {
                self.working_monitors = self
                    .live_config
                    .as_ref()
                    .map(|c| c.monitors.clone())
                    .unwrap_or_default();
                self.rename_buffer.clear();
            }
            ViewSelection::Profile(id) => {
                let guard = self.shared_profiles.lock().unwrap();
                if let Some(p) = guard.iter().find(|p| &p.id == id) {
                    self.working_monitors = p.monitors.clone();
                    self.rename_buffer = p.name.clone();
                }
            }
        }
        self.has_unsaved_edits = false;
        self.selected_monitor_idx = if self.working_monitors.is_empty() {
            None
        } else {
            Some(0)
        };
    }

    fn refresh_live(&mut self) {
        match display::capture_current_config() {
            Ok(cfg) => {
                self.live_config = Some(cfg);
                self.available_modes_cache.clear();
                if self.selection == ViewSelection::LiveState && !self.has_unsaved_edits {
                    self.load_working_from_selection();
                }
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn get_modes_for_monitor(&mut self, gdi_name: &str) -> Vec<ResolutionModes> {
        if gdi_name.is_empty() {
            return Vec::new();
        }
        if let Some(cached) = self.available_modes_cache.get(gdi_name) {
            return cached.clone();
        }
        let modes = display::query_available_modes(gdi_name);
        self.available_modes_cache
            .insert(gdi_name.to_string(), modes.clone());
        modes
    }

    fn sync_hotkeys_and_tray(&mut self) {
        *self.shared_settings.lock().unwrap() = self.settings.clone();
        let profiles = self.shared_profiles.lock().unwrap().clone();
        if let Some(hm) = &mut self.hotkey_manager {
            let warnings = hm.sync_all(&profiles, &self.settings);
            if let Some(first_warn) = warnings.first() {
                self.show_toast(first_warn.clone(), true);
            }
        }
        if let Some(tm) = &self.tray_manager {
            let _ = tm.rebuild_menu(&profiles);
        }
    }

    fn apply_profile_by_id(&mut self, id: &str) {
        let profile = {
            let guard = self.shared_profiles.lock().unwrap();
            guard.iter().find(|p| p.id == id).cloned()
        };
        let Some(profile) = profile else {
            self.show_toast("Perfil no encontrado", true);
            return;
        };
        match display::apply_profile(&profile) {
            Ok(()) => {
                *self.last_applied_profile_id.lock().unwrap() = Some(id.to_string());
                if let Some(ref dev_id) = profile.audio_device_id {
                    if let Err(e) = audio::set_default_playback_device(dev_id) {
                        self.show_toast(e, true);
                    }
                }
                self.refresh_live();
                self.show_toast(format!("Perfil '{}' aplicado", profile.name), false);
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn apply_working_monitors_to_windows(&mut self) {
        let prev_cfg = match display::capture_current_config() {
            Ok(c) => c,
            Err(e) => {
                self.show_toast(e, true);
                return;
            }
        };

        let (base_paths, base_modes, base_adapters) = match &self.selection {
            ViewSelection::Profile(id) => {
                let guard = self.shared_profiles.lock().unwrap();
                if let Some(p) = guard.iter().find(|p| &p.id == id) {
                    (p.paths.clone(), p.modes.clone(), p.adapters.clone())
                } else {
                    (
                        prev_cfg.paths.clone(),
                        prev_cfg.modes.clone(),
                        prev_cfg.adapters.clone(),
                    )
                }
            }
            ViewSelection::LiveState => (
                prev_cfg.paths.clone(),
                prev_cfg.modes.clone(),
                prev_cfg.adapters.clone(),
            ),
        };

        match display::apply_monitor_edits(
            &base_paths,
            &base_modes,
            &base_adapters,
            &self.working_monitors,
        ) {
            Ok(()) => {
                self.has_unsaved_edits = false;
                self.pending_revert = Some(PendingRevert {
                    previous_config: prev_cfg,
                    deadline: Instant::now() + Duration::from_secs(15),
                });
                if let Ok(new_cfg) = display::capture_current_config() {
                    self.live_config = Some(new_cfg);
                }
                self.show_toast("Configuración aplicada. Confirma en 15s.", false);
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn save_working_edits_into_profile(&mut self, id: &str) {
        display::normalize_monitor_positions(&mut self.working_monitors);
        let mut save_err: Option<String> = None;
        let mut saved_name = String::new();
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                p.monitors = self.working_monitors.clone();
                saved_name = p.name.clone();
                if let Err(e) = profile::save_profile(p) {
                    save_err = Some(e);
                }
            }
        }
        if let Some(e) = save_err {
            self.show_toast(e, true);
        } else {
            self.has_unsaved_edits = false;
            self.sync_hotkeys_and_tray();
            self.show_toast(format!("Cambios guardados en '{saved_name}'"), false);
        }
    }

    fn create_profile_from_live(&mut self, name: String) {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            self.show_toast("Escribe un nombre para el perfil", true);
            return;
        }
        match display::capture_current_config() {
            Ok(cfg) => {
                let id = profile::generate_profile_id(&trimmed);
                let new_prof = DisplayProfile {
                    id: id.clone(),
                    name: trimmed.clone(),
                    hotkey: None,
                    created_at_unix: profile::now_unix(),
                    monitors: cfg.monitors.clone(),
                    adapters: cfg.adapters.clone(),
                    paths: cfg.paths.clone(),
                    modes: cfg.modes.clone(),
                    audio_device_id: None,
                    audio_device_name: None,
                };
                if let Err(e) = profile::save_profile(&new_prof) {
                    self.show_toast(e, true);
                    return;
                }
                self.live_config = Some(cfg);
                {
                    let mut guard = self.shared_profiles.lock().unwrap();
                    guard.push(new_prof);
                }
                self.sync_hotkeys_and_tray();
                self.selection = ViewSelection::Profile(id);
                self.load_working_from_selection();
                self.creating_profile = false;
                self.new_profile_name.clear();
                self.show_toast(format!("Perfil '{trimmed}' guardado"), false);
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn duplicate_profile_by_id(&mut self, id: &str) {
        let copy = {
            let guard = self.shared_profiles.lock().unwrap();
            guard.iter().find(|p| p.id == id).map(profile::duplicate_profile)
        };
        let Some(copy) = copy else {
            return;
        };
        if let Err(e) = profile::save_profile(&copy) {
            self.show_toast(e, true);
            return;
        }
        let new_id = copy.id.clone();
        let new_name = copy.name.clone();
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            guard.push(copy);
        }
        self.sync_hotkeys_and_tray();
        self.selection = ViewSelection::Profile(new_id);
        self.load_working_from_selection();
        self.show_toast(format!("Perfil '{new_name}' creado"), false);
    }

    fn update_profile_layout_from_live(&mut self, id: &str) {
        let cfg = match display::capture_current_config() {
            Ok(c) => c,
            Err(e) => {
                self.show_toast(e, true);
                return;
            }
        };
        let mut updated_name = String::new();
        let mut save_err: Option<String> = None;
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                p.monitors = cfg.monitors.clone();
                p.adapters = cfg.adapters.clone();
                p.paths = cfg.paths.clone();
                p.modes = cfg.modes.clone();
                updated_name = p.name.clone();
                if let Err(e) = profile::save_profile(p) {
                    save_err = Some(e);
                }
            }
        }
        if let Some(e) = save_err {
            self.show_toast(e, true);
            return;
        }
        self.live_config = Some(cfg);
        self.load_working_from_selection();
        self.sync_hotkeys_and_tray();
        self.show_toast(format!("Layout de '{updated_name}' actualizado"), false);
    }

    fn set_profile_hotkey(&mut self, id: &str, hotkey: Option<HotkeyBinding>) {
        let mut saved_profile = None;
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                p.hotkey = hotkey.clone();
                saved_profile = Some(p.clone());
            }
        }
        if let Some(p) = saved_profile {
            if let Err(e) = profile::save_profile(&p) {
                self.show_toast(e, true);
                return;
            }
            self.sync_hotkeys_and_tray();
            match hotkey {
                Some(hk) => {
                    self.show_toast(format!("Atajo '{}' asignado", hk.display_label()), false)
                }
                None => self.show_toast("Atajo eliminado", false),
            }
        }
    }

    fn rename_profile(&mut self, id: &str, new_name: &str) {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return;
        }
        let mut saved = None;
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                if p.name == trimmed {
                    return;
                }
                p.name = trimmed.to_string();
                saved = Some(p.clone());
            }
        }
        if let Some(p) = saved {
            if let Err(e) = profile::save_profile(&p) {
                self.show_toast(e, true);
                return;
            }
            self.sync_hotkeys_and_tray();
            self.show_toast("Nombre actualizado", false);
        }
    }

    fn delete_profile_by_id(&mut self, id: &str) {
        if let Err(e) = profile::delete_profile(id) {
            self.show_toast(e, true);
            return;
        }
        let next_sel = {
            let mut guard = self.shared_profiles.lock().unwrap();
            guard.retain(|p| p.id != id);
            guard
                .first()
                .map(|p| ViewSelection::Profile(p.id.clone()))
                .unwrap_or(ViewSelection::LiveState)
        };
        self.selection = next_sel;
        self.load_working_from_selection();
        self.sync_hotkeys_and_tray();
        self.show_toast("Perfil eliminado", false);
    }

    fn process_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.event_rx.try_recv() {
            match ev {
                AppEvent::ShowWindow => {
                    self.window_visible.store(true, Ordering::Relaxed);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.refresh_live();
                }
                AppEvent::QuickSave => {
                    self.window_visible.store(true, Ordering::Relaxed);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.creating_profile = true;
                    self.new_profile_name.clear();
                }
                AppEvent::SoloPrimary => match display::apply_solo_primary() {
                    Ok(()) => {
                        self.refresh_live();
                        self.show_toast("Solo pantalla principal", false);
                    }
                    Err(e) => self.show_toast(e, true),
                },
                AppEvent::ExtendAll => match display::apply_extend_all() {
                    Ok(()) => {
                        self.refresh_live();
                        self.show_toast("Pantallas extendidas", false);
                    }
                    Err(e) => self.show_toast(e, true),
                },
                AppEvent::CloneAll => match display::apply_clone_all() {
                    Ok(()) => {
                        self.refresh_live();
                        self.show_toast("Pantallas duplicadas", false);
                    }
                    Err(e) => self.show_toast(e, true),
                },
                AppEvent::DisplayTopologyChanged => {
                    if !self.has_unsaved_edits {
                        self.refresh_live();
                        self.audio_devices_cache = audio::list_playback_devices();
                    }
                }
                AppEvent::ApplyProfileById(id) => self.apply_profile_by_id(&id),
                AppEvent::TurnOffMonitors => {
                    display::turn_off_monitors();
                    self.show_toast("Apagando monitores...", false);
                }
                AppEvent::QuitApp => {
                    self.should_quit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    fn open_hotkey_modal(
        &mut self,
        ctx: &egui::Context,
        target: HotkeyTarget,
        existing: Option<&HotkeyBinding>,
    ) {
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("hotkey_capture_box")));
        self.hotkey_modal_target = Some(target);
        self.hotkey_draft = existing.cloned().unwrap_or(HotkeyBinding {
            ctrl: true,
            alt: true,
            shift: false,
            super_key: false,
            key: "Digit1".to_string(),
        });
        self.hotkey_listening = true;
    }

    fn apply_hotkey_target(&mut self, target: HotkeyTarget, binding: Option<HotkeyBinding>) {
        match target {
            HotkeyTarget::Profile(id) => self.set_profile_hotkey(&id, binding),
            HotkeyTarget::NextProfile => {
                self.settings.next_profile_hotkey = binding.clone();
                if let Err(e) = profile::save_settings(&self.settings) {
                    self.show_toast(e, true);
                }
                self.sync_hotkeys_and_tray();
                self.show_toast(
                    if let Some(hk) = binding {
                        format!("Atajo '{}' asignado a Siguiente perfil", hk.display_label())
                    } else {
                        "Atajo de Siguiente perfil eliminado".to_string()
                    },
                    false,
                );
            }
            HotkeyTarget::TurnOffMonitors => {
                self.settings.turn_off_hotkey = binding.clone();
                if let Err(e) = profile::save_settings(&self.settings) {
                    self.show_toast(e, true);
                }
                self.sync_hotkeys_and_tray();
                self.show_toast(
                    if let Some(hk) = binding {
                        format!("Atajo '{}' asignado a Apagar monitores", hk.display_label())
                    } else {
                        "Atajo de Apagar monitores eliminado".to_string()
                    },
                    false,
                );
            }
        }
    }

    fn handle_hotkey_modal_capture(&mut self, ctx: &egui::Context) {
        if self.hotkey_modal_target.is_none() || !self.hotkey_listening {
            return;
        }

        let captured = ctx.input(|i| {
            for ev in &i.events {
                if let egui::Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    modifiers,
                    ..
                } = ev
                {
                    if *key == Key::Escape {
                        return Some(Err(()));
                    }
                    let effective_key = physical_key.unwrap_or(*key);
                    if let Some(code_name) = egui_key_to_code_name(effective_key) {
                        let mods = *modifiers | i.modifiers;
                        let is_fn_key = code_name.starts_with('F');
                        if !is_fn_key && !mods.ctrl && !mods.alt && !mods.shift && !mods.mac_cmd {
                            return None;
                        }
                        return Some(Ok(HotkeyBinding {
                            ctrl: mods.ctrl,
                            alt: mods.alt,
                            shift: mods.shift,
                            super_key: mods.mac_cmd,
                            key: code_name.to_string(),
                        }));
                    }
                }
            }
            None
        });

        match captured {
            Some(Ok(binding)) => {
                self.hotkey_draft = binding;
                self.hotkey_listening = false;
            }
            Some(Err(())) => {
                self.hotkey_listening = false;
            }
            None => {}
        }
    }
}

impl eframe::App for DisplayDeckApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_events(ctx);
        self.handle_hotkey_modal_capture(ctx);

        if ctx.input(|i| i.viewport().close_requested()) && !self.should_quit {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.handle_close_action(ctx);
        }

        if let Some(toast) = &self.toast {
            let now = Instant::now();
            if now >= toast.expires_at {
                self.toast = None;
            } else {
                ctx.request_repaint_after(toast.expires_at.saturating_duration_since(now));
            }
        }

        let mut trigger_revert = false;
        if let Some(rev) = &self.pending_revert {
            if Instant::now() >= rev.deadline {
                trigger_revert = true;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
        if trigger_revert {
            if let Some(rev) = self.pending_revert.take() {
                let _ = display::apply_captured_config(&rev.previous_config);
                self.refresh_live();
                self.show_toast("Se revirtió la configuración anterior por seguridad", true);
            }
        }

        handle_frameless_resize(ctx);
        self.render_custom_titlebar(ctx);
        self.render_sidebar(ctx);

        let pal = self.palette;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.bg_workspace).inner_margin(Margin::symmetric(20, 16)))
            .show(ctx, |ui| {
                if self.creating_profile {
                    self.render_create_profile_bar(ui);
                    ui.add_space(12.0);
                }

                match self.selection.clone() {
                    ViewSelection::LiveState => self.render_workspace(ui, None),
                    ViewSelection::Profile(id) => self.render_workspace(ui, Some(id)),
                }
            });

        if self.show_settings_modal && self.hotkey_modal_target.is_none() {
            self.render_settings_modal(ctx);
        }
        if self.hotkey_modal_target.is_some() {
            self.render_hotkey_modal(ctx);
        }
        if self.pending_revert.is_some() {
            self.render_revert_modal(ctx);
        }
        if self.show_close_modal {
            self.render_close_modal(ctx);
        }

        if let Some(toast) = &self.toast {
            let accent = if toast.is_error { pal.danger } else { pal.accent };
            egui::Area::new(egui::Id::new("toast_area"))
                .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -20.0))
                .show(ctx, |ui| {
                    let resp = egui::Frame::new()
                        .fill(pal.bg_elevated)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&toast.text).color(pal.ink_primary).size(13.0));
                        });
                    let r = resp.response.rect;
                    ui.painter().rect_filled(
                        Rect::from_min_max(r.left_top(), Pos2::new(r.left() + 3.0, r.bottom())),
                        CornerRadius {
                            nw: 6,
                            sw: 6,
                            ne: 0,
                            se: 0,
                        },
                        accent,
                    );
                });
        }
    }
}

impl DisplayDeckApp {
    fn render_custom_titlebar(&mut self, ctx: &egui::Context) {
        let pal = self.palette;
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

        egui::TopBottomPanel::top("custom_titlebar")
            .exact_height(44.0)
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .inner_margin(Margin {
                        left: 14,
                        right: 6,
                        top: 0,
                        bottom: 0,
                    })
                    .stroke(Stroke::new(1.0_f32, pal.hairline)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add(icons::svg_icon(icons::URI_LOGO, icons::LOGO_SVG, 20.0, None));
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("DisplayDeck")
                            .size(14.5)
                            .strong()
                            .color(pal.ink_primary),
                    );
                    ui.add_space(10.0);

                    let active_count = self
                        .live_config
                        .as_ref()
                        .map(|c| c.monitors.iter().filter(|m| m.active).count())
                        .unwrap_or(0);
                    ui.label(
                        RichText::new(format!("{active_count} activas"))
                            .size(12.0)
                            .color(pal.ink_secondary),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if flush_win_btn(ui, &pal, icons::URI_CLOSE, icons::CLOSE_SVG, true, "Cerrar") {
                            self.handle_close_action(ctx);
                        }

                        let (max_uri, max_bytes) = if is_maximized {
                            (icons::URI_RESTORE, icons::RESTORE_SVG)
                        } else {
                            (icons::URI_MAXIMIZE, icons::MAXIMIZE_SVG)
                        };
                        if flush_win_btn(ui, &pal, max_uri, max_bytes, false, "Maximizar / Restaurar") {
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                        }

                        if flush_win_btn(ui, &pal, icons::URI_MINIMIZE, icons::MINIMIZE_SVG, false, "Minimizar") {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        ui.add_space(4.0);
                        let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(sep_rect, CornerRadius::ZERO, pal.hairline);
                        ui.add_space(4.0);

                        if ghost_icon_btn(ui, &pal, icons::URI_SETTINGS, icons::SETTINGS_SVG, "Ajustes", "Configuración") {
                            self.show_settings_modal = true;
                        }

                        if ghost_icon_btn(
                            ui,
                            &pal,
                            icons::URI_MOON,
                            icons::MOON_SVG,
                            "Apagar",
                            "Apagar todos los monitores",
                        ) {
                            display::turn_off_monitors();
                            self.show_toast("Apagando monitores...", false);
                        }

                        ui.add_space(4.0);
                        if ui
                            .add(
                                egui::Button::image_and_text(
                                    icons::svg_icon(icons::URI_PLUS, icons::PLUS_SVG, 14.0, Some(Color32::WHITE)),
                                    RichText::new("Guardar perfil")
                                        .size(12.5)
                                        .color(Color32::WHITE)
                                        .strong(),
                                )
                                .fill(pal.accent)
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .clicked()
                        {
                            self.creating_profile = true;
                            self.new_profile_name.clear();
                        }

                        let drag_space = ui.available_size();
                        if drag_space.x > 10.0 {
                            let (_, drag_resp) =
                                ui.allocate_exact_size(drag_space, Sense::click_and_drag());
                            if drag_resp.drag_started() {
                                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                            }
                            if drag_resp.double_clicked() {
                                ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                            }
                        }
                    });
                });
            });
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let pal = self.palette;
        egui::SidePanel::left("sidebar")
            .exact_width(244.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .inner_margin(Margin::symmetric(12, 14))
                    .stroke(Stroke::new(1.0_f32, pal.hairline)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("En vivo").size(12.0).color(pal.ink_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::image(icons::svg_icon(
                                    icons::URI_REFRESH,
                                    icons::REFRESH_SVG,
                                    13.0,
                                    Some(pal.ink_secondary),
                                ))
                                .fill(Color32::TRANSPARENT),
                            )
                            .on_hover_text("Refrescar monitores")
                            .clicked()
                        {
                            self.refresh_live();
                        }
                    });
                });
                ui.add_space(4.0);

                let live_selected = self.selection == ViewSelection::LiveState;
                let det_count = self.live_config.as_ref().map(|c| c.monitors.len()).unwrap_or(0);
                if sidebar_live_row(
                    ui,
                    &pal,
                    "Estado actual",
                    &format!("{det_count} detectadas"),
                    live_selected,
                ) {
                    self.selection = ViewSelection::LiveState;
                    self.refresh_live();
                    self.load_working_from_selection();
                }

                ui.add_space(16.0);
                ui.label(RichText::new("Perfiles").size(12.0).color(pal.ink_secondary));
                ui.add_space(6.0);

                let profiles = self.shared_profiles.lock().unwrap().clone();
                if profiles.is_empty() {
                    ui.label(
                        RichText::new("Sin perfiles guardados.")
                            .size(12.5)
                            .color(pal.ink_muted),
                    );
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Guardar layout actual")
                                    .size(12.5)
                                    .color(pal.ink_primary),
                            )
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        self.creating_profile = true;
                        self.new_profile_name.clear();
                    }
                } else {
                    enum MenuAction {
                        Select(String),
                        Apply(String),
                        Hotkey(String),
                        ClearHotkey(String),
                        Rename(String),
                        UpdateLayout(String),
                        Duplicate(String),
                        Delete(String),
                    }
                    let mut action: Option<MenuAction> = None;

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        for p in &profiles {
                            let is_sel = self.selection == ViewSelection::Profile(p.id.clone());
                            let sub = format!(
                                "{}/{}",
                                p.active_monitor_count(),
                                p.total_monitor_count()
                            );
                            let hk_text = p.hotkey.as_ref().map(|h| h.display_label());

                            let bg = if is_sel { pal.bg_row_active } else { Color32::TRANSPARENT };
                            let mut play_clicked = false;

                            let frame_resp = egui::Frame::new()
                                .fill(bg)
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin {
                                    left: 12,
                                    right: 6,
                                    top: 7,
                                    bottom: 7,
                                })
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.set_width((ui.available_width() - 52.0).max(40.0));
                                            ui.label(
                                                RichText::new(&p.name)
                                                    .strong()
                                                    .color(if is_sel { pal.ink_primary } else { pal.ink_secondary })
                                                    .size(13.5),
                                            );
                                            ui.horizontal(|ui| {
                                                ui.label(RichText::new(&sub).color(pal.ink_muted).size(11.5));
                                                if let Some(ref hk) = hk_text {
                                                    ui.label(
                                                        RichText::new(format!("· {hk}"))
                                                            .monospace()
                                                            .size(11.0)
                                                            .color(pal.accent),
                                                    );
                                                }
                                            });
                                        });

                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            // 3-dots menu button (⋮)
                                            let dots = icons::svg_icon(
                                                icons::URI_MORE_VERT,
                                                icons::MORE_VERT_SVG,
                                                14.0,
                                                Some(pal.ink_secondary),
                                            );
                                            ui.menu_image_button(dots, |ui| {
                                                if ui.button("Aplicar perfil").clicked() {
                                                    action = Some(MenuAction::Apply(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                let hk_menu_label = match &p.hotkey {
                                                    Some(hk) => format!("Atajo: {} (editar)...", hk.display_label()),
                                                    None => "Asignar atajo...".to_string(),
                                                };
                                                if ui.button(hk_menu_label).clicked() {
                                                    action = Some(MenuAction::Hotkey(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                if p.hotkey.is_some()
                                                    && ui.button("Quitar atajo").clicked()
                                                {
                                                    action = Some(MenuAction::ClearHotkey(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button("Renombrar").clicked() {
                                                    action = Some(MenuAction::Rename(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button("Actualizar con layout actual").clicked() {
                                                    action = Some(MenuAction::UpdateLayout(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button("Duplicar perfil").clicked() {
                                                    action = Some(MenuAction::Duplicate(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                                ui.separator();
                                                if ui
                                                    .button(RichText::new("Eliminar perfil").color(pal.danger))
                                                    .clicked()
                                                {
                                                    action = Some(MenuAction::Delete(p.id.clone()));
                                                    ui.close_menu();
                                                }
                                            });

                                            if ui
                                                .add(
                                                    egui::Button::image(icons::svg_icon(
                                                        icons::URI_PLAY,
                                                        icons::PLAY_SVG,
                                                        11.0,
                                                        Some(pal.ink_secondary),
                                                    ))
                                                    .fill(Color32::TRANSPARENT),
                                                )
                                                .on_hover_text("Aplicar perfil")
                                                .clicked()
                                            {
                                                play_clicked = true;
                                            }
                                        });
                                    });
                                });

                            let r = frame_resp.response.rect;
                            if is_sel {
                                ui.painter().rect_filled(
                                    Rect::from_min_max(
                                        Pos2::new(r.left(), r.top() + 5.0),
                                        Pos2::new(r.left() + 2.5, r.bottom() - 5.0),
                                    ),
                                    CornerRadius::same(1),
                                    pal.accent,
                                );
                            }

                            let row_resp = ui.interact(
                                Rect::from_min_max(r.left_top(), Pos2::new(r.right() - 50.0, r.bottom())),
                                ui.make_persistent_id(format!("row_{}", p.id)),
                                Sense::click(),
                            );
                            if row_resp.clicked() && !play_clicked && action.is_none() {
                                action = Some(MenuAction::Select(p.id.clone()));
                            }
                            if play_clicked {
                                action = Some(MenuAction::Apply(p.id.clone()));
                            }

                            ui.add_space(4.0);
                        }
                    });

                    if let Some(act) = action {
                        match act {
                            MenuAction::Select(id) => {
                                self.selection = ViewSelection::Profile(id);
                                self.load_working_from_selection();
                            }
                            MenuAction::Apply(id) => self.apply_profile_by_id(&id),
                            MenuAction::Hotkey(id) => {
                                let existing = profiles
                                    .iter()
                                    .find(|p| p.id == id)
                                    .and_then(|p| p.hotkey.clone());
                                self.open_hotkey_modal(ctx, HotkeyTarget::Profile(id), existing.as_ref());
                            }
                            MenuAction::ClearHotkey(id) => self.set_profile_hotkey(&id, None),
                            MenuAction::Rename(id) => {
                                self.selection = ViewSelection::Profile(id);
                                self.load_working_from_selection();
                                self.focus_rename_next = true;
                            }
                            MenuAction::UpdateLayout(id) => self.update_profile_layout_from_live(&id),
                            MenuAction::Duplicate(id) => self.duplicate_profile_by_id(&id),
                            MenuAction::Delete(id) => self.delete_profile_by_id(&id),
                        }
                    }
                }
            });
    }

    fn render_create_profile_bar(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette;
        egui::Frame::new()
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.accent))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nuevo perfil:").strong().color(pal.ink_primary));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.new_profile_name)
                            .hint_text("Ej. Trabajo, Gaming TV, Solo Principal")
                            .desired_width(250.0),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        let name = self.new_profile_name.clone();
                        self.create_profile_from_live(name);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Guardar").color(Color32::WHITE).strong())
                                .fill(pal.accent)
                                .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        let name = self.new_profile_name.clone();
                        self.create_profile_from_live(name);
                    }
                    if ui.button("Cancelar").clicked() {
                        self.creating_profile = false;
                    }
                });
            });
    }

    fn render_workspace(&mut self, ui: &mut egui::Ui, profile_id: Option<String>) {
        let pal = self.palette;

        if let Some(ref id) = profile_id {
            let profile = {
                let guard = self.shared_profiles.lock().unwrap();
                guard.iter().find(|p| &p.id == id).cloned()
            };
            let Some(profile) = profile else {
                self.selection = ViewSelection::LiveState;
                self.load_working_from_selection();
                return;
            };

            ui.horizontal(|ui| {
                let rename_edit = ui.add(
                    egui::TextEdit::singleline(&mut self.rename_buffer)
                        .desired_width(220.0)
                        .font(FontId::proportional(16.5)),
                );
                if self.focus_rename_next {
                    rename_edit.request_focus();
                    self.focus_rename_next = false;
                }
                if self.rename_buffer.trim() != profile.name && ui.button("Renombrar").clicked() {
                    let new_name = self.rename_buffer.clone();
                    self.rename_profile(id, &new_name);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::image(icons::svg_icon(
                                icons::URI_TRASH,
                                icons::TRASH_SVG,
                                14.0,
                                Some(pal.ink_secondary),
                            ))
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline)),
                        )
                        .on_hover_text("Eliminar perfil")
                        .clicked()
                    {
                        self.delete_profile_by_id(id);
                    }

                    ui.add_space(4.0);
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_REFRESH, icons::REFRESH_SVG, 13.5, Some(pal.ink_primary)),
                                RichText::new("Capturar actual").size(12.5),
                            )
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline)),
                        )
                        .on_hover_text("Sobrescribir perfil con el layout actual de Windows")
                        .clicked()
                    {
                        self.update_profile_layout_from_live(id);
                    }

                    ui.add_space(4.0);
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_PLAY, icons::PLAY_SVG, 12.5, Some(Color32::WHITE)),
                                RichText::new("Aplicar").color(Color32::WHITE).strong().size(12.5),
                            )
                            .fill(pal.accent),
                        )
                        .clicked()
                    {
                        self.apply_profile_by_id(id);
                    }
                });
            });

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let hk_label = profile
                    .hotkey
                    .as_ref()
                    .map(|h| h.display_label())
                    .unwrap_or_else(|| "Asignar atajo".to_string());
                let hk_color = if profile.hotkey.is_some() {
                    pal.accent
                } else {
                    pal.ink_secondary
                };
                if ui
                    .add(
                        egui::Button::image_and_text(
                            icons::svg_icon(icons::URI_KEYBOARD, icons::KEYBOARD_SVG, 14.0, Some(hk_color)),
                            RichText::new(hk_label).size(12.5).color(hk_color),
                        )
                        .fill(pal.bg_elevated)
                        .stroke(Stroke::new(1.0_f32, pal.hairline)),
                    )
                    .clicked()
                {
                    self.open_hotkey_modal(ui.ctx(), HotkeyTarget::Profile(id.clone()), profile.hotkey.as_ref());
                }

                ui.add_space(10.0);
                ui.label(RichText::new("Audio:").size(12.5).color(pal.ink_secondary));
                let audio_label = profile
                    .audio_device_name
                    .clone()
                    .unwrap_or_else(|| "Sin cambio".to_string());
                let audio_short: String = audio_label.chars().take(24).collect();
                let devices = self.audio_devices_cache.clone();
                let mut new_audio: Option<Option<(String, String)>> = None;
                egui::ComboBox::from_id_salt(format!("audio_combo_{id}"))
                    .selected_text(audio_short)
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(profile.audio_device_id.is_none(), "Sin cambio")
                            .clicked()
                        {
                            new_audio = Some(None);
                        }
                        for dev in &devices {
                            let sel = profile.audio_device_id.as_deref() == Some(dev.id.as_str());
                            if ui.selectable_label(sel, &dev.name).clicked() {
                                new_audio = Some(Some((dev.id.clone(), dev.name.clone())));
                            }
                        }
                    });
                if let Some(choice) = new_audio {
                    let mut saved = None;
                    {
                        let mut guard = self.shared_profiles.lock().unwrap();
                        if let Some(p) = guard.iter_mut().find(|p| &p.id == id) {
                            match choice {
                                Some((dev_id, dev_name)) => {
                                    p.audio_device_id = Some(dev_id);
                                    p.audio_device_name = Some(dev_name);
                                }
                                None => {
                                    p.audio_device_id = None;
                                    p.audio_device_name = None;
                                }
                            }
                            saved = Some(p.clone());
                        }
                    }
                    if let Some(p) = saved {
                        if let Err(e) = profile::save_profile(&p) {
                            self.show_toast(e, true);
                        } else {
                            self.show_toast("Salida de audio actualizada", false);
                        }
                    }
                }
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Pantallas conectadas")
                        .size(18.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::Frame::new()
                        .fill(pal.bg_chrome)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::symmetric(4, 3))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Solo principal").size(12.0))
                                            .fill(Color32::TRANSPARENT),
                                    )
                                    .clicked()
                                {
                                    let p_idx = self
                                        .working_monitors
                                        .iter()
                                        .position(|m| m.active && m.is_primary)
                                        .or_else(|| self.working_monitors.iter().position(|m| m.active));
                                    if let Some(p_idx) = p_idx {
                                        for (i, m) in self.working_monitors.iter_mut().enumerate() {
                                            m.active = i == p_idx;
                                            m.is_primary = i == p_idx;
                                        }
                                        display::normalize_monitor_positions(&mut self.working_monitors);
                                        self.has_unsaved_edits = true;
                                    }
                                }

                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Extender").size(12.0))
                                            .fill(Color32::TRANSPARENT),
                                    )
                                    .clicked()
                                {
                                    let mut cursor_x = 0i32;
                                    for (i, m) in self.working_monitors.iter_mut().enumerate() {
                                        m.active = true;
                                        if m.width == 0 {
                                            m.width = 1920;
                                            m.height = 1080;
                                        }
                                        if i == 0 {
                                            m.is_primary = true;
                                        }
                                        m.x = cursor_x;
                                        m.y = 0;
                                        cursor_x += m.width as i32;
                                    }
                                    display::normalize_monitor_positions(&mut self.working_monitors);
                                    self.has_unsaved_edits = true;
                                }

                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Duplicar").size(12.0))
                                            .fill(Color32::TRANSPARENT),
                                    )
                                    .clicked()
                                {
                                    match display::apply_clone_all() {
                                        Ok(()) => {
                                            self.refresh_live();
                                            self.show_toast("Pantallas duplicadas", false);
                                        }
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }

                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Identificar").size(12.0))
                                            .fill(Color32::TRANSPARENT),
                                    )
                                    .clicked()
                                {
                                    display::identify_monitors(&self.working_monitors);
                                }
                            });
                        });
                });
            });
        }

        if self.has_unsaved_edits {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Cambios pendientes en el layout")
                        .size(12.5)
                        .color(pal.accent),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_CHECK, icons::CHECK_SVG, 13.5, Some(Color32::WHITE)),
                                RichText::new("Aplicar a Windows").color(Color32::WHITE).strong().size(12.5),
                            )
                            .fill(pal.accent),
                        )
                        .clicked()
                    {
                        self.apply_working_monitors_to_windows();
                    }
                    if let Some(ref pid) = profile_id {
                        if ui
                            .add(
                                egui::Button::image_and_text(
                                    icons::svg_icon(icons::URI_SAVE, icons::SAVE_SVG, 13.5, Some(pal.ink_primary)),
                                    RichText::new("Guardar en perfil").size(12.5),
                                )
                                .fill(pal.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, pal.hairline)),
                            )
                            .clicked()
                        {
                            self.save_working_edits_into_profile(pid);
                        }
                    }
                    if ui.button("Descartar").clicked() {
                        self.load_working_from_selection();
                    }
                });
            });
        }

        ui.add_space(10.0);

        // Hardware 2D Monitor Stage (renders BOTH active AND disabled monitors visually!)
        self.draw_hardware_stage(ui);

        ui.add_space(12.0);
        let (line_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
        ui.painter().rect_filled(line_rect, CornerRadius::ZERO, pal.hairline);
        ui.add_space(12.0);

        self.render_flat_inspector(ui);
    }

    fn draw_hardware_stage(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette;
        let active_indices: Vec<usize> = self
            .working_monitors
            .iter()
            .enumerate()
            .filter(|(_, m)| m.active && m.width > 0)
            .map(|(i, _)| i)
            .collect();
        let inactive_indices: Vec<usize> = self
            .working_monitors
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.active)
            .map(|(i, _)| i)
            .collect();

        let stage_height = 258.0;
        let (full_rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), stage_height),
            Sense::hover(),
        );

        let painter = ui.painter_at(full_rect);
        painter.rect_filled(full_rect, CornerRadius::same(10), pal.bg_desk);
        painter.rect_stroke(
            full_rect,
            CornerRadius::same(10),
            Stroke::new(1.0_f32, pal.hairline),
            StrokeKind::Inside,
        );

        // Reserve right-hand dock for disabled monitors when any are inactive
        let dock_width = if inactive_indices.is_empty() { 0.0 } else { 154.0 };
        let active_rect = Rect::from_min_max(
            full_rect.min,
            Pos2::new(full_rect.right() - dock_width, full_rect.bottom()),
        );

        if !inactive_indices.is_empty() {
            let sep_x = active_rect.right();
            painter.line_segment(
                [Pos2::new(sep_x, full_rect.top() + 12.0), Pos2::new(sep_x, full_rect.bottom() - 12.0)],
                Stroke::new(1.0_f32, pal.hairline),
            );
            painter.text(
                Pos2::new(sep_x + 14.0, full_rect.top() + 12.0),
                egui::Align2::LEFT_TOP,
                "Desactivadas",
                FontId::proportional(11.5),
                pal.ink_secondary,
            );
        }

        if active_indices.is_empty() {
            painter.text(
                active_rect.center(),
                egui::Align2::CENTER_CENTER,
                "No hay pantallas activas",
                FontId::proportional(14.0),
                pal.ink_muted,
            );
        } else {
            let min_x = active_indices
                .iter()
                .map(|&i| self.working_monitors[i].x)
                .min()
                .unwrap_or(0) as f32;
            let min_y = active_indices
                .iter()
                .map(|&i| self.working_monitors[i].y)
                .min()
                .unwrap_or(0) as f32;
            let max_x = active_indices
                .iter()
                .map(|&i| self.working_monitors[i].x + self.working_monitors[i].width as i32)
                .max()
                .unwrap_or(1920) as f32;
            let max_y = active_indices
                .iter()
                .map(|&i| self.working_monitors[i].y + self.working_monitors[i].height as i32)
                .max()
                .unwrap_or(1080) as f32;

            let world_w = (max_x - min_x).max(1.0);
            let world_h = (max_y - min_y).max(1.0);
            let pad = 32.0;
            let avail_w = (active_rect.width() - pad * 2.0).max(40.0);
            let avail_h = (active_rect.height() - pad * 2.0 - 10.0).max(40.0);
            let scale = (avail_w / world_w).min(avail_h / world_h).min(0.145);

            let drawn_w = world_w * scale;
            let drawn_h = world_h * scale;
            let offset_x = active_rect.left() + (active_rect.width() - drawn_w) * 0.5;
            let offset_y = active_rect.top() + (active_rect.height() - drawn_h - 6.0) * 0.5;

            if let Some(drag_idx) = self.dragging_monitor_idx {
                let dm = &self.working_monitors[drag_idx];
                for &other_idx in &active_indices {
                    if other_idx == drag_idx {
                        continue;
                    }
                    let om = &self.working_monitors[other_idx];
                    if dm.x == om.x || dm.x == om.x + om.width as i32 || dm.x + dm.width as i32 == om.x {
                        let gx = offset_x + (dm.x as f32 - min_x) * scale;
                        painter.line_segment(
                            [Pos2::new(gx, active_rect.top() + 8.0), Pos2::new(gx, active_rect.bottom() - 8.0)],
                            Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.45)),
                        );
                    }
                    if dm.y == om.y || dm.y == om.y + om.height as i32 {
                        let gy = offset_y + (dm.y as f32 - min_y) * scale;
                        painter.line_segment(
                            [Pos2::new(active_rect.left() + 8.0, gy), Pos2::new(active_rect.right() - 8.0, gy)],
                            Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.45)),
                        );
                    }
                }
            }

            let mut hit_rects: Vec<(usize, Rect)> = Vec::new();
            for &idx in &active_indices {
                let m = &self.working_monitors[idx];
                let x0 = offset_x + (m.x as f32 - min_x) * scale;
                let y0 = offset_y + (m.y as f32 - min_y) * scale;
                let w = (m.width as f32 * scale).max(74.0);
                let h = (m.height as f32 * scale).max(48.0);
                let bezel = Rect::from_min_size(Pos2::new(x0, y0), Vec2::new(w, h)).shrink(2.0);
                hit_rects.push((idx, bezel));

                let is_selected = self.selected_monitor_idx == Some(idx);
                let chassis_fill = if pal.light {
                    if is_selected { Color32::from_rgb(248, 246, 242) } else { Color32::from_rgb(255, 255, 255) }
                } else if is_selected {
                    Color32::from_rgb(31, 29, 28)
                } else {
                    Color32::from_rgb(26, 26, 30)
                };
                let inner_fill = if pal.light {
                    Color32::from_rgb(242, 240, 236)
                } else {
                    Color32::from_rgb(20, 20, 24)
                };
                let border_color = if is_selected {
                    pal.accent
                } else if pal.light {
                    Color32::from_rgb(195, 193, 186)
                } else {
                    Color32::from_rgb(54, 54, 62)
                };

                // Hardware stand neck + foot
                let stand_x = bezel.center().x;
                let neck = Rect::from_min_max(
                    Pos2::new(stand_x - 3.0, bezel.bottom()),
                    Pos2::new(stand_x + 3.0, bezel.bottom() + 6.0),
                );
                let foot = Rect::from_min_max(
                    Pos2::new(stand_x - 16.0, bezel.bottom() + 6.0),
                    Pos2::new(stand_x + 16.0, bezel.bottom() + 8.0),
                );
                painter.rect_filled(neck, CornerRadius::ZERO, pal.hairline);
                painter.rect_filled(foot, CornerRadius::same(1), border_color);

                painter.rect_filled(bezel, CornerRadius::same(6), chassis_fill);
                painter.rect_stroke(
                    bezel,
                    CornerRadius::same(6),
                    Stroke::new(if is_selected { 1.8_f32 } else { 1.0_f32 }, border_color),
                    StrokeKind::Inside,
                );

                let inner = bezel.shrink(3.5);
                painter.rect_filled(inner, CornerRadius::same(4), inner_fill);

                let tl = Pos2::new(inner.left() + 8.0, inner.top() + 7.0);
                painter.text(
                    tl,
                    egui::Align2::LEFT_TOP,
                    format!("{:02}", m.index),
                    FontId::monospace(11.0),
                    if is_selected { pal.accent } else { pal.ink_secondary },
                );

                if m.is_primary {
                    let dot_center = Pos2::new(tl.x + 22.0, tl.y + 6.5);
                    painter.circle_filled(dot_center, 3.0, pal.accent);
                    painter.text(
                        Pos2::new(dot_center.x + 7.0, tl.y),
                        egui::Align2::LEFT_TOP,
                        "Principal",
                        FontId::proportional(10.5),
                        pal.ink_primary,
                    );
                }

                if m.rotation_deg != 0 {
                    painter.text(
                        Pos2::new(inner.right() - 8.0, inner.top() + 7.0),
                        egui::Align2::RIGHT_TOP,
                        format!("{}°", m.rotation_deg),
                        FontId::monospace(10.5),
                        pal.ink_secondary,
                    );
                }

                let center = inner.center();
                let name_short: String = m.friendly_name.chars().take(18).collect();
                painter.text(
                    Pos2::new(center.x, center.y - 4.0),
                    egui::Align2::CENTER_CENTER,
                    name_short,
                    FontId::proportional(13.0),
                    pal.ink_primary,
                );

                let hz_str = if m.refresh_hz > 0.0 {
                    format!("{} × {} · {:.0} Hz", m.width, m.height, m.refresh_hz)
                } else {
                    format!("{} × {}", m.width, m.height)
                };
                painter.text(
                    Pos2::new(center.x, center.y + 13.0),
                    egui::Align2::CENTER_CENTER,
                    hz_str,
                    FontId::proportional(11.0),
                    pal.ink_secondary,
                );
            }

            for (idx, bezel) in hit_rects {
                let resp = ui.interact(
                    bezel,
                    ui.make_persistent_id(format!("hw_mon_{idx}")),
                    Sense::click_and_drag(),
                );
                if resp.hovered() && self.dragging_monitor_idx.is_none() {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
                if resp.clicked() || resp.drag_started() {
                    self.selected_monitor_idx = Some(idx);
                }
                if resp.drag_started() {
                    self.dragging_monitor_idx = Some(idx);
                    self.drag_origin_world = (
                        self.working_monitors[idx].x,
                        self.working_monitors[idx].y,
                    );
                    if let Some(pos) = resp.interact_pointer_pos() {
                        self.drag_origin_pointer = pos;
                    }
                }
                if resp.dragged() && self.dragging_monitor_idx == Some(idx) {
                    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let delta = pos - self.drag_origin_pointer;
                        let raw_x = self.drag_origin_world.0 + (delta.x / scale).round() as i32;
                        let raw_y = self.drag_origin_world.1 + (delta.y / scale).round() as i32;
                        let (snapped_x, snapped_y) =
                            display::snap_monitor_position(&self.working_monitors, idx, raw_x, raw_y);
                        self.working_monitors[idx].x = snapped_x;
                        self.working_monitors[idx].y = snapped_y;
                        self.has_unsaved_edits = true;
                    }
                }
                if resp.drag_stopped() && self.dragging_monitor_idx == Some(idx) {
                    self.dragging_monitor_idx = None;
                    display::normalize_monitor_positions(&mut self.working_monitors);
                }
            }
        }

        // Render disabled monitors visually inside the right-hand dock
        if !inactive_indices.is_empty() {
            let dock_x = active_rect.right() + 14.0;
            let card_w = dock_width - 28.0;
            let card_h = 62.0;

            for (slot, idx) in inactive_indices.into_iter().enumerate() {
                let y = full_rect.top() + 34.0 + slot as f32 * (card_h + 10.0);
                if y + card_h > full_rect.bottom() - 8.0 {
                    break;
                }
                let card_rect = Rect::from_min_size(Pos2::new(dock_x, y), Vec2::new(card_w, card_h));
                let is_selected = self.selected_monitor_idx == Some(idx);

                let m = &self.working_monitors[idx];
                let border = if is_selected { pal.accent } else { pal.hairline };
                let fill = if is_selected { pal.bg_row_active } else { pal.bg_chrome };

                painter.rect_filled(card_rect, CornerRadius::same(6), fill);
                painter.rect_stroke(
                    card_rect,
                    CornerRadius::same(6),
                    Stroke::new(if is_selected { 1.6_f32 } else { 1.0_f32 }, border),
                    StrokeKind::Inside,
                );

                let icon_rect = Rect::from_min_size(
                    Pos2::new(card_rect.left() + 9.0, card_rect.top() + 9.0),
                    Vec2::splat(13.0),
                );
                icons::svg_icon(
                    icons::URI_MONITOR_OFF,
                    icons::MONITOR_OFF_SVG,
                    13.0,
                    Some(if is_selected { pal.accent } else { pal.ink_muted }),
                )
                .paint_at(ui, icon_rect);

                painter.text(
                    Pos2::new(card_rect.left() + 27.0, card_rect.top() + 9.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:02} · Apagada", m.index),
                    FontId::monospace(10.5),
                    if is_selected { pal.accent } else { pal.ink_muted },
                );

                let name_short: String = m.friendly_name.chars().take(15).collect();
                painter.text(
                    Pos2::new(card_rect.left() + 9.0, card_rect.top() + 27.0),
                    egui::Align2::LEFT_TOP,
                    name_short,
                    FontId::proportional(12.0),
                    pal.ink_secondary,
                );
                painter.text(
                    Pos2::new(card_rect.left() + 9.0, card_rect.top() + 44.0),
                    egui::Align2::LEFT_TOP,
                    "Doble clic para activar",
                    FontId::proportional(10.0),
                    pal.ink_muted,
                );

                let resp = ui.interact(
                    card_rect,
                    ui.make_persistent_id(format!("hw_mon_off_{idx}")),
                    Sense::click(),
                );
                if resp.clicked() {
                    self.selected_monitor_idx = Some(idx);
                }
                if resp.double_clicked() {
                    self.working_monitors[idx].active = true;
                    if self.working_monitors[idx].width == 0 {
                        self.working_monitors[idx].width = 1920;
                        self.working_monitors[idx].height = 1080;
                    }
                    display::normalize_monitor_positions(&mut self.working_monitors);
                    self.selected_monitor_idx = Some(idx);
                    self.has_unsaved_edits = true;
                }
            }
        }
    }

    fn render_flat_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette;
        let Some(idx) = self.selected_monitor_idx else {
            return;
        };
        let Some(mon) = self.working_monitors.get(idx).cloned() else {
            return;
        };

        let active_count = self.working_monitors.iter().filter(|m| m.active).count();
        let modes = self.get_modes_for_monitor(&mon.gdi_device_name);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{:02}", mon.index))
                    .monospace()
                    .size(13.0)
                    .color(pal.accent),
            );
            ui.label(
                RichText::new(&mon.friendly_name)
                    .size(15.0)
                    .strong()
                    .color(pal.ink_primary),
            );
            if mon.is_primary {
                ui.add_space(4.0);
                ui.label(
                    RichText::new("· Principal")
                        .size(12.5)
                        .color(pal.ink_secondary),
                );
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("({}, {})", mon.x, mon.y))
                    .monospace()
                    .size(11.5)
                    .color(pal.ink_muted),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let can_disable = !mon.active || active_count > 1;
                let (label, icon_uri, icon_bytes) = if mon.active {
                    ("Desactivar pantalla", icons::URI_MONITOR_OFF, icons::MONITOR_OFF_SVG)
                } else {
                    ("Activar pantalla", icons::URI_MONITOR, icons::MONITOR_SVG)
                };

                let btn = egui::Button::image_and_text(
                    icons::svg_icon(
                        icon_uri,
                        icon_bytes,
                        13.5,
                        Some(if mon.active { pal.ink_secondary } else { pal.accent }),
                    ),
                    RichText::new(label)
                        .size(12.5)
                        .color(if mon.active { pal.ink_primary } else { pal.accent }),
                )
                .fill(pal.bg_elevated)
                .stroke(Stroke::new(1.0_f32, pal.hairline));

                if ui
                    .add_enabled(can_disable, btn)
                    .on_disabled_hover_text("No puedes desactivar la única pantalla activa")
                    .clicked()
                {
                    self.working_monitors[idx].active = !mon.active;
                    if self.working_monitors[idx].active && self.working_monitors[idx].width == 0 {
                        self.working_monitors[idx].width = 1920;
                        self.working_monitors[idx].height = 1080;
                    }
                    display::normalize_monitor_positions(&mut self.working_monitors);
                    self.has_unsaved_edits = true;
                }

                if mon.active && !mon.is_primary {
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_STAR, icons::STAR_SVG, 13.5, Some(pal.ink_secondary)),
                                RichText::new("Hacer principal").size(12.5).color(pal.ink_primary),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0_f32, pal.hairline)),
                        )
                        .clicked()
                    {
                        for (i, m) in self.working_monitors.iter_mut().enumerate() {
                            m.is_primary = i == idx;
                        }
                        display::normalize_monitor_positions(&mut self.working_monitors);
                        self.has_unsaved_edits = true;
                    }
                }
            });
        });

        if !mon.active {
            ui.add_space(6.0);
            ui.label(
                RichText::new("Pantalla desactivada. Pulsa 'Activar pantalla' (o doble clic en la tarjeta) y luego 'Aplicar a Windows'.")
                    .size(12.5)
                    .color(pal.ink_secondary),
            );
            return;
        }

        ui.add_space(10.0);

        let tile_frame = || {
            egui::Frame::new()
                .fill(pal.bg_chrome)
                .stroke(Stroke::new(1.0_f32, pal.hairline))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(12, 10))
        };

        // Row 1 of 2x2 Grid: Resolución | Frecuencia
        ui.columns(2, |cols| {
            tile_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Resolución").size(11.5).color(pal.ink_secondary));
                ui.add_space(4.0);
                let combo_w = ui.available_width();
                egui::ComboBox::from_id_salt(format!("res_combo_{idx}"))
                    .selected_text(format!("{} × {}", mon.width, mon.height))
                    .width(combo_w)
                    .show_ui(ui, |ui| {
                        if modes.is_empty() {
                            for (w, h) in [(3840, 2160), (2560, 1440), (1920, 1080), (1600, 900), (1280, 720)] {
                                if ui
                                    .selectable_label(mon.width == w && mon.height == h, format!("{w} × {h}"))
                                    .clicked()
                                {
                                    self.working_monitors[idx].width = w;
                                    self.working_monitors[idx].height = h;
                                    self.has_unsaved_edits = true;
                                }
                            }
                        } else {
                            for opt in &modes {
                                let selected = mon.width == opt.width && mon.height == opt.height;
                                if ui
                                    .selectable_label(selected, format!("{} × {}", opt.width, opt.height))
                                    .clicked()
                                {
                                    self.working_monitors[idx].width = opt.width;
                                    self.working_monitors[idx].height = opt.height;
                                    if let Some(&top_hz) = opt.refresh_rates.first() {
                                        self.working_monitors[idx].refresh_hz = top_hz as f64;
                                    }
                                    self.has_unsaved_edits = true;
                                }
                            }
                        }
                    });
            });

            tile_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Frecuencia").size(11.5).color(pal.ink_secondary));
                ui.add_space(4.0);
                let current_hz = mon.refresh_hz.round() as u32;
                let rates: Vec<u32> = modes
                    .iter()
                    .find(|m| m.width == mon.width && m.height == mon.height)
                    .map(|m| m.refresh_rates.clone())
                    .filter(|r| !r.is_empty())
                    .unwrap_or_else(|| vec![165, 144, 120, 75, 60]);
                let combo_w = ui.available_width();
                egui::ComboBox::from_id_salt(format!("hz_combo_{idx}"))
                    .selected_text(format!("{current_hz} Hz"))
                    .width(combo_w)
                    .show_ui(ui, |ui| {
                        for hz in rates {
                            if ui
                                .selectable_label(current_hz == hz, format!("{hz} Hz"))
                                .clicked()
                            {
                                self.working_monitors[idx].refresh_hz = hz as f64;
                                self.has_unsaved_edits = true;
                            }
                        }
                    });
            });
        });

        ui.add_space(8.0);

        // Row 2 of 2x2 Grid: Orientación | Escala DPI
        ui.columns(2, |cols| {
            tile_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Orientación").size(11.5).color(pal.ink_secondary));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    for deg in [0u32, 90, 180, 270] {
                        let sel = mon.rotation_deg == deg;
                        if ui.selectable_label(sel, format!("{deg}°")).clicked() && !sel {
                            let was_portrait = mon.rotation_deg == 90 || mon.rotation_deg == 270;
                            let now_portrait = deg == 90 || deg == 270;
                            if was_portrait != now_portrait {
                                let w = self.working_monitors[idx].width;
                                let h = self.working_monitors[idx].height;
                                self.working_monitors[idx].width = h;
                                self.working_monitors[idx].height = w;
                            }
                            self.working_monitors[idx].rotation_deg = deg;
                            self.has_unsaved_edits = true;
                        }
                    }
                });
            });

            tile_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Escala DPI").size(11.5).color(pal.ink_secondary));
                ui.add_space(4.0);
                let cur_dpi = if mon.dpi_scale_percent > 0 {
                    mon.dpi_scale_percent
                } else {
                    100
                };
                let combo_w = ui.available_width();
                egui::ComboBox::from_id_salt(format!("dpi_combo_{idx}"))
                    .selected_text(format!("{cur_dpi}%"))
                    .width(combo_w)
                    .show_ui(ui, |ui| {
                        for pct in [100u32, 125, 150, 175, 200, 225, 250] {
                            if ui
                                .selectable_label(cur_dpi == pct, format!("{pct}%"))
                                .clicked()
                            {
                                self.working_monitors[idx].dpi_scale_percent = pct;
                                self.has_unsaved_edits = true;
                            }
                        }
                    });
            });
        });
    }

    fn render_settings_modal(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_settings_modal = false;
            return;
        }

        let pal = self.palette;
        if dim_backdrop(ctx, "settings_backdrop") {
            self.show_settings_modal = false;
            return;
        }

        if let Some(win_resp) = egui::Window::new("settings_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(510.0, 420.0))
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(20.0),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::svg_icon(
                        icons::URI_SETTINGS,
                        icons::SETTINGS_SVG,
                        17.0,
                        Some(pal.accent),
                    ));
                    ui.label(
                        RichText::new("Configuración")
                            .size(16.0)
                            .strong()
                            .color(pal.ink_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::image(icons::svg_icon(
                                    icons::URI_CLOSE,
                                    icons::CLOSE_SVG,
                                    14.0,
                                    Some(pal.ink_secondary),
                                ))
                                .fill(Color32::TRANSPARENT),
                            )
                            .clicked()
                        {
                            self.show_settings_modal = false;
                        }
                    });
                });

                ui.add_space(10.0);

                // Tabs: General | Atajos | Apariencia
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::General, "General")
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::General;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Hotkeys, "Atajos")
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Hotkeys;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Appearance, "Apariencia")
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Appearance;
                    }
                });
                ui.separator();
                ui.add_space(10.0);

                let mut settings_changed = false;

                match self.settings_tab {
                    SettingsTab::General => {
                        let mut start_win = self.settings.start_with_windows;
                        if ui
                            .checkbox(&mut start_win, "Iniciar automáticamente con Windows (minimizado)")
                            .changed()
                        {
                            match autostart::set_enabled(start_win) {
                                Ok(()) => {
                                    self.settings.start_with_windows = start_win;
                                    settings_changed = true;
                                    self.show_toast(
                                        if start_win {
                                            "Inicio con Windows activado"
                                        } else {
                                            "Inicio con Windows desactivado"
                                        },
                                        false,
                                    );
                                }
                                Err(e) => self.show_toast(e, true),
                            }
                        }

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Al cerrar (X):").size(12.5).color(pal.ink_secondary));
                            let cur_label = match self.settings.close_behavior {
                                CloseBehavior::Ask => "Preguntar siempre",
                                CloseBehavior::MinimizeToTray => "Minimizar a la bandeja",
                                CloseBehavior::Exit => "Cerrar por completo",
                            };
                            egui::ComboBox::from_id_salt("close_behavior_combo")
                                .selected_text(cur_label)
                                .width(180.0)
                                .show_ui(ui, |ui| {
                                    for (val, text) in [
                                        (CloseBehavior::Ask, "Preguntar siempre"),
                                        (CloseBehavior::MinimizeToTray, "Minimizar a la bandeja"),
                                        (CloseBehavior::Exit, "Cerrar por completo"),
                                    ] {
                                        if ui
                                            .selectable_label(self.settings.close_behavior == val, text)
                                            .clicked()
                                        {
                                            self.settings.close_behavior = val;
                                            settings_changed = true;
                                        }
                                    }
                                });
                        });

                        ui.add_space(16.0);
                        ui.label(RichText::new("Respaldo y perfiles").size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::image_and_text(
                                        icons::svg_icon(icons::URI_FOLDER, icons::FOLDER_SVG, 14.0, Some(pal.ink_primary)),
                                        RichText::new("Abrir carpeta").size(12.5),
                                    )
                                    .fill(pal.bg_elevated)
                                    .stroke(Stroke::new(1.0_f32, pal.hairline)),
                                )
                                .clicked()
                            {
                                let dir = profile::profiles_dir();
                                let _ = std::fs::create_dir_all(&dir);
                                let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                            }

                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Exportar (.json)").size(12.5))
                                        .fill(pal.bg_elevated)
                                        .stroke(Stroke::new(1.0_f32, pal.hairline)),
                                )
                                .clicked()
                            {
                                if let Some(path) = pick_json_file(true) {
                                    let profiles = self.shared_profiles.lock().unwrap().clone();
                                    match profile::export_profiles_to_file(&profiles, &path) {
                                        Ok(()) => self.show_toast("Perfiles exportados", false),
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }
                            }

                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Importar (.json)").size(12.5))
                                        .fill(pal.bg_elevated)
                                        .stroke(Stroke::new(1.0_f32, pal.hairline)),
                                )
                                .clicked()
                            {
                                if let Some(path) = pick_json_file(false) {
                                    match profile::import_profiles_from_file(&path) {
                                        Ok(list) => {
                                            let mut count = 0usize;
                                            for mut p in list {
                                                p.id = profile::generate_profile_id(&p.name);
                                                if profile::save_profile(&p).is_ok() {
                                                    self.shared_profiles.lock().unwrap().push(p);
                                                    count += 1;
                                                }
                                            }
                                            self.sync_hotkeys_and_tray();
                                            self.show_toast(format!("{count} perfiles importados"), false);
                                        }
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }
                            }
                        });

                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("CLI: display-deck.exe --apply \"Nombre\" | --save \"Nombre\" | --off | --minimized")
                                .monospace()
                                .size(11.0)
                                .color(pal.ink_secondary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("DisplayDeck v0.1.0 · Licencia GPL-3.0-or-later")
                                .size(11.0)
                                .color(pal.ink_muted),
                        );
                    }
                    SettingsTab::Hotkeys => {
                        ui.label(RichText::new("Acciones globales").size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(6.0);

                        let next_hk = self.settings.next_profile_hotkey.clone();
                        let off_hk = self.settings.turn_off_hotkey.clone();
                        let mut edit_req: Option<(HotkeyTarget, Option<HotkeyBinding>)> = None;
                        let mut clear_req: Option<HotkeyTarget> = None;

                        egui::Grid::new("global_hk_grid")
                            .num_columns(3)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new("Siguiente perfil").size(13.0).color(pal.ink_primary));
                                ui.label(
                                    RichText::new(
                                        next_hk
                                            .as_ref()
                                            .map(|h| h.display_label())
                                            .unwrap_or_else(|| "Sin asignar".to_string()),
                                    )
                                    .monospace()
                                    .size(12.0)
                                    .color(if next_hk.is_some() { pal.accent } else { pal.ink_muted }),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button("Editar").clicked() {
                                        edit_req = Some((HotkeyTarget::NextProfile, next_hk.clone()));
                                    }
                                    if next_hk.is_some() && ui.small_button("×").clicked() {
                                        clear_req = Some(HotkeyTarget::NextProfile);
                                    }
                                });
                                ui.end_row();

                                ui.label(RichText::new("Apagar monitores").size(13.0).color(pal.ink_primary));
                                ui.label(
                                    RichText::new(
                                        off_hk
                                            .as_ref()
                                            .map(|h| h.display_label())
                                            .unwrap_or_else(|| "Sin asignar".to_string()),
                                    )
                                    .monospace()
                                    .size(12.0)
                                    .color(if off_hk.is_some() { pal.accent } else { pal.ink_muted }),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button("Editar").clicked() {
                                        edit_req = Some((HotkeyTarget::TurnOffMonitors, off_hk.clone()));
                                    }
                                    if off_hk.is_some() && ui.small_button("×").clicked() {
                                        clear_req = Some(HotkeyTarget::TurnOffMonitors);
                                    }
                                });
                                ui.end_row();
                            });

                        ui.add_space(14.0);
                        ui.label(RichText::new("Perfiles guardados").size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(6.0);

                        let profiles = self.shared_profiles.lock().unwrap().clone();
                        if profiles.is_empty() {
                            ui.label(RichText::new("No hay perfiles guardados.").size(12.0).color(pal.ink_muted));
                        } else {
                            egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                                egui::Grid::new("profile_hk_grid")
                                    .num_columns(3)
                                    .spacing([12.0, 6.0])
                                    .show(ui, |ui| {
                                        for p in &profiles {
                                            ui.label(RichText::new(&p.name).size(12.5).color(pal.ink_primary));
                                            ui.label(
                                                RichText::new(
                                                    p.hotkey
                                                        .as_ref()
                                                        .map(|h| h.display_label())
                                                        .unwrap_or_else(|| "Sin asignar".to_string()),
                                                )
                                                .monospace()
                                                .size(12.0)
                                                .color(if p.hotkey.is_some() { pal.accent } else { pal.ink_muted }),
                                            );
                                            ui.horizontal(|ui| {
                                                if ui.button("Editar").clicked() {
                                                    edit_req = Some((
                                                        HotkeyTarget::Profile(p.id.clone()),
                                                        p.hotkey.clone(),
                                                    ));
                                                }
                                                if p.hotkey.is_some() && ui.small_button("×").clicked() {
                                                    clear_req = Some(HotkeyTarget::Profile(p.id.clone()));
                                                }
                                            });
                                            ui.end_row();
                                        }
                                    });
                            });
                        }

                        if let Some((target, existing)) = edit_req {
                            self.open_hotkey_modal(ctx, target, existing.as_ref());
                        }
                        if let Some(target) = clear_req {
                            self.apply_hotkey_target(target, None);
                        }
                    }
                    SettingsTab::Appearance => {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Tema:").size(12.5).color(pal.ink_secondary));
                            if ui.selectable_label(!self.settings.light_mode, "Oscuro").clicked()
                                && self.settings.light_mode
                            {
                                self.settings.light_mode = false;
                                settings_changed = true;
                            }
                            if ui.selectable_label(self.settings.light_mode, "Claro").clicked()
                                && !self.settings.light_mode
                            {
                                self.settings.light_mode = true;
                                settings_changed = true;
                            }
                        });

                        ui.add_space(12.0);
                        ui.label(RichText::new("Color de acento:").size(12.5).color(pal.ink_secondary));
                        ui.add_space(6.0);
                        for row in ACCENT_PRESETS.chunks(6) {
                            ui.horizontal(|ui| {
                                for &(key, label, dark_col, light_col) in row {
                                    let swatch_col = if self.settings.light_mode { light_col } else { dark_col };
                                    let selected = self.settings.accent_color == key;
                                    let (s_rect, s_resp) = ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                                    ui.painter().circle_filled(s_rect.center(), 9.5, swatch_col);
                                    if selected {
                                        ui.painter().circle_stroke(
                                            s_rect.center(),
                                            11.5,
                                            Stroke::new(1.8_f32, pal.ink_primary),
                                        );
                                    }
                                    if s_resp.on_hover_text(label).clicked() && !selected {
                                        self.settings.accent_color = key.to_string();
                                        settings_changed = true;
                                    }
                                }
                            });
                        }
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Personalizado:").size(12.0).color(pal.ink_secondary));
                            let mut custom_col = pal.accent;
                            if egui::color_picker::color_edit_button_srgba(
                                ui,
                                &mut custom_col,
                                egui::color_picker::Alpha::Opaque,
                            )
                            .changed()
                            {
                                self.settings.accent_color = format!(
                                    "#{:02X}{:02X}{:02X}",
                                    custom_col.r(),
                                    custom_col.g(),
                                    custom_col.b()
                                );
                                settings_changed = true;
                            }
                            if self.settings.accent_color.starts_with('#') {
                                ui.label(
                                    RichText::new(&self.settings.accent_color)
                                        .monospace()
                                        .size(11.5)
                                        .color(pal.ink_secondary),
                                );
                            }
                        });
                    }
                }

                if settings_changed {
                    self.palette = Palette::from_settings(&self.settings);
                    apply_palette_theme(ctx, &self.palette);
                    *self.shared_settings.lock().unwrap() = self.settings.clone();
                    if let Err(e) = profile::save_settings(&self.settings) {
                        self.show_toast(e, true);
                    }
                }
            })
        {
            ctx.move_to_top(win_resp.response.layer_id);
        }
    }

    fn render_hotkey_modal(&mut self, ctx: &egui::Context) {
        let Some(target) = self.hotkey_modal_target.clone() else {
            return;
        };

        if !self.hotkey_listening && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.hotkey_modal_target = None;
            return;
        }

        let pal = self.palette;
        if dim_backdrop(ctx, "hotkey_backdrop") {
            self.hotkey_modal_target = None;
            return;
        }

        if let Some(win_resp) = egui::Window::new("hotkey_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(410.0, 260.0))
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(20.0),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add(icons::svg_icon(
                        icons::URI_KEYBOARD,
                        icons::KEYBOARD_SVG,
                        17.0,
                        Some(pal.accent),
                    ));
                    ui.label(
                        RichText::new("Asignar atajo global")
                            .size(16.0)
                            .strong()
                            .color(pal.ink_primary),
                    );
                });

                ui.add_space(10.0);

                egui::Frame::new()
                    .fill(pal.bg_desk)
                    .stroke(Stroke::new(
                        1.0_f32,
                        if self.hotkey_listening { pal.accent } else { pal.hairline },
                    ))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            if self.hotkey_listening {
                                ui.label(
                                    RichText::new("Pulsa tu combinación (ej. Ctrl + Alt + 1)")
                                        .color(pal.accent)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new("O configúralo manualmente abajo")
                                        .size(11.5)
                                        .color(pal.ink_secondary),
                                );
                            } else {
                                ui.label(
                                    RichText::new(self.hotkey_draft.display_label())
                                        .size(15.5)
                                        .strong()
                                        .color(pal.ink_primary),
                                );
                                if ui.small_button("Capturar de nuevo").clicked() {
                                    self.hotkey_listening = true;
                                }
                            }
                        });
                    });

                ui.add_space(12.0);
                ui.label(RichText::new("Selección manual:").size(12.0).color(pal.ink_secondary));
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.toggle_value(&mut self.hotkey_draft.ctrl, "Ctrl");
                    ui.toggle_value(&mut self.hotkey_draft.alt, "Alt");
                    ui.toggle_value(&mut self.hotkey_draft.shift, "Shift");
                    ui.toggle_value(&mut self.hotkey_draft.super_key, "Win");

                    let current_label = HOTKEY_CHOICES
                        .iter()
                        .find(|(code, _)| *code == self.hotkey_draft.key)
                        .map(|(_, lbl)| *lbl)
                        .unwrap_or(&self.hotkey_draft.key);

                    egui::ComboBox::from_id_salt("manual_hotkey_key")
                        .selected_text(current_label)
                        .width(88.0)
                        .show_ui(ui, |ui| {
                            for &(code, label) in HOTKEY_CHOICES {
                                if ui
                                    .selectable_label(self.hotkey_draft.key == code, label)
                                    .clicked()
                                {
                                    self.hotkey_draft.key = code.to_string();
                                    self.hotkey_listening = false;
                                }
                            }
                        });
                });

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Guardar atajo").color(Color32::WHITE).strong())
                                .fill(pal.accent),
                        )
                        .clicked()
                    {
                        let binding = self.hotkey_draft.clone();
                        self.hotkey_modal_target = None;
                        self.apply_hotkey_target(target.clone(), Some(binding));
                    }

                    if ui.button("Quitar atajo").clicked() {
                        self.hotkey_modal_target = None;
                        self.apply_hotkey_target(target, None);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Cancelar").clicked() {
                            self.hotkey_modal_target = None;
                        }
                    });
                });
            })
        {
            ctx.move_to_top(win_resp.response.layer_id);
        }
    }

    fn render_revert_modal(&mut self, ctx: &egui::Context) {
        let Some(rev) = &self.pending_revert else {
            return;
        };
        let secs = rev
            .deadline
            .saturating_duration_since(Instant::now())
            .as_secs()
            + 1;

        let pal = self.palette;
        let _ = dim_backdrop(ctx, "revert_backdrop");

        if let Some(win_resp) = egui::Window::new("revert_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(390.0, 155.0))
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .stroke(Stroke::new(1.2_f32, pal.accent))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(20.0),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("¿Conservar esta configuración de pantallas?")
                        .size(15.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "Se revertirá automáticamente en {secs} segundos si no confirmas."
                    ))
                    .size(13.0)
                    .color(pal.ink_secondary),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Conservar cambios").color(Color32::WHITE).strong())
                                .fill(pal.accent),
                        )
                        .clicked()
                    {
                        self.pending_revert = None;
                        self.show_toast("Cambios confirmados", false);
                    }
                    if ui.button("Revertir ahora").clicked() {
                        if let Some(rev) = self.pending_revert.take() {
                            let _ = display::apply_captured_config(&rev.previous_config);
                            self.refresh_live();
                            self.load_working_from_selection();
                            self.show_toast("Configuración revertida", false);
                        }
                    }
                });
            })
        {
            ctx.move_to_top(win_resp.response.layer_id);
        }
    }

    fn render_close_modal(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_close_modal = false;
            return;
        }

        let pal = self.palette;
        if dim_backdrop(ctx, "close_backdrop") {
            self.show_close_modal = false;
            return;
        }

        if let Some(win_resp) = egui::Window::new("close_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(410.0, 185.0))
            .frame(
                egui::Frame::new()
                    .fill(pal.bg_chrome)
                    .stroke(Stroke::new(1.0_f32, pal.hairline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(20.0),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("¿Qué deseas hacer al cerrar?")
                            .size(15.5)
                            .strong()
                            .color(pal.ink_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::image(icons::svg_icon(
                                    icons::URI_CLOSE,
                                    icons::CLOSE_SVG,
                                    14.0,
                                    Some(pal.ink_secondary),
                                ))
                                .fill(Color32::TRANSPARENT),
                            )
                            .clicked()
                        {
                            self.show_close_modal = false;
                        }
                    });
                });

                ui.add_space(6.0);
                ui.label(
                    RichText::new("Si minimizas a la bandeja, tus atajos globales seguirán activos.")
                        .size(12.5)
                        .color(pal.ink_secondary),
                );
                ui.add_space(10.0);

                ui.checkbox(
                    &mut self.remember_close_choice,
                    "Recordar mi elección (configurable en Ajustes)",
                );

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Minimizar a la bandeja")
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(pal.accent),
                        )
                        .clicked()
                    {
                        if self.remember_close_choice {
                            self.settings.close_behavior = CloseBehavior::MinimizeToTray;
                            *self.shared_settings.lock().unwrap() = self.settings.clone();
                            let _ = profile::save_settings(&self.settings);
                        }
                        self.show_close_modal = false;
                        self.hide_to_tray(ctx);
                    }

                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Cerrar por completo").color(pal.danger),
                            )
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline)),
                        )
                        .clicked()
                    {
                        if self.remember_close_choice {
                            self.settings.close_behavior = CloseBehavior::Exit;
                            *self.shared_settings.lock().unwrap() = self.settings.clone();
                            let _ = profile::save_settings(&self.settings);
                        }
                        self.show_close_modal = false;
                        self.should_quit = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                });
            })
        {
            ctx.move_to_top(win_resp.response.layer_id);
        }
    }
}

fn dim_backdrop(ctx: &egui::Context, id: &str) -> bool {
    let screen = ctx.screen_rect();
    let mut clicked = false;
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click());
            clicked = resp.clicked();
            ui.painter().rect_filled(
                screen,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(9, 9, 11, 175),
            );
        });
    clicked
}

fn ghost_icon_btn(
    ui: &mut egui::Ui,
    pal: &Palette,
    uri: &'static str,
    bytes: &'static [u8],
    label: &str,
    tooltip: &str,
) -> bool {
    ui.add(
        egui::Button::image_and_text(
            icons::svg_icon(uri, bytes, 14.0, Some(pal.ink_secondary)),
            RichText::new(label).size(12.5).color(pal.ink_primary),
        )
        .fill(Color32::TRANSPARENT),
    )
    .on_hover_text(tooltip)
    .clicked()
}

fn flush_win_btn(
    ui: &mut egui::Ui,
    pal: &Palette,
    uri: &'static str,
    bytes: &'static [u8],
    is_close: bool,
    tooltip: &str,
) -> bool {
    let size = Vec2::new(34.0, 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        let fill = if is_close { pal.danger } else { pal.bg_hover };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(5), fill);
    }
    let tint = if resp.hovered() && is_close {
        Color32::WHITE
    } else if resp.hovered() {
        pal.ink_primary
    } else {
        pal.ink_secondary
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(14.0));
    icons::svg_icon(uri, bytes, 14.0, Some(tint)).paint_at(ui, icon_rect);
    resp.on_hover_text(tooltip).clicked()
}

fn handle_frameless_resize(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let screen = ctx.screen_rect();
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let m = 6.0;
    let left = pos.x < screen.left() + m;
    let right = pos.x > screen.right() - m;
    let top = pos.y < screen.top() + m;
    let bottom = pos.y > screen.bottom() - m;

    let dir = match (left, right, top, bottom) {
        (true, _, true, _) => Some(ResizeDirection::NorthWest),
        (_, true, true, _) => Some(ResizeDirection::NorthEast),
        (true, _, _, true) => Some(ResizeDirection::SouthWest),
        (_, true, _, true) => Some(ResizeDirection::SouthEast),
        (true, _, _, _) => Some(ResizeDirection::West),
        (_, true, _, _) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    };

    if let Some(d) = dir {
        let icon = match d {
            ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
            ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
            ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
            ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
        };
        ctx.set_cursor_icon(icon);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
        }
    }
}

fn sidebar_live_row(
    ui: &mut egui::Ui,
    pal: &Palette,
    title: &str,
    subtitle: &str,
    selected: bool,
) -> bool {
    let bg = if selected { pal.bg_row_active } else { Color32::TRANSPARENT };
    let frame_resp = egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin {
            left: 12,
            right: 8,
            top: 7,
            bottom: 7,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .strong()
                    .color(if selected { pal.ink_primary } else { pal.ink_secondary })
                    .size(13.5),
            );
            ui.label(RichText::new(subtitle).color(pal.ink_muted).size(11.5));
        });

    let r = frame_resp.response.rect;
    if selected {
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(r.left(), r.top() + 5.0),
                Pos2::new(r.left() + 2.5, r.bottom() - 5.0),
            ),
            CornerRadius::same(1),
            pal.accent,
        );
    }

    ui.interact(r, ui.make_persistent_id("live_row"), Sense::click())
        .clicked()
}

fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Remove heavy unused bundled fonts to reduce memory footprint
    fonts.font_data.remove("Ubuntu-Light");
    fonts.font_data.remove("Hack");

    let prop_bytes = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf")
        .or_else(|_| std::fs::read("C:\\Windows\\Fonts\\arial.ttf"));
    if let Ok(bytes) = prop_bytes {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.clear();
            family.push("segoe_ui".to_owned());
        }
    }

    let mono_bytes = std::fs::read("C:\\Windows\\Fonts\\CascadiaMono.ttf")
        .or_else(|_| std::fs::read("C:\\Windows\\Fonts\\consola.ttf"));
    if let Ok(bytes) = mono_bytes {
        fonts
            .font_data
            .insert("cascadia_mono".to_owned(), Arc::new(FontData::from_owned(bytes)));
        if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
            family.clear();
            family.push("cascadia_mono".to_owned());
        }
    }

    ctx.set_fonts(fonts);
}

fn apply_palette_theme(ctx: &egui::Context, pal: &Palette) {
    let mut visuals = if pal.light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.window_fill = pal.bg_chrome;
    visuals.panel_fill = pal.bg_workspace;
    visuals.extreme_bg_color = pal.bg_desk;
    visuals.faint_bg_color = pal.bg_elevated;
    visuals.window_stroke = Stroke::new(1.0_f32, pal.hairline);

    let radius = CornerRadius::same(6);
    visuals.widgets.noninteractive.bg_fill = pal.bg_elevated;
    visuals.widgets.noninteractive.weak_bg_fill = pal.bg_elevated;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.ink_secondary);
    visuals.widgets.noninteractive.corner_radius = radius;

    visuals.widgets.inactive.bg_fill = pal.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = pal.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.ink_primary);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = pal.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = pal.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.65));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.ink_primary);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.weak_bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = radius;

    visuals.widgets.open.bg_fill = pal.bg_hover;
    visuals.widgets.open.weak_bg_fill = pal.bg_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, pal.ink_primary);
    visuals.widgets.open.corner_radius = radius;

    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.window_corner_radius = CornerRadius::same(10);
    ctx.set_visuals(visuals);
}

fn pick_json_file(save: bool) -> Option<std::path::PathBuf> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT,
        OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let filter: Vec<u16> = OsStr::new("DisplayDeck Profiles (*.json)\0*.json\0Todos (*.*)\0*.*\0\0")
        .encode_wide()
        .collect();
    let def_ext: Vec<u16> = OsStr::new("json\0").encode_wide().collect();
    let mut file_buf = [0u16; 512];
    if save {
        let default_name: Vec<u16> = OsStr::new("display-deck-profiles.json")
            .encode_wide()
            .collect();
        let len = default_name.len().min(file_buf.len() - 1);
        file_buf[..len].copy_from_slice(&default_name[..len]);
    }

    let mut ofn = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(file_buf.as_mut_ptr()),
        nMaxFile: file_buf.len() as u32,
        lpstrDefExt: PCWSTR(def_ext.as_ptr()),
        Flags: OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | if save { OFN_OVERWRITEPROMPT } else { Default::default() },
        ..Default::default()
    };

    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut ofn).as_bool()
        } else {
            GetOpenFileNameW(&mut ofn).as_bool()
        }
    };
    if !ok {
        return None;
    }
    let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(&file_buf[..end])))
}

fn egui_key_to_code_name(key: Key) -> Option<&'static str> {
    match key {
        Key::Num0 => Some("Digit0"),
        Key::Num1 => Some("Digit1"),
        Key::Num2 => Some("Digit2"),
        Key::Num3 => Some("Digit3"),
        Key::Num4 => Some("Digit4"),
        Key::Num5 => Some("Digit5"),
        Key::Num6 => Some("Digit6"),
        Key::Num7 => Some("Digit7"),
        Key::Num8 => Some("Digit8"),
        Key::Num9 => Some("Digit9"),
        Key::A => Some("KeyA"),
        Key::B => Some("KeyB"),
        Key::C => Some("KeyC"),
        Key::D => Some("KeyD"),
        Key::E => Some("KeyE"),
        Key::F => Some("KeyF"),
        Key::G => Some("KeyG"),
        Key::H => Some("KeyH"),
        Key::I => Some("KeyI"),
        Key::J => Some("KeyJ"),
        Key::K => Some("KeyK"),
        Key::L => Some("KeyL"),
        Key::M => Some("KeyM"),
        Key::N => Some("KeyN"),
        Key::O => Some("KeyO"),
        Key::P => Some("KeyP"),
        Key::Q => Some("KeyQ"),
        Key::R => Some("KeyR"),
        Key::S => Some("KeyS"),
        Key::T => Some("KeyT"),
        Key::U => Some("KeyU"),
        Key::V => Some("KeyV"),
        Key::W => Some("KeyW"),
        Key::X => Some("KeyX"),
        Key::Y => Some("KeyY"),
        Key::Z => Some("KeyZ"),
        Key::F1 => Some("F1"),
        Key::F2 => Some("F2"),
        Key::F3 => Some("F3"),
        Key::F4 => Some("F4"),
        Key::F5 => Some("F5"),
        Key::F6 => Some("F6"),
        Key::F7 => Some("F7"),
        Key::F8 => Some("F8"),
        Key::F9 => Some("F9"),
        Key::F10 => Some("F10"),
        Key::F11 => Some("F11"),
        Key::F12 => Some("F12"),
        _ => None,
    }
}
