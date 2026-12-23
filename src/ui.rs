// SPDX-License-Identifier: GPL-3.0-or-later

use crate::audio::{self, AudioDevice};
use crate::autostart;
use crate::display::{self, CapturedDisplayConfig, ResolutionModes};
use crate::hotkeys::HotkeyManager;
use crate::i18n::{self, Language, Strings, LANGUAGE_CHOICES};
use crate::icons;
use crate::profile::{
    self, AppSettings, CloseBehavior, DisplayProfile, HotkeyBinding, MonitorSummary,
    UpdateCheckFrequency,
};
use crate::tray::TrayManager;
use crate::updater::{self, ReleaseInfo, UpdateCheckResult};
use crossbeam_channel::{Receiver, Sender};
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
    DisplayTopologyChanged,
    ApplyProfileById(String),
    EditProfileHotkey(String),
    TurnOffMonitors,
    UpdateCheckFinished {
        result: Result<UpdateCheckResult, String>,
        auto_triggered: bool,
    },
    UpdateInstallFinished(Result<std::path::PathBuf, String>),
    QuitApp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SettingsTab {
    General,
    Language,
    Hotkeys,
    Appearance,
    Updates,
}

#[derive(Debug, Clone)]
enum UpdateUiState {
    Idle,
    Checking,
    UpToDate(Option<ReleaseInfo>),
    Available(ReleaseInfo),
    Downloading,
    Error(String),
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
pub(crate) struct Palette {
    pub(crate) light: bool,
    pub(crate) bg_desk: Color32,
    pub(crate) bg_workspace: Color32,
    pub(crate) bg_chrome: Color32,
    pub(crate) bg_elevated: Color32,
    pub(crate) bg_hover: Color32,
    pub(crate) bg_row_active: Color32,
    pub(crate) hairline: Color32,
    pub(crate) ink_primary: Color32,
    pub(crate) ink_secondary: Color32,
    pub(crate) ink_muted: Color32,
    pub(crate) accent: Color32,
    pub(crate) danger: Color32,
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
    pub(crate) fn from_settings(s: &AppSettings) -> Self {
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
    pub event_tx: Sender<AppEvent>,
    pub event_rx: Receiver<AppEvent>,
    pub window_visible: Arc<AtomicBool>,
    pub last_applied_profile_id: Arc<Mutex<Option<String>>>,
    pub should_quit: bool,
    hidden_at: Option<Instant>,
    pending_initial_hide: bool,
    live_comm_audio_enabled: bool,
    show_audio_comm_help: bool,

    update_state: UpdateUiState,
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
    hotkey_prev_down: [bool; 256],

    pending_revert: Option<PendingRevert>,
    toast: Option<ToastMessage>,
}

impl DisplayDeckApp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        shared_profiles: Arc<Mutex<Vec<DisplayProfile>>>,
        shared_settings: Arc<Mutex<AppSettings>>,
        hotkey_manager: Option<HotkeyManager>,
        tray_manager: Option<TrayManager>,
        event_tx: Sender<AppEvent>,
        event_rx: Receiver<AppEvent>,
        window_visible: Arc<AtomicBool>,
        last_applied_profile_id: Arc<Mutex<Option<String>>>,
    ) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let settings = shared_settings.lock().unwrap().clone();
        setup_fonts(&cc.egui_ctx, i18n::resolve_language(&settings.language));
        let palette = Palette::from_settings(&settings);
        apply_palette_theme(&cc.egui_ctx, &palette);

        let live_config = display::capture_current_config().ok();
        let audio_devices_cache = audio::list_playback_devices();
        let live_comm_audio_enabled = has_distinct_comm_audio(&audio_devices_cache);
        let (initial_selection, working_monitors, rename_buffer) = {
            let guard = shared_profiles.lock().unwrap();
            if let Some(first) = guard.first() {
                let mons = if let Some(ref live) = live_config {
                    display::merge_live_monitors_as_disabled(&first.monitors, &live.monitors)
                } else {
                    first.monitors.clone()
                };
                (
                    ViewSelection::Profile(first.id.clone()),
                    mons,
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

        let auto_check = updater::should_auto_check(&settings, profile::now_unix());
        let initially_hidden = !window_visible.load(Ordering::Relaxed);
        if initially_hidden {
            cc.egui_ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        let mut app = Self {
            shared_profiles,
            shared_settings,
            settings,
            live_config,
            hotkey_manager,
            tray_manager,
            event_tx,
            event_rx,
            window_visible,
            last_applied_profile_id,
            should_quit: false,
            hidden_at: if initially_hidden { Some(Instant::now()) } else { None },
            pending_initial_hide: initially_hidden,
            live_comm_audio_enabled,
            show_audio_comm_help: false,
            update_state: UpdateUiState::Idle,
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
            hotkey_prev_down: [false; 256],
            pending_revert: None,
            toast: None,
        };
        if auto_check {
            app.start_update_check(&cc.egui_ctx, true);
        }
        app
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.window_visible.store(false, Ordering::Relaxed);
        self.hidden_at = Some(Instant::now());
        self.available_modes_cache.clear();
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

    fn lang(&self) -> Language {
        i18n::resolve_language(&self.settings.language)
    }

    fn s(&self) -> &'static Strings {
        i18n::tr(self.lang())
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        let msg: String = text.into();
        if is_error {
            crate::logger::error(&msg);
        } else {
            crate::logger::info(&msg);
        }
        self.toast = Some(ToastMessage {
            text: msg,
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
                    self.working_monitors = if let Some(ref live) = self.live_config {
                        display::merge_live_monitors_as_disabled(&p.monitors, &live.monitors)
                    } else {
                        p.monitors.clone()
                    };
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
        self.audio_devices_cache = audio::list_playback_devices();
        if has_distinct_comm_audio(&self.audio_devices_cache) {
            self.live_comm_audio_enabled = true;
        }
        match display::capture_current_config() {
            Ok(cfg) => {
                self.live_config = Some(cfg);
                self.available_modes_cache.clear();
                if !self.has_unsaved_edits {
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
            let _ = tm.rebuild_menu(&profiles, self.lang());
        }
    }

    fn apply_profile_by_id(&mut self, id: &str) {
        let s = self.s();
        let profile = {
            let guard = self.shared_profiles.lock().unwrap();
            guard.iter().find(|p| p.id == id).cloned()
        };
        let Some(profile) = profile else {
            self.show_toast(s.profile_not_found, true);
            return;
        };
        match display::apply_profile(&profile) {
            Ok(()) => {
                *self.last_applied_profile_id.lock().unwrap() = Some(id.to_string());
                if let Err(e) = audio::apply_profile_audio(
                    profile.audio_device_id.as_deref(),
                    profile.audio_comm_device_id.as_deref(),
                ) {
                    self.show_toast(e, true);
                }
                self.has_unsaved_edits = false;
                self.refresh_live();
                self.show_toast(
                    format!("{}{}{}", s.profile_applied_prefix, profile.name, s.profile_applied_suffix),
                    false,
                );
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn apply_working_monitors_to_windows(&mut self) {
        let s = self.s();
        let prev_cfg = match display::capture_current_config() {
            Ok(c) => c,
            Err(e) => {
                self.show_toast(e, true);
                return;
            }
        };

        match display::apply_monitor_edits(
            &prev_cfg.paths,
            &prev_cfg.modes,
            &prev_cfg.adapters,
            &self.working_monitors,
        ) {
            Ok(()) => {
                if self.selection == ViewSelection::LiveState {
                    self.has_unsaved_edits = false;
                }
                self.pending_revert = Some(PendingRevert {
                    previous_config: prev_cfg,
                    deadline: Instant::now() + Duration::from_secs(15),
                });
                if let Ok(new_cfg) = display::capture_current_config() {
                    self.live_config = Some(new_cfg);
                }
                self.show_toast(s.config_applied_confirm, false);
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn save_working_edits_into_profile(&mut self, id: &str) {
        let s = self.s();
        display::normalize_monitor_positions(&mut self.working_monitors);
        let mut save_err: Option<String> = None;
        let mut saved_name = String::new();
        let live_cfg = self.live_config.clone();
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                p.monitors = self.working_monitors.clone();
                if let Some(ref cfg) = live_cfg {
                    p.adapters = cfg.adapters.clone();
                    p.paths = cfg.paths.clone();
                    p.modes = cfg.modes.clone();
                }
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
            self.show_toast(format!("{} '{saved_name}'", s.changes_saved_prefix), false);
        }
    }

    fn create_profile_from_live(&mut self, name: String) {
        let s = self.s();
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            self.show_toast(s.enter_profile_name, true);
            return;
        }
        self.audio_devices_cache = audio::list_playback_devices();
        let default_audio = self.audio_devices_cache.iter().find(|d| d.is_default).cloned();
        let comm_audio = self
            .audio_devices_cache
            .iter()
            .find(|d| d.is_default_communications)
            .filter(|d| default_audio.as_ref().map(|def| def.id.as_str()) != Some(d.id.as_str()))
            .cloned();

        match display::capture_current_config() {
            Ok(cfg) => {
                let monitors = if self.selection == ViewSelection::LiveState && self.has_unsaved_edits
                {
                    let mut m = self.working_monitors.clone();
                    display::normalize_monitor_positions(&mut m);
                    m
                } else {
                    cfg.monitors.clone()
                };
                let id = profile::generate_profile_id(&trimmed);
                let new_prof = DisplayProfile {
                    id: id.clone(),
                    name: trimmed.clone(),
                    hotkey: None,
                    created_at_unix: profile::now_unix(),
                    monitors,
                    adapters: cfg.adapters.clone(),
                    paths: cfg.paths.clone(),
                    modes: cfg.modes.clone(),
                    audio_device_id: default_audio.as_ref().map(|d| d.id.clone()),
                    audio_device_name: default_audio.map(|d| d.name),
                    audio_comm_device_id: comm_audio.as_ref().map(|d| d.id.clone()),
                    audio_comm_device_name: comm_audio.map(|d| d.name),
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
                self.show_toast(
                    format!("{}{}{}", s.profile_saved_prefix, trimmed, s.profile_saved_suffix),
                    false,
                );
            }
            Err(e) => self.show_toast(e, true),
        }
    }

    fn duplicate_profile_by_id(&mut self, id: &str) {
        let s = self.s();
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
        self.show_toast(
            format!("{}{}{}", s.profile_created_prefix, new_name, s.profile_created_suffix),
            false,
        );
    }

    fn update_profile_layout_from_live(&mut self, id: &str) {
        let s = self.s();
        self.audio_devices_cache = audio::list_playback_devices();
        let default_audio = self.audio_devices_cache.iter().find(|d| d.is_default).cloned();
        let comm_audio = self
            .audio_devices_cache
            .iter()
            .find(|d| d.is_default_communications)
            .filter(|d| default_audio.as_ref().map(|def| def.id.as_str()) != Some(d.id.as_str()))
            .cloned();
        let cfg = match display::capture_current_config() {
            Ok(c) => c,
            Err(e) => {
                self.show_toast(e, true);
                return;
            }
        };
        let monitors = if self.selection == ViewSelection::LiveState && self.has_unsaved_edits {
            let mut m = self.working_monitors.clone();
            display::normalize_monitor_positions(&mut m);
            m
        } else {
            cfg.monitors.clone()
        };
        let mut updated_name = String::new();
        let mut save_err: Option<String> = None;
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                p.monitors = monitors;
                p.adapters = cfg.adapters.clone();
                p.paths = cfg.paths.clone();
                p.modes = cfg.modes.clone();
                p.audio_device_id = default_audio.as_ref().map(|d| d.id.clone());
                p.audio_device_name = default_audio.map(|d| d.name);
                p.audio_comm_device_id = comm_audio.as_ref().map(|d| d.id.clone());
                p.audio_comm_device_name = comm_audio.map(|d| d.name);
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
        self.show_toast(
            format!("{}{}{}", s.layout_updated_prefix, updated_name, s.layout_updated_suffix),
            false,
        );
    }

    fn set_profile_hotkey(&mut self, id: &str, hotkey: Option<HotkeyBinding>) {
        let s = self.s();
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
                Some(hk) => self.show_toast(
                    format!("{}{}{}", s.hotkey_assigned_prefix, hk.display_label(), s.hotkey_assigned_suffix),
                    false,
                ),
                None => self.show_toast(s.hotkey_removed, false),
            }
        }
    }

    fn rename_profile(&mut self, id: &str, new_name: &str) {
        let s = self.s();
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
            self.show_toast(s.name_updated, false);
        }
    }

    fn delete_profile_by_id(&mut self, id: &str) {
        let s = self.s();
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
        self.show_toast(s.profile_deleted, false);
    }

    fn start_update_check(&mut self, ctx: &egui::Context, auto_triggered: bool) {
        if matches!(
            self.update_state,
            UpdateUiState::Checking | UpdateUiState::Downloading
        ) {
            return;
        }
        self.update_state = UpdateUiState::Checking;
        let tx = self.event_tx.clone();
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || {
            let result = updater::check_for_update();
            let _ = tx.send(AppEvent::UpdateCheckFinished {
                result,
                auto_triggered,
            });
            ctx_clone.request_repaint();
        });
    }

    fn start_update_install(&mut self, ctx: &egui::Context, download_url: &str) {
        if matches!(self.update_state, UpdateUiState::Downloading) {
            return;
        }
        self.update_state = UpdateUiState::Downloading;
        let url = download_url.to_string();
        let tx = self.event_tx.clone();
        let ctx_clone = ctx.clone();
        std::thread::spawn(move || {
            let res = updater::download_and_install(&url);
            let _ = tx.send(AppEvent::UpdateInstallFinished(res));
            ctx_clone.request_repaint();
        });
    }

    fn process_events(&mut self, ctx: &egui::Context) {
        let s = self.s();
        while let Ok(ev) = self.event_rx.try_recv() {
            match ev {
                AppEvent::ShowWindow => {
                    self.window_visible.store(true, Ordering::Relaxed);
                    self.hidden_at = None;
                    self.pending_initial_hide = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.refresh_live();
                }
                AppEvent::DisplayTopologyChanged => {
                    if !self.has_unsaved_edits {
                        self.refresh_live();
                    } else {
                        self.audio_devices_cache = audio::list_playback_devices();
                    }
                }
                AppEvent::ApplyProfileById(id) => self.apply_profile_by_id(&id),
                AppEvent::EditProfileHotkey(pid) => {
                    self.window_visible.store(true, Ordering::Relaxed);
                    self.hidden_at = None;
                    self.pending_initial_hide = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    self.selection = ViewSelection::Profile(pid.clone());
                    self.load_working_from_selection();
                    let existing_hk = {
                        let guard = self.shared_profiles.lock().unwrap();
                        guard
                            .iter()
                            .find(|p| p.id == pid)
                            .and_then(|p| p.hotkey.clone())
                    };
                    self.open_hotkey_modal(ctx, HotkeyTarget::Profile(pid), existing_hk.as_ref());
                }
                AppEvent::TurnOffMonitors => {
                    display::turn_off_monitors();
                    self.show_toast(s.turning_off_monitors, false);
                }
                AppEvent::UpdateCheckFinished {
                    result,
                    auto_triggered,
                } => {
                    self.settings.last_update_check_unix = profile::now_unix();
                    *self.shared_settings.lock().unwrap() = self.settings.clone();
                    let _ = profile::save_settings(&self.settings);

                    match result {
                        Ok(res) if res.is_newer => {
                            if let Some(info) = res.latest {
                                if auto_triggered && self.settings.auto_install_updates {
                                    if let Some(url) = info.download_url.clone() {
                                        self.update_state = UpdateUiState::Available(info);
                                        self.start_update_install(ctx, &url);
                                        continue;
                                    }
                                }
                                let tag = info.tag_name.clone();
                                self.update_state = UpdateUiState::Available(info);
                                self.show_toast(
                                    format!("{} {tag}", s.update_available_prefix),
                                    false,
                                );
                            }
                        }
                        Ok(res) => {
                            self.update_state = UpdateUiState::UpToDate(res.latest);
                            if !auto_triggered {
                                self.show_toast(s.up_to_date, false);
                            }
                        }
                        Err(e) => {
                            self.update_state = UpdateUiState::Error(e.clone());
                            if !auto_triggered {
                                self.show_toast(format!("{} {e}", s.update_error_prefix), true);
                            }
                        }
                    }
                }
                AppEvent::UpdateInstallFinished(res) => match res {
                    Ok(exe_path) => {
                        self.show_toast(s.update_installed_restarting, false);
                        if std::process::Command::new(&exe_path)
                            .arg("--relaunch")
                            .spawn()
                            .is_ok()
                        {
                            self.should_quit = true;
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    }
                    Err(e) => {
                        self.update_state = UpdateUiState::Error(e.clone());
                        self.show_toast(format!("{} {e}", s.update_error_prefix), true);
                    }
                },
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
        self.hotkey_listening = false;
    }

    fn apply_hotkey_target(&mut self, target: HotkeyTarget, binding: Option<HotkeyBinding>) {
        let s = self.s();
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
                        format!(
                            "{}{}{}",
                            s.hotkey_next_assigned_prefix,
                            hk.display_label(),
                            s.hotkey_next_assigned_suffix
                        )
                    } else {
                        s.hotkey_next_removed.to_string()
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
                        format!(
                            "{}{}{}",
                            s.hotkey_off_assigned_prefix,
                            hk.display_label(),
                            s.hotkey_off_assigned_suffix
                        )
                    } else {
                        s.hotkey_off_removed.to_string()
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
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if !focused {
            self.hotkey_listening = false;
            self.sync_hotkeys_and_tray();
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(25));

        let cur = snapshot_vk_state();
        if cur[0x1B] && !self.hotkey_prev_down[0x1B] {
            self.hotkey_listening = false;
            self.hotkey_prev_down = cur;
            self.sync_hotkeys_and_tray();
            return;
        }

        let mut captured_code: Option<&'static str> = None;
        for &(vk, code_name) in WIN_VK_MAP {
            let idx = vk as usize;
            if cur[idx] && !self.hotkey_prev_down[idx] {
                captured_code = Some(code_name);
                break;
            }
        }
        self.hotkey_prev_down = cur;

        if let Some(code_name) = captured_code {
            let (ctrl, alt, shift, super_key) = live_windows_modifiers();
            self.hotkey_draft = HotkeyBinding {
                ctrl,
                alt,
                shift,
                super_key,
                key: code_name.to_string(),
            };
            self.hotkey_listening = false;
            self.sync_hotkeys_and_tray();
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

        if !self.window_visible.load(Ordering::Relaxed) {
            if self.pending_initial_hide {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                crate::hide_main_window_native();
                self.hidden_at = Some(Instant::now());
                self.pending_initial_hide = false;
                crate::trim_process_memory();
                return;
            }
            let externally_focused = self
                .hidden_at
                .map_or(true, |t| t.elapsed() >= Duration::from_millis(400))
                && ctx.input(|i| i.viewport().focused == Some(true));
            if externally_focused {
                self.window_visible.store(true, Ordering::Relaxed);
                self.hidden_at = None;
                self.refresh_live();
            } else {
                return;
            }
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
                let s = self.s();
                let _ = display::apply_captured_config(&rev.previous_config);
                self.refresh_live();
                self.show_toast(s.safety_reverted, true);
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
            let is_short = toast.text.chars().count() <= 60;
            let mut dismiss = false;
            egui::Area::new(egui::Id::new("toast_area"))
                .order(egui::Order::Foreground)
                .default_width(360.0)
                .constrain(true)
                .interactable(true)
                .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -20.0))
                .show(ctx, |ui| {
                    let resp = egui::Frame::new()
                        .fill(pal.bg_elevated)
                        .stroke(Stroke::new(1.0_f32, pal.hairline))
                        .corner_radius(CornerRadius::same(6))
                        .shadow(egui::epaint::Shadow {
                            offset: [0, 4],
                            blur: 14,
                            spread: 0,
                            color: Color32::from_black_alpha(90),
                        })
                        .inner_margin(Margin {
                            left: 16,
                            right: 16,
                            top: 10,
                            bottom: 10,
                        })
                        .show(ui, |ui| {
                            if is_short {
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&toast.text).color(pal.ink_primary).size(13.0),
                                        )
                                        .wrap_mode(egui::TextWrapMode::Extend),
                                    );
                                });
                            } else {
                                ui.set_width(340.0);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&toast.text).color(pal.ink_primary).size(13.0),
                                    )
                                    .wrap_mode(egui::TextWrapMode::Wrap),
                                );
                            }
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
                    if ui
                        .interact(r, ui.make_persistent_id("toast_dismiss"), Sense::click())
                        .clicked()
                    {
                        dismiss = true;
                    }
                });
            if dismiss {
                self.toast = None;
            }
        }
    }
}

impl DisplayDeckApp {
    fn render_custom_titlebar(&mut self, ctx: &egui::Context) {
        let pal = self.palette;
        let s = self.s();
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
                        RichText::new(format!("{active_count} {}", s.active_count_suffix))
                            .size(12.0)
                            .color(pal.ink_secondary),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if flush_win_btn(ui, &pal, icons::URI_CLOSE, icons::CLOSE_SVG, true, s.close) {
                            self.handle_close_action(ctx);
                        }

                        let (max_uri, max_bytes) = if is_maximized {
                            (icons::URI_RESTORE, icons::RESTORE_SVG)
                        } else {
                            (icons::URI_MAXIMIZE, icons::MAXIMIZE_SVG)
                        };
                        if flush_win_btn(ui, &pal, max_uri, max_bytes, false, s.maximize_restore) {
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                        }

                        if flush_win_btn(ui, &pal, icons::URI_MINIMIZE, icons::MINIMIZE_SVG, false, s.minimize) {
                            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                        }

                        ui.add_space(4.0);
                        let (sep_rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(sep_rect, CornerRadius::ZERO, pal.hairline);
                        ui.add_space(4.0);

                        if ghost_icon_btn(ui, &pal, icons::URI_SETTINGS, icons::SETTINGS_SVG, s.settings, s.settings_tooltip) {
                            self.show_settings_modal = true;
                        }

                        if ghost_icon_btn(
                            ui,
                            &pal,
                            icons::URI_MOON,
                            icons::MOON_SVG,
                            s.turn_off,
                            s.turn_off_tooltip,
                        ) {
                            display::turn_off_monitors();
                            self.show_toast(s.turning_off_monitors, false);
                        }

                        ui.add_space(6.0);
                        let save_clicked = ui
                            .scope(|ui| {
                                ui.spacing_mut().button_padding = Vec2::new(12.0, 5.0);
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add(
                                    egui::Button::image_and_text(
                                        icons::svg_icon(icons::URI_PLUS, icons::PLUS_SVG, 13.5, Some(Color32::WHITE)),
                                        RichText::new(s.save_profile_btn)
                                            .size(12.5)
                                            .color(Color32::WHITE)
                                            .strong(),
                                    )
                                    .fill(pal.accent)
                                    .stroke(Stroke::NONE)
                                    .min_size(Vec2::new(0.0, 28.0))
                                    .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            })
                            .inner;
                        if save_clicked {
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
        let s = self.s();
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
                    ui.label(RichText::new(s.live_section).size(12.0).color(pal.ink_secondary));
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
                            .on_hover_text(s.refresh_monitors_tooltip)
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
                    s.current_state,
                    &format!("{det_count} {}", s.detected_suffix),
                    live_selected,
                ) {
                    self.selection = ViewSelection::LiveState;
                    self.refresh_live();
                    self.load_working_from_selection();
                }

                ui.add_space(16.0);
                ui.label(RichText::new(s.profiles_section).size(12.0).color(pal.ink_secondary));
                ui.add_space(6.0);

                let profile_rows: Vec<(String, String, usize, usize, Option<HotkeyBinding>)> = {
                    let guard = self.shared_profiles.lock().unwrap();
                    guard
                        .iter()
                        .map(|p| {
                            (
                                p.id.clone(),
                                p.name.clone(),
                                p.active_monitor_count(),
                                p.total_monitor_count(),
                                p.hotkey.clone(),
                            )
                        })
                        .collect()
                };
                if profile_rows.is_empty() {
                    ui.label(
                        RichText::new(s.no_saved_profiles)
                            .size(12.5)
                            .color(pal.ink_muted),
                    );
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(s.save_current_layout)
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
                        for (pid, pname, active_cnt, total_cnt, photkey) in &profile_rows {
                            let is_sel = matches!(&self.selection, ViewSelection::Profile(sel_id) if sel_id == pid);
                            let sub = format!("{active_cnt}/{total_cnt}");
                            let hk_text = photkey.as_ref().map(|h| h.display_label());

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
                                                RichText::new(pname)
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
                                                if ui.button(s.apply_profile).clicked() {
                                                    action = Some(MenuAction::Apply(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                let hk_menu_label = match photkey {
                                                    Some(hk) => format!(
                                                        "{}: {} {}",
                                                        s.hotkey_prefix,
                                                        hk.display_label(),
                                                        s.edit_suffix
                                                    ),
                                                    None => s.assign_hotkey_ellipsis.to_string(),
                                                };
                                                if ui.button(hk_menu_label).clicked() {
                                                    action = Some(MenuAction::Hotkey(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                if photkey.is_some()
                                                    && ui.button(s.remove_hotkey).clicked()
                                                {
                                                    action = Some(MenuAction::ClearHotkey(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button(s.rename).clicked() {
                                                    action = Some(MenuAction::Rename(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button(s.update_with_current_layout).clicked() {
                                                    action = Some(MenuAction::UpdateLayout(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                if ui.button(s.duplicate_profile).clicked() {
                                                    action = Some(MenuAction::Duplicate(pid.clone()));
                                                    ui.close_menu();
                                                }
                                                ui.separator();
                                                if ui
                                                    .button(RichText::new(s.delete_profile).color(pal.danger))
                                                    .clicked()
                                                {
                                                    action = Some(MenuAction::Delete(pid.clone()));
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
                                                .on_hover_text(s.apply_profile)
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
                                ui.make_persistent_id(format!("row_{pid}")),
                                Sense::click(),
                            );
                            if row_resp.clicked() && !play_clicked && action.is_none() {
                                action = Some(MenuAction::Select(pid.clone()));
                            }
                            if play_clicked {
                                action = Some(MenuAction::Apply(pid.clone()));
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
                                let existing = profile_rows
                                    .iter()
                                    .find(|(pid, _, _, _, _)| pid == &id)
                                    .and_then(|(_, _, _, _, hk)| hk.clone());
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
        let s = self.s();
        egui::Frame::new()
            .fill(pal.bg_elevated)
            .stroke(Stroke::new(1.0_f32, pal.accent))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(s.new_profile_label).strong().color(pal.ink_primary));
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.new_profile_name)
                            .hint_text(s.new_profile_hint)
                            .desired_width(250.0),
                    );
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        let name = self.new_profile_name.clone();
                        self.create_profile_from_live(name);
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new(s.save).color(Color32::WHITE).strong())
                                .fill(pal.accent)
                                .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        let name = self.new_profile_name.clone();
                        self.create_profile_from_live(name);
                    }
                    if ui.button(s.cancel).clicked() {
                        self.creating_profile = false;
                    }
                });
            });
    }

    fn render_workspace(&mut self, ui: &mut egui::Ui, profile_id: Option<String>) {
        let pal = self.palette;
        let s = self.s();

        if let Some(ref id) = profile_id {
            let prof_name = {
                let guard = self.shared_profiles.lock().unwrap();
                guard.iter().find(|p| &p.id == id).map(|p| p.name.clone())
            };
            let Some(prof_name) = prof_name else {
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
                if self.rename_buffer.trim() != prof_name && ui.button(s.rename).clicked() {
                    let new_name = self.rename_buffer.clone();
                    self.rename_profile(id, &new_name);
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.scope(|ui| {
                        ui.spacing_mut().button_padding = Vec2::new(6.0, 5.0);
                        if ui
                            .add(
                                egui::Button::image(icons::svg_icon(
                                    icons::URI_TRASH,
                                    icons::TRASH_SVG,
                                    14.0,
                                    Some(pal.ink_secondary),
                                ))
                                .min_size(Vec2::new(28.0, 28.0))
                                .fill(pal.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, pal.hairline)),
                            )
                            .on_hover_text(s.delete_profile_tooltip)
                            .clicked()
                        {
                            self.delete_profile_by_id(id);
                        }
                    });

                    ui.add_space(6.0);
                    ui.scope(|ui| {
                        ui.spacing_mut().button_padding = Vec2::new(12.0, 5.0);
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if ui
                            .add(
                                egui::Button::image_and_text(
                                    icons::svg_icon(icons::URI_REFRESH, icons::REFRESH_SVG, 13.5, Some(pal.ink_primary)),
                                    RichText::new(s.capture_current).size(12.5),
                                )
                                .min_size(Vec2::new(0.0, 28.0))
                                .fill(pal.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, pal.hairline)),
                            )
                            .on_hover_text(s.capture_current_tooltip)
                            .clicked()
                        {
                            self.update_profile_layout_from_live(id);
                        }

                        ui.add_space(6.0);
                        if ui
                            .add(
                                egui::Button::image_and_text(
                                    icons::svg_icon(icons::URI_PLAY, icons::PLAY_SVG, 12.5, Some(Color32::WHITE)),
                                    RichText::new(s.apply).color(Color32::WHITE).strong().size(12.5),
                                )
                                .min_size(Vec2::new(0.0, 28.0))
                                .fill(pal.accent),
                            )
                            .clicked()
                        {
                            self.apply_profile_by_id(id);
                        }
                    });
                });
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.connected_displays)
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
                            ui.spacing_mut().button_padding = Vec2::new(10.0, 5.0);
                            ui.spacing_mut().item_spacing.x = 4.0;
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(s.solo_primary).size(12.0))
                                            .min_size(Vec2::new(0.0, 24.0))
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
                                        egui::Button::new(RichText::new(s.extend).size(12.0))
                                            .min_size(Vec2::new(0.0, 24.0))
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
                                        egui::Button::new(RichText::new(s.duplicate).size(12.0))
                                            .min_size(Vec2::new(0.0, 24.0))
                                            .fill(Color32::TRANSPARENT),
                                    )
                                    .clicked()
                                {
                                    match display::apply_clone_all() {
                                        Ok(()) => {
                                            self.refresh_live();
                                            self.show_toast(s.displays_duplicated, false);
                                        }
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }

                                if ui
                                    .add(
                                        egui::Button::new(RichText::new(s.identify).size(12.0))
                                            .min_size(Vec2::new(0.0, 24.0))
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
                    RichText::new(s.pending_layout_changes)
                        .size(12.5)
                        .color(pal.accent),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_CHECK, icons::CHECK_SVG, 13.5, Some(Color32::WHITE)),
                                RichText::new(s.apply_to_windows).color(Color32::WHITE).strong().size(12.5),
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
                                    RichText::new(s.save_into_profile).size(12.5),
                                )
                                .fill(pal.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, pal.hairline)),
                            )
                            .clicked()
                        {
                            self.save_working_edits_into_profile(pid);
                        }
                    }
                    if ui.button(s.discard).clicked() {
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
        self.render_audio_and_hotkey_cards(ui, profile_id.as_deref());
    }

    fn draw_hardware_stage(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette;
        let s = self.s();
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

        let selected_is_active = self
            .selected_monitor_idx
            .and_then(|i| self.working_monitors.get(i))
            .is_some_and(|m| m.active);
        let wide_layout = ui.available_width() >= 1100.0;
        let in_profile = matches!(self.selection, ViewSelection::Profile(_));
        let narrow_stacked_hotkey = in_profile && ui.available_width() < 540.0;
        let audio_row_reserve = 142.0 + if narrow_stacked_hotkey { 96.0 } else { 0.0 };
        let inspector_reserve = if selected_is_active {
            if wide_layout { 155.0 } else { 225.0 }
        } else {
            88.0
        };
        let reserved_below = inspector_reserve + audio_row_reserve;
        let stage_height = (ui.available_height() - reserved_below).max(145.0);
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
        let dock_width = if inactive_indices.is_empty() {
            0.0
        } else {
            (full_rect.width() * 0.18).clamp(154.0, 220.0)
        };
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
                s.disabled_section,
                FontId::proportional(11.5),
                pal.ink_secondary,
            );
        }

        if active_indices.is_empty() {
            painter.text(
                active_rect.center(),
                egui::Align2::CENTER_CENTER,
                s.no_active_displays,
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
            let scale = (avail_w / world_w).min(avail_h / world_h).min(0.34);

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
                        s.primary_badge,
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
                    format!("{:02} · {}", m.index, s.off_badge),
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
                    s.double_click_to_enable,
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
                    enable_monitor_without_collision(&mut self.working_monitors, idx);
                    self.selected_monitor_idx = Some(idx);
                    self.has_unsaved_edits = true;
                }
            }
        }
    }

    fn render_flat_inspector(&mut self, ui: &mut egui::Ui) {
        let pal = self.palette;
        let s = self.s();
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
                    RichText::new(format!("· {}", s.primary_badge))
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
                    (s.disable_display, icons::URI_MONITOR_OFF, icons::MONITOR_OFF_SVG)
                } else {
                    (s.enable_display, icons::URI_MONITOR, icons::MONITOR_SVG)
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
                    .on_disabled_hover_text(s.cannot_disable_only_display)
                    .clicked()
                {
                    if mon.active {
                        self.working_monitors[idx].active = false;
                        self.working_monitors[idx].is_primary = false;
                        display::normalize_monitor_positions(&mut self.working_monitors);
                    } else {
                        enable_monitor_without_collision(&mut self.working_monitors, idx);
                    }
                    self.has_unsaved_edits = true;
                }

                if mon.active && !mon.is_primary {
                    ui.add_space(6.0);
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(icons::URI_STAR, icons::STAR_SVG, 13.5, Some(pal.ink_secondary)),
                                RichText::new(s.make_primary).size(12.5).color(pal.ink_primary),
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
                RichText::new(s.disabled_display_hint)
                    .size(12.5)
                    .color(pal.ink_secondary),
            );
            return;
        }

        ui.add_space(10.0);

        if ui.available_width() >= 1100.0 {
            ui.columns(4, |cols| {
                self.render_inspector_tile(&mut cols[0], 0, idx, &mon, &modes);
                self.render_inspector_tile(&mut cols[1], 1, idx, &mon, &modes);
                self.render_inspector_tile(&mut cols[2], 2, idx, &mon, &modes);
                self.render_inspector_tile(&mut cols[3], 3, idx, &mon, &modes);
            });
        } else {
            ui.columns(2, |cols| {
                self.render_inspector_tile(&mut cols[0], 0, idx, &mon, &modes);
                self.render_inspector_tile(&mut cols[1], 1, idx, &mon, &modes);
            });
            ui.add_space(8.0);
            ui.columns(2, |cols| {
                self.render_inspector_tile(&mut cols[0], 2, idx, &mon, &modes);
                self.render_inspector_tile(&mut cols[1], 3, idx, &mon, &modes);
            });
        }
    }

    fn render_audio_and_hotkey_cards(&mut self, ui: &mut egui::Ui, profile_id: Option<&str>) {
        ui.add_space(10.0);
        let total_w = ui.available_width();

        if let Some(id) = profile_id {
            if total_w >= 540.0 {
                let hotkey_w = if total_w >= 760.0 { 240.0_f32 } else { 200.0_f32 };
                let gap = 10.0_f32;
                let audio_w = 460.0_f32.min(total_w - gap - hotkey_w);
                let row_w = audio_w + gap + hotkey_w;
                let left_pad = ((total_w - row_w) * 0.5).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(left_pad);
                    let mut audio_h = 0.0_f32;
                    ui.allocate_ui_with_layout(
                        Vec2::new(audio_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            audio_h = self.render_audio_card(ui, Some(id));
                        },
                    );
                    ui.add_space(gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(hotkey_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.render_hotkey_card(ui, id, Some(audio_h));
                        },
                    );
                });
            } else {
                let card_w = total_w.min(520.0);
                let left_pad = ((total_w - card_w) * 0.5).max(0.0);
                ui.horizontal_top(|ui| {
                    ui.add_space(left_pad);
                    ui.allocate_ui_with_layout(
                        Vec2::new(card_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            let _ = self.render_audio_card(ui, Some(id));
                            ui.add_space(8.0);
                            self.render_hotkey_card(ui, id, None);
                        },
                    );
                });
            }
        } else {
            let audio_w = total_w.min(480.0_f32);
            let left_pad = ((total_w - audio_w) * 0.5).max(0.0);
            ui.horizontal_top(|ui| {
                ui.add_space(left_pad);
                ui.allocate_ui_with_layout(
                    Vec2::new(audio_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        let _ = self.render_audio_card(ui, None);
                    },
                );
            });
        }
    }

    fn render_audio_card(&mut self, ui: &mut egui::Ui, profile_id: Option<&str>) -> f32 {
        let pal = self.palette;
        let s = self.s();

        let (
            mut comm_enabled,
            prof_audio_id,
            prof_audio_name,
            prof_comm_id,
            prof_comm_name,
        ) = if let Some(id) = profile_id {
            let guard = self.shared_profiles.lock().unwrap();
            let Some(p) = guard.iter().find(|p| p.id == id) else {
                return 0.0;
            };
            (
                p.audio_comm_device_id.is_some(),
                p.audio_device_id.clone(),
                p.audio_device_name.clone(),
                p.audio_comm_device_id.clone(),
                p.audio_comm_device_name.clone(),
            )
        } else {
            (self.live_comm_audio_enabled, None, None, None, None)
        };

        let mut help_button_rect: Option<Rect> = None;
        let mut help_clicked = false;
        let prev_comm_enabled = comm_enabled;

        let frame_resp = egui::Frame::new()
            .fill(pal.bg_chrome)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(s.audio_label).size(11.5).color(pal.ink_secondary));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let help_btn = egui::Button::new(
                            RichText::new("?")
                                .size(11.0)
                                .strong()
                                .color(if self.show_audio_comm_help {
                                    pal.accent
                                } else {
                                    pal.ink_secondary
                                }),
                        )
                        .fill(pal.bg_elevated)
                        .stroke(Stroke::new(
                            1.0_f32,
                            if self.show_audio_comm_help {
                                pal.accent
                            } else {
                                pal.hairline
                            },
                        ))
                        .corner_radius(CornerRadius::same(10))
                        .min_size(Vec2::new(20.0, 20.0));
                        let help_resp = ui.add(help_btn).on_hover_text(s.audio_comm_help);
                        help_button_rect = Some(help_resp.rect);
                        if help_resp.clicked() {
                            help_clicked = true;
                        }

                        ui.add_space(6.0);
                        ui.checkbox(
                            &mut comm_enabled,
                            RichText::new(s.audio_comm_toggle)
                                .size(11.5)
                                .color(pal.ink_secondary),
                        );
                    });
                });

                if comm_enabled != prev_comm_enabled {
                    if let Some(id) = profile_id {
                        let default_comm = self
                            .audio_devices_cache
                            .iter()
                            .find(|d| d.is_default_communications)
                            .or_else(|| {
                                prof_audio_id
                                    .as_deref()
                                    .and_then(|aid| self.audio_devices_cache.iter().find(|d| d.id == aid))
                            })
                            .or_else(|| self.audio_devices_cache.first())
                            .cloned();
                        let mut saved = None;
                        {
                            let mut guard = self.shared_profiles.lock().unwrap();
                            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                                if comm_enabled {
                                    if let Some(dev) = default_comm {
                                        p.audio_comm_device_id = Some(dev.id);
                                        p.audio_comm_device_name = Some(dev.name);
                                    }
                                } else {
                                    p.audio_comm_device_id = None;
                                    p.audio_comm_device_name = None;
                                }
                                saved = Some(p.clone());
                            }
                        }
                        if let Some(p) = saved {
                            if let Err(e) = profile::save_profile(&p) {
                                self.show_toast(e, true);
                            } else {
                                self.show_toast(s.audio_updated, false);
                            }
                        }
                    } else {
                        self.live_comm_audio_enabled = comm_enabled;
                    }
                }

                ui.add_space(6.0);

                if let Some(id) = profile_id {
                    let audio_label = prof_audio_name.as_deref().unwrap_or(s.audio_no_change);
                    let mut new_audio: Option<Option<(String, String)>> = None;
                    egui::ComboBox::from_id_salt(format!("audio_combo_{id}"))
                        .selected_text(audio_label)
                        .width(ui.available_width())
                        .truncate()
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(prof_audio_id.is_none(), s.audio_no_change)
                                .clicked()
                            {
                                new_audio = Some(None);
                            }
                            for dev in &self.audio_devices_cache {
                                let sel = prof_audio_id.as_deref() == Some(dev.id.as_str());
                                if ui.selectable_label(sel, &dev.name).clicked() {
                                    new_audio = Some(Some((dev.id.clone(), dev.name.clone())));
                                }
                            }
                        });
                    if let Some(choice) = new_audio {
                        self.update_profile_audio_choice(id, false, choice);
                    }

                    ui.add_space(6.0);
                    ui.add_enabled_ui(comm_enabled, |ui| {
                        ui.label(
                            RichText::new(s.audio_comm_label)
                                .size(11.5)
                                .color(pal.ink_secondary),
                        );
                        ui.add_space(3.0);
                        let comm_label = if comm_enabled {
                            prof_comm_name.as_deref().unwrap_or(s.audio_no_change)
                        } else {
                            prof_audio_name.as_deref().unwrap_or(s.audio_no_change)
                        };
                        let mut new_comm: Option<Option<(String, String)>> = None;
                        egui::ComboBox::from_id_salt(format!("audio_comm_combo_{id}"))
                            .selected_text(comm_label)
                            .width(ui.available_width())
                            .truncate()
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(prof_comm_id.is_none(), s.audio_no_change)
                                    .clicked()
                                {
                                    new_comm = Some(None);
                                }
                                for dev in &self.audio_devices_cache {
                                    let sel = prof_comm_id.as_deref() == Some(dev.id.as_str());
                                    if ui.selectable_label(sel, &dev.name).clicked() {
                                        new_comm = Some(Some((dev.id.clone(), dev.name.clone())));
                                    }
                                }
                            });
                        if let Some(choice) = new_comm {
                            self.update_profile_audio_choice(id, true, choice);
                        }
                    });
                } else {
                    let current_audio = self
                        .audio_devices_cache
                        .iter()
                        .find(|d| d.is_default)
                        .map(|d| d.name.as_str())
                        .unwrap_or(s.audio_no_change);
                    let mut selected_dev_id: Option<String> = None;
                    egui::ComboBox::from_id_salt("live_audio_combo")
                        .selected_text(current_audio)
                        .width(ui.available_width())
                        .truncate()
                        .show_ui(ui, |ui| {
                            for dev in &self.audio_devices_cache {
                                if ui.selectable_label(dev.is_default, &dev.name).clicked()
                                    && !dev.is_default
                                {
                                    selected_dev_id = Some(dev.id.clone());
                                }
                            }
                        });
                    if let Some(dev_id) = selected_dev_id {
                        let res = if comm_enabled {
                            audio::set_default_playback_device(&dev_id)
                        } else {
                            audio::set_all_playback_roles(&dev_id)
                        };
                        match res {
                            Ok(()) => {
                                self.audio_devices_cache = audio::list_playback_devices();
                                self.show_toast(s.audio_updated, false);
                            }
                            Err(e) => self.show_toast(e, true),
                        }
                    }

                    ui.add_space(6.0);
                    ui.add_enabled_ui(comm_enabled, |ui| {
                        ui.label(
                            RichText::new(s.audio_comm_label)
                                .size(11.5)
                                .color(pal.ink_secondary),
                        );
                        ui.add_space(3.0);
                        let current_comm_audio = self
                            .audio_devices_cache
                            .iter()
                            .find(|d| d.is_default_communications)
                            .map(|d| d.name.as_str())
                            .unwrap_or(s.audio_no_change);
                        let mut selected_comm_id: Option<String> = None;
                        egui::ComboBox::from_id_salt("live_audio_comm_combo")
                            .selected_text(current_comm_audio)
                            .width(ui.available_width())
                            .truncate()
                            .show_ui(ui, |ui| {
                                for dev in &self.audio_devices_cache {
                                    if ui
                                        .selectable_label(dev.is_default_communications, &dev.name)
                                        .clicked()
                                        && !dev.is_default_communications
                                    {
                                        selected_comm_id = Some(dev.id.clone());
                                    }
                                }
                            });
                        if let Some(dev_id) = selected_comm_id {
                            match audio::set_default_communications_device(&dev_id) {
                                Ok(()) => {
                                    self.audio_devices_cache = audio::list_playback_devices();
                                    self.show_toast(s.audio_updated, false);
                                }
                                Err(e) => self.show_toast(e, true),
                            }
                        }
                    });
                }
            });

        if help_clicked {
            self.show_audio_comm_help = !self.show_audio_comm_help;
        }
        if self.show_audio_comm_help {
            if let Some(anchor) = help_button_rect {
                let pop_w = 290.0_f32;
                let pop_pos = Pos2::new((anchor.right() - pop_w).max(12.0), (anchor.top() - 96.0).max(12.0));
                let area_resp = egui::Area::new(egui::Id::new("audio_comm_help_popover"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(pop_pos)
                    .show(ui.ctx(), |ui| {
                        egui::Frame::new()
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_max_width(pop_w);
                                ui.label(
                                    RichText::new(s.audio_comm_help)
                                        .size(12.0)
                                        .color(pal.ink_primary),
                                );
                            });
                    });
                let clicked_outside = !help_clicked
                    && ui.ctx().input(|i| i.pointer.any_pressed())
                    && ui.ctx().input(|i| {
                        i.pointer.interact_pos().is_some_and(|pos| {
                            !area_resp.response.rect.contains(pos) && !anchor.contains(pos)
                        })
                    });
                if clicked_outside {
                    self.show_audio_comm_help = false;
                }
            }
        }
        frame_resp.response.rect.height()
    }

    fn update_profile_audio_choice(
        &mut self,
        id: &str,
        is_comm: bool,
        choice: Option<(String, String)>,
    ) {
        let s = self.s();
        let mut saved = None;
        {
            let mut guard = self.shared_profiles.lock().unwrap();
            if let Some(p) = guard.iter_mut().find(|p| p.id == id) {
                match (is_comm, choice) {
                    (false, Some((dev_id, dev_name))) => {
                        p.audio_device_id = Some(dev_id);
                        p.audio_device_name = Some(dev_name);
                    }
                    (false, None) => {
                        p.audio_device_id = None;
                        p.audio_device_name = None;
                    }
                    (true, Some((dev_id, dev_name))) => {
                        p.audio_comm_device_id = Some(dev_id);
                        p.audio_comm_device_name = Some(dev_name);
                    }
                    (true, None) => {
                        p.audio_comm_device_id = None;
                        p.audio_comm_device_name = None;
                    }
                }
                saved = Some(p.clone());
            }
        }
        if let Some(p) = saved {
            if let Err(e) = profile::save_profile(&p) {
                self.show_toast(e, true);
            } else {
                self.show_toast(s.audio_updated, false);
            }
        }
    }

    fn render_hotkey_card(&mut self, ui: &mut egui::Ui, id: &str, match_height: Option<f32>) {
        let pal = self.palette;
        let s = self.s();
        let prof_hotkey = {
            let guard = self.shared_profiles.lock().unwrap();
            guard
                .iter()
                .find(|p| p.id == id)
                .and_then(|p| p.hotkey.clone())
        };

        egui::Frame::new()
            .fill(pal.bg_chrome)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(h) = match_height {
                    ui.set_min_height((h - 20.0).max(0.0));
                }
                ui.label(
                    RichText::new(s.hotkey_card_label)
                        .size(11.5)
                        .color(pal.ink_secondary),
                );
                let btn_h = 38.0_f32;
                let rem = ui.available_height();
                if rem > btn_h {
                    ui.add_space((rem - btn_h) * 0.5);
                } else {
                    ui.add_space(6.0);
                }
                let hk_label = prof_hotkey
                    .as_ref()
                    .map(|h| h.display_label())
                    .unwrap_or_else(|| s.assign_hotkey.to_string());
                let hk_color = if prof_hotkey.is_some() {
                    pal.accent
                } else {
                    pal.ink_secondary
                };
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.spacing_mut().button_padding = Vec2::new(14.0, 8.0);
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ui
                        .add(
                            egui::Button::image_and_text(
                                icons::svg_icon(
                                    icons::URI_KEYBOARD,
                                    icons::KEYBOARD_SVG,
                                    14.0,
                                    Some(hk_color),
                                ),
                                RichText::new(hk_label).size(12.5).color(hk_color),
                            )
                            .min_size(Vec2::new(ui.available_width(), btn_h))
                            .fill(pal.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, pal.hairline)),
                        )
                        .clicked()
                    {
                        self.open_hotkey_modal(
                            ui.ctx(),
                            HotkeyTarget::Profile(id.to_string()),
                            prof_hotkey.as_ref(),
                        );
                    }
                });
            });
    }

    fn render_inspector_tile(
        &mut self,
        col: &mut egui::Ui,
        tile_kind: usize,
        idx: usize,
        mon: &MonitorSummary,
        modes: &[ResolutionModes],
    ) {
        let pal = self.palette;
        let s = self.s();
        egui::Frame::new()
            .fill(pal.bg_chrome)
            .stroke(Stroke::new(1.0_f32, pal.hairline))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 10))
            .show(col, |ui| {
                ui.set_width(ui.available_width());
                match tile_kind {
                    0 => {
                        ui.label(RichText::new(s.resolution).size(11.5).color(pal.ink_secondary));
                        ui.add_space(4.0);
                        let combo_w = ui.available_width();
                        egui::ComboBox::from_id_salt(format!("res_combo_{idx}"))
                            .selected_text(format!("{} × {}", mon.width, mon.height))
                            .width(combo_w)
                            .show_ui(ui, |ui| {
                                if modes.is_empty() {
                                    for (w, h) in [
                                        (3840, 2160),
                                        (2560, 1440),
                                        (1920, 1080),
                                        (1600, 900),
                                        (1280, 720),
                                    ] {
                                        if ui
                                            .selectable_label(
                                                mon.width == w && mon.height == h,
                                                format!("{w} × {h}"),
                                            )
                                            .clicked()
                                        {
                                            self.working_monitors[idx].width = w;
                                            self.working_monitors[idx].height = h;
                                            self.has_unsaved_edits = true;
                                        }
                                    }
                                } else {
                                    for opt in modes {
                                        let selected =
                                            mon.width == opt.width && mon.height == opt.height;
                                        if ui
                                            .selectable_label(
                                                selected,
                                                format!("{} × {}", opt.width, opt.height),
                                            )
                                            .clicked()
                                        {
                                            self.working_monitors[idx].width = opt.width;
                                            self.working_monitors[idx].height = opt.height;
                                            if let Some(&top_hz) = opt.refresh_rates.first() {
                                                self.working_monitors[idx].refresh_hz =
                                                    top_hz as f64;
                                            }
                                            self.has_unsaved_edits = true;
                                        }
                                    }
                                }
                            });
                    }
                    1 => {
                        ui.label(RichText::new(s.refresh_rate).size(11.5).color(pal.ink_secondary));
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
                    }
                    2 => {
                        ui.label(RichText::new(s.orientation).size(11.5).color(pal.ink_secondary));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            for deg in [0u32, 90, 180, 270] {
                                let sel = mon.rotation_deg == deg;
                                if ui.selectable_label(sel, format!("{deg}°")).clicked() && !sel {
                                    let was_portrait =
                                        mon.rotation_deg == 90 || mon.rotation_deg == 270;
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
                    }
                    _ => {
                        ui.label(RichText::new(s.dpi_scale).size(11.5).color(pal.ink_secondary));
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
                    }
                }
            });
    }

    fn render_settings_modal(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.show_settings_modal = false;
            return;
        }

        let pal = self.palette;
        let s = self.s();
        if dim_backdrop(ctx, "settings_backdrop") {
            self.show_settings_modal = false;
            return;
        }

        let mut language_changed = false;
        let mut auto_check_updates_tab = false;

        if let Some(win_resp) = egui::Window::new("settings_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(560.0, 450.0))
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
                        RichText::new(s.settings_tooltip)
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

                // Tabs: General | Language | Hotkeys | Appearance | Updates
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::General, s.tab_general)
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::General;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Language, s.tab_language)
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Language;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Hotkeys, s.tab_hotkeys)
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Hotkeys;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Appearance, s.tab_appearance)
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Appearance;
                    }
                    if ui
                        .selectable_label(self.settings_tab == SettingsTab::Updates, s.tab_updates)
                        .clicked()
                    {
                        self.settings_tab = SettingsTab::Updates;
                        if matches!(self.update_state, UpdateUiState::Idle) {
                            auto_check_updates_tab = true;
                        }
                    }
                });
                ui.separator();
                ui.add_space(10.0);

                let mut settings_changed = false;

                match self.settings_tab {
                    SettingsTab::General => {
                        let mut start_win = self.settings.start_with_windows;
                        if ui
                            .checkbox(&mut start_win, s.start_with_windows)
                            .changed()
                        {
                            match autostart::set_enabled(start_win) {
                                Ok(()) => {
                                    self.settings.start_with_windows = start_win;
                                    settings_changed = true;
                                    self.show_toast(
                                        if start_win {
                                            s.autostart_enabled
                                        } else {
                                            s.autostart_disabled
                                        },
                                        false,
                                    );
                                }
                                Err(e) => self.show_toast(e, true),
                            }
                        }

                        ui.add_space(6.0);
                        if ui
                            .checkbox(&mut self.settings.start_minimized, s.start_minimized_label)
                            .changed()
                        {
                            settings_changed = true;
                        }

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(s.on_close_label).size(12.5).color(pal.ink_secondary));
                            let cur_label = match self.settings.close_behavior {
                                CloseBehavior::Ask => s.close_ask,
                                CloseBehavior::MinimizeToTray => s.close_minimize,
                                CloseBehavior::Exit => s.close_exit,
                            };
                            egui::ComboBox::from_id_salt("close_behavior_combo")
                                .selected_text(cur_label)
                                .width(195.0)
                                .show_ui(ui, |ui| {
                                    for (val, text) in [
                                        (CloseBehavior::Ask, s.close_ask),
                                        (CloseBehavior::MinimizeToTray, s.close_minimize),
                                        (CloseBehavior::Exit, s.close_exit),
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
                        ui.label(RichText::new(s.backup_and_profiles).size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::image_and_text(
                                        icons::svg_icon(icons::URI_FOLDER, icons::FOLDER_SVG, 14.0, Some(pal.ink_primary)),
                                        RichText::new(s.open_folder).size(12.5),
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
                                    egui::Button::new(RichText::new(s.open_log).size(12.5))
                                        .fill(pal.bg_elevated)
                                        .stroke(Stroke::new(1.0_f32, pal.hairline)),
                                )
                                .clicked()
                            {
                                let log_file = crate::logger::log_path();
                                if !log_file.exists() {
                                    crate::logger::init();
                                }
                                let _ = std::process::Command::new("explorer.exe")
                                    .arg(format!("/select,{}", log_file.display()))
                                    .spawn();
                            }

                            if ui
                                .add(
                                    egui::Button::new(RichText::new(s.export_json).size(12.5))
                                        .fill(pal.bg_elevated)
                                        .stroke(Stroke::new(1.0_f32, pal.hairline)),
                                )
                                .clicked()
                            {
                                if let Some(path) = pick_json_file(true) {
                                    let profiles = self.shared_profiles.lock().unwrap().clone();
                                    match profile::export_profiles_to_file(&profiles, &path) {
                                        Ok(()) => self.show_toast(s.profiles_exported, false),
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }
                            }

                            if ui
                                .add(
                                    egui::Button::new(RichText::new(s.import_json).size(12.5))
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
                                            self.show_toast(
                                                format!("{count} {}", s.profiles_imported_suffix),
                                                false,
                                            );
                                        }
                                        Err(e) => self.show_toast(e, true),
                                    }
                                }
                            }
                        });

                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("CLI: display-deck.exe --apply \"Name\" | --save \"Name\" | --off | --minimized")
                                .monospace()
                                .size(11.0)
                                .color(pal.ink_secondary),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "DisplayDeck v{} · GPL-3.0-or-later",
                                updater::CURRENT_VERSION
                            ))
                            .size(11.0)
                            .color(pal.ink_muted),
                        );
                    }
                    SettingsTab::Language => {
                        ui.label(
                            RichText::new(s.language_label)
                                .size(13.0)
                                .strong()
                                .color(pal.ink_primary),
                        );
                        ui.add_space(8.0);

                        let is_auto = self.settings.language == "auto";
                        if ui
                            .add_sized(
                                [ui.available_width(), 34.0],
                                egui::Button::new(
                                    RichText::new(s.language_auto)
                                        .size(13.0)
                                        .color(if is_auto { Color32::WHITE } else { pal.ink_primary })
                                        .strong(),
                                )
                                .fill(if is_auto { pal.accent } else { pal.bg_elevated })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_auto { pal.accent } else { pal.hairline },
                                )),
                            )
                            .clicked()
                            && !is_auto
                        {
                            self.settings.language = "auto".to_string();
                            settings_changed = true;
                            language_changed = true;
                        }

                        ui.add_space(10.0);
                        let langs: Vec<(&str, &str)> = LANGUAGE_CHOICES
                            .iter()
                            .copied()
                            .filter(|(c, _)| *c != "auto")
                            .collect();

                        egui::ScrollArea::vertical().max_height(265.0).show(ui, |ui| {
                            for pair in langs.chunks(2) {
                                ui.columns(2, |cols| {
                                    for (col_idx, &(code, label)) in pair.iter().enumerate() {
                                        let selected = self.settings.language == code;
                                        if cols[col_idx]
                                            .add_sized(
                                                [cols[col_idx].available_width(), 32.0],
                                                egui::Button::new(
                                                    RichText::new(label).size(12.5).color(
                                                        if selected {
                                                            Color32::WHITE
                                                        } else {
                                                            pal.ink_primary
                                                        },
                                                    ),
                                                )
                                                .fill(if selected {
                                                    pal.accent
                                                } else {
                                                    pal.bg_elevated
                                                })
                                                .stroke(Stroke::new(
                                                    1.0_f32,
                                                    if selected { pal.accent } else { pal.hairline },
                                                )),
                                            )
                                            .clicked()
                                            && !selected
                                        {
                                            self.settings.language = code.to_string();
                                            settings_changed = true;
                                            language_changed = true;
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                            }
                        });
                    }
                    SettingsTab::Hotkeys => {
                        ui.label(RichText::new(s.global_actions).size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(6.0);

                        let next_hk = self.settings.next_profile_hotkey.clone();
                        let off_hk = self.settings.turn_off_hotkey.clone();
                        let mut edit_req: Option<(HotkeyTarget, Option<HotkeyBinding>)> = None;
                        let mut clear_req: Option<HotkeyTarget> = None;

                        egui::Grid::new("global_hk_grid")
                            .num_columns(3)
                            .spacing([12.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(RichText::new(s.next_profile).size(13.0).color(pal.ink_primary));
                                ui.label(
                                    RichText::new(
                                        next_hk
                                            .as_ref()
                                            .map(|h| h.display_label())
                                            .unwrap_or_else(|| s.unassigned.to_string()),
                                    )
                                    .monospace()
                                    .size(12.0)
                                    .color(if next_hk.is_some() { pal.accent } else { pal.ink_muted }),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button(s.edit).clicked() {
                                        edit_req = Some((HotkeyTarget::NextProfile, next_hk.clone()));
                                    }
                                    if next_hk.is_some() && ui.small_button("×").clicked() {
                                        clear_req = Some(HotkeyTarget::NextProfile);
                                    }
                                });
                                ui.end_row();

                                ui.label(RichText::new(s.turn_off_monitors).size(13.0).color(pal.ink_primary));
                                ui.label(
                                    RichText::new(
                                        off_hk
                                            .as_ref()
                                            .map(|h| h.display_label())
                                            .unwrap_or_else(|| s.unassigned.to_string()),
                                    )
                                    .monospace()
                                    .size(12.0)
                                    .color(if off_hk.is_some() { pal.accent } else { pal.ink_muted }),
                                );
                                ui.horizontal(|ui| {
                                    if ui.button(s.edit).clicked() {
                                        edit_req = Some((HotkeyTarget::TurnOffMonitors, off_hk.clone()));
                                    }
                                    if off_hk.is_some() && ui.small_button("×").clicked() {
                                        clear_req = Some(HotkeyTarget::TurnOffMonitors);
                                    }
                                });
                                ui.end_row();
                            });

                        ui.add_space(14.0);
                        ui.label(RichText::new(s.saved_profiles_label).size(13.0).strong().color(pal.ink_primary));
                        ui.add_space(6.0);

                        let profile_hks: Vec<(String, String, Option<HotkeyBinding>)> = {
                            let guard = self.shared_profiles.lock().unwrap();
                            guard
                                .iter()
                                .map(|p| (p.id.clone(), p.name.clone(), p.hotkey.clone()))
                                .collect()
                        };
                        if profile_hks.is_empty() {
                            ui.label(RichText::new(s.no_saved_profiles).size(12.0).color(pal.ink_muted));
                        } else {
                            egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                                egui::Grid::new("profile_hk_grid")
                                    .num_columns(3)
                                    .spacing([12.0, 6.0])
                                    .show(ui, |ui| {
                                        for (pid, pname, photkey) in &profile_hks {
                                            ui.label(RichText::new(pname).size(12.5).color(pal.ink_primary));
                                            ui.label(
                                                RichText::new(
                                                    photkey
                                                        .as_ref()
                                                        .map(|h| h.display_label())
                                                        .unwrap_or_else(|| s.unassigned.to_string()),
                                                )
                                                .monospace()
                                                .size(12.0)
                                                .color(if photkey.is_some() { pal.accent } else { pal.ink_muted }),
                                            );
                                            ui.horizontal(|ui| {
                                                if ui.button(s.edit).clicked() {
                                                    edit_req = Some((
                                                        HotkeyTarget::Profile(pid.clone()),
                                                        photkey.clone(),
                                                    ));
                                                }
                                                if photkey.is_some() && ui.small_button("×").clicked() {
                                                    clear_req = Some(HotkeyTarget::Profile(pid.clone()));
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
                            ui.label(RichText::new(s.theme_label).size(12.5).color(pal.ink_secondary));
                            if ui.selectable_label(!self.settings.light_mode, s.theme_dark).clicked()
                                && self.settings.light_mode
                            {
                                self.settings.light_mode = false;
                                settings_changed = true;
                            }
                            if ui.selectable_label(self.settings.light_mode, s.theme_light).clicked()
                                && !self.settings.light_mode
                            {
                                self.settings.light_mode = true;
                                settings_changed = true;
                            }
                        });

                        ui.add_space(12.0);
                        ui.label(RichText::new(s.accent_color_label).size(12.5).color(pal.ink_secondary));
                        ui.add_space(6.0);
                        for (chunk_idx, row) in ACCENT_PRESETS.chunks(6).enumerate() {
                            ui.horizontal(|ui| {
                                for (item_idx, &(key, _fallback_label, dark_col, light_col)) in row.iter().enumerate() {
                                    let label = s.accent_names[chunk_idx * 6 + item_idx];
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
                            ui.label(RichText::new(s.custom_color_label).size(12.0).color(pal.ink_secondary));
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
                    SettingsTab::Updates => {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(s.current_version_label)
                                    .size(12.5)
                                    .color(pal.ink_secondary),
                            );
                            ui.label(
                                RichText::new(format!("v{}", updater::CURRENT_VERSION))
                                    .monospace()
                                    .strong()
                                    .size(13.0)
                                    .color(pal.accent),
                            );
                        });

                        ui.add_space(10.0);
                        if ui
                            .checkbox(&mut self.settings.auto_check_updates, s.auto_check_updates)
                            .changed()
                        {
                            settings_changed = true;
                        }

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(s.check_frequency_label)
                                    .size(12.5)
                                    .color(pal.ink_secondary),
                            );
                            let freq_label = match self.settings.update_check_frequency {
                                UpdateCheckFrequency::Never => s.freq_never,
                                UpdateCheckFrequency::OnStartup => s.freq_on_startup,
                                UpdateCheckFrequency::Daily => s.freq_daily,
                                UpdateCheckFrequency::Weekly => s.freq_weekly,
                            };
                            ui.add_enabled_ui(self.settings.auto_check_updates, |ui| {
                                egui::ComboBox::from_id_salt("update_freq_combo")
                                    .selected_text(freq_label)
                                    .width(175.0)
                                    .show_ui(ui, |ui| {
                                        for (val, text) in [
                                            (UpdateCheckFrequency::OnStartup, s.freq_on_startup),
                                            (UpdateCheckFrequency::Daily, s.freq_daily),
                                            (UpdateCheckFrequency::Weekly, s.freq_weekly),
                                            (UpdateCheckFrequency::Never, s.freq_never),
                                        ] {
                                            if ui
                                                .selectable_label(
                                                    self.settings.update_check_frequency == val,
                                                    text,
                                                )
                                                .clicked()
                                            {
                                                self.settings.update_check_frequency = val;
                                                settings_changed = true;
                                            }
                                        }
                                    });
                            });
                        });

                        ui.add_space(6.0);
                        ui.add_enabled_ui(self.settings.auto_check_updates, |ui| {
                            if ui
                                .checkbox(
                                    &mut self.settings.auto_install_updates,
                                    s.auto_install_updates,
                                )
                                .changed()
                            {
                                settings_changed = true;
                            }
                        });

                        ui.add_space(14.0);
                        let busy = matches!(
                            self.update_state,
                            UpdateUiState::Checking | UpdateUiState::Downloading
                        );
                        if ui
                            .add_enabled(
                                !busy,
                                egui::Button::new(
                                    RichText::new(s.check_now_btn)
                                        .color(Color32::WHITE)
                                        .strong()
                                        .size(12.5),
                                )
                                .fill(pal.accent),
                            )
                            .clicked()
                        {
                            self.start_update_check(ctx, false);
                        }

                        ui.add_space(12.0);
                        let mut install_url: Option<String> = None;
                        let mut open_url: Option<String> = None;

                        egui::Frame::new()
                            .fill(pal.bg_desk)
                            .stroke(Stroke::new(1.0_f32, pal.hairline))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(12.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                match &self.update_state {
                                    UpdateUiState::Idle => {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} v{}",
                                                s.current_version_label,
                                                updater::CURRENT_VERSION
                                            ))
                                            .size(12.0)
                                            .color(pal.ink_secondary),
                                        );
                                    }
                                    UpdateUiState::Checking => {
                                        ui.label(
                                            RichText::new(s.checking_updates)
                                                .size(12.5)
                                                .color(pal.ink_primary),
                                        );
                                    }
                                    UpdateUiState::UpToDate(latest_opt) => {
                                        ui.label(
                                            RichText::new(s.up_to_date)
                                                .strong()
                                                .size(12.5)
                                                .color(pal.accent),
                                        );
                                        if let Some(info) = latest_opt {
                                            ui.add_space(4.0);
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} {}",
                                                        s.latest_github_version_label, info.tag_name
                                                    ))
                                                    .size(12.0)
                                                    .color(pal.ink_secondary),
                                                );
                                                if !info.html_url.is_empty()
                                                    && ui.small_button(s.view_release_notes).clicked()
                                                {
                                                    open_url = Some(info.html_url.clone());
                                                }
                                            });
                                        }
                                    }
                                    UpdateUiState::Available(info) => {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {}",
                                                s.update_available_prefix, info.tag_name
                                            ))
                                            .strong()
                                            .size(13.0)
                                            .color(pal.accent),
                                        );
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            if let Some(ref dl_url) = info.download_url {
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(s.download_and_install)
                                                                .color(Color32::WHITE)
                                                                .strong(),
                                                        )
                                                        .fill(pal.accent),
                                                    )
                                                    .clicked()
                                                {
                                                    install_url = Some(dl_url.clone());
                                                }
                                            }
                                            if !info.html_url.is_empty()
                                                && ui.button(s.view_release_notes).clicked()
                                            {
                                                open_url = Some(info.html_url.clone());
                                            }
                                        });
                                    }
                                    UpdateUiState::Downloading => {
                                        ui.label(
                                            RichText::new(s.downloading_update)
                                                .size(12.5)
                                                .color(pal.accent),
                                        );
                                    }
                                    UpdateUiState::Error(err) => {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} {err}",
                                                s.update_error_prefix
                                            ))
                                            .size(12.0)
                                            .color(pal.danger),
                                        );
                                    }
                                }
                            });

                        if let Some(url) = install_url {
                            self.start_update_install(ctx, &url);
                        }
                        if let Some(url) = open_url {
                            let _ = std::process::Command::new("cmd")
                                .args(["/C", "start", "", &url])
                                .spawn();
                        }
                    }
                }

                if settings_changed {
                    self.palette = Palette::from_settings(&self.settings);
                    apply_palette_theme(ctx, &self.palette);
                    *self.shared_settings.lock().unwrap() = self.settings.clone();
                    if let Err(e) = profile::save_settings(&self.settings) {
                        self.show_toast(e, true);
                    }
                    if language_changed {
                        setup_fonts(ctx, self.lang());
                        self.sync_hotkeys_and_tray();
                    }
                }
            })
        {
            ctx.move_to_top(win_resp.response.layer_id);
        }
        if auto_check_updates_tab {
            self.start_update_check(ctx, false);
        }
    }

    fn render_hotkey_modal(&mut self, ctx: &egui::Context) {
        let Some(target) = self.hotkey_modal_target.clone() else {
            return;
        };

        if !self.hotkey_listening && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.hotkey_modal_target = None;
            self.sync_hotkeys_and_tray();
            return;
        }

        let pal = self.palette;
        let s = self.s();
        if dim_backdrop(ctx, "hotkey_backdrop") {
            self.hotkey_modal_target = None;
            self.sync_hotkeys_and_tray();
            return;
        }

        if let Some(win_resp) = egui::Window::new("hotkey_modal")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .fixed_size(Vec2::new(410.0, 210.0))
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
                        RichText::new(s.assign_global_hotkey)
                            .size(16.0)
                            .strong()
                            .color(pal.ink_primary),
                    );
                });

                ui.add_space(12.0);

                let box_frame = egui::Frame::new()
                    .fill(pal.bg_desk)
                    .stroke(Stroke::new(
                        1.4_f32,
                        if self.hotkey_listening { pal.accent } else { pal.hairline },
                    ))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 18))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            if self.hotkey_listening {
                                let (c, a, sh, w) = live_windows_modifiers();
                                let mut held = Vec::new();
                                if c {
                                    held.push("Ctrl");
                                }
                                if a {
                                    held.push("Alt");
                                }
                                if sh {
                                    held.push("Shift");
                                }
                                if w {
                                    held.push("Win");
                                }
                                if held.is_empty() {
                                    ui.label(
                                        RichText::new(s.press_combination)
                                            .size(14.0)
                                            .color(pal.accent)
                                            .strong(),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new(format!("{} + ...", held.join(" + ")))
                                            .size(16.0)
                                            .color(pal.accent)
                                            .strong(),
                                    );
                                }
                            } else {
                                ui.label(
                                    RichText::new(self.hotkey_draft.display_label())
                                        .size(16.5)
                                        .strong()
                                        .color(pal.ink_primary),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(s.recapture)
                                        .size(11.5)
                                        .color(pal.ink_secondary),
                                );
                            }
                        });
                    });

                let box_resp = ui.interact(
                    box_frame.response.rect,
                    egui::Id::new("hotkey_capture_box"),
                    Sense::click(),
                );
                if box_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if box_resp.clicked() {
                    if let Some(hm) = &mut self.hotkey_manager {
                        hm.unregister_all();
                    }
                    self.hotkey_prev_down = snapshot_vk_state();
                    self.hotkey_listening = true;
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("hotkey_capture_box")));
                }

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(s.save_hotkey).color(Color32::WHITE).strong())
                                .fill(pal.accent),
                        )
                        .clicked()
                    {
                        let binding = self.hotkey_draft.clone();
                        self.hotkey_modal_target = None;
                        self.hotkey_listening = false;
                        self.apply_hotkey_target(target.clone(), Some(binding));
                    }

                    if ui.button(s.remove_hotkey).clicked() {
                        self.hotkey_modal_target = None;
                        self.hotkey_listening = false;
                        self.apply_hotkey_target(target, None);
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button(s.cancel).clicked() {
                            self.hotkey_modal_target = None;
                            self.hotkey_listening = false;
                            self.sync_hotkeys_and_tray();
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
        let s = self.s();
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
                    RichText::new(s.keep_display_config)
                        .size(15.0)
                        .strong()
                        .color(pal.ink_primary),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{} {secs} {}",
                        s.auto_revert_prefix, s.auto_revert_suffix
                    ))
                    .size(13.0)
                    .color(pal.ink_secondary),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(s.keep_changes).color(Color32::WHITE).strong())
                                .fill(pal.accent),
                        )
                        .clicked()
                    {
                        self.pending_revert = None;
                        self.show_toast(s.changes_confirmed, false);
                    }
                    if ui.button(s.revert_now).clicked() {
                        if let Some(rev) = self.pending_revert.take() {
                            let _ = display::apply_captured_config(&rev.previous_config);
                            self.refresh_live();
                            self.load_working_from_selection();
                            self.show_toast(s.config_reverted, false);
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
        let s = self.s();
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
                        RichText::new(s.close_modal_title)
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
                    RichText::new(s.close_modal_desc)
                        .size(12.5)
                        .color(pal.ink_secondary),
                );
                ui.add_space(10.0);

                ui.checkbox(&mut self.remember_close_choice, s.remember_choice);

                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(s.close_minimize)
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
                                RichText::new(s.close_exit).color(pal.danger),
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

const WIN_VK_MAP: &[(i32, &str)] = &[
    (0x08, "Backspace"),
    (0x09, "Tab"),
    (0x0D, "Enter"),
    (0x13, "Pause"),
    (0x14, "CapsLock"),
    (0x20, "Space"),
    (0x21, "PageUp"),
    (0x22, "PageDown"),
    (0x23, "End"),
    (0x24, "Home"),
    (0x25, "ArrowLeft"),
    (0x26, "ArrowUp"),
    (0x27, "ArrowRight"),
    (0x28, "ArrowDown"),
    (0x2C, "PrintScreen"),
    (0x2D, "Insert"),
    (0x2E, "Delete"),
    (0x30, "Digit0"),
    (0x31, "Digit1"),
    (0x32, "Digit2"),
    (0x33, "Digit3"),
    (0x34, "Digit4"),
    (0x35, "Digit5"),
    (0x36, "Digit6"),
    (0x37, "Digit7"),
    (0x38, "Digit8"),
    (0x39, "Digit9"),
    (0x41, "KeyA"),
    (0x42, "KeyB"),
    (0x43, "KeyC"),
    (0x44, "KeyD"),
    (0x45, "KeyE"),
    (0x46, "KeyF"),
    (0x47, "KeyG"),
    (0x48, "KeyH"),
    (0x49, "KeyI"),
    (0x4A, "KeyJ"),
    (0x4B, "KeyK"),
    (0x4C, "KeyL"),
    (0x4D, "KeyM"),
    (0x4E, "KeyN"),
    (0x4F, "KeyO"),
    (0x50, "KeyP"),
    (0x51, "KeyQ"),
    (0x52, "KeyR"),
    (0x53, "KeyS"),
    (0x54, "KeyT"),
    (0x55, "KeyU"),
    (0x56, "KeyV"),
    (0x57, "KeyW"),
    (0x58, "KeyX"),
    (0x59, "KeyY"),
    (0x5A, "KeyZ"),
    (0x60, "Numpad0"),
    (0x61, "Numpad1"),
    (0x62, "Numpad2"),
    (0x63, "Numpad3"),
    (0x64, "Numpad4"),
    (0x65, "Numpad5"),
    (0x66, "Numpad6"),
    (0x67, "Numpad7"),
    (0x68, "Numpad8"),
    (0x69, "Numpad9"),
    (0x6A, "NumpadMultiply"),
    (0x6B, "NumpadAdd"),
    (0x6D, "NumpadSubtract"),
    (0x6E, "NumpadDecimal"),
    (0x6F, "NumpadDivide"),
    (0x70, "F1"),
    (0x71, "F2"),
    (0x72, "F3"),
    (0x73, "F4"),
    (0x74, "F5"),
    (0x75, "F6"),
    (0x76, "F7"),
    (0x77, "F8"),
    (0x78, "F9"),
    (0x79, "F10"),
    (0x7A, "F11"),
    (0x7B, "F12"),
    (0x7C, "F13"),
    (0x7D, "F14"),
    (0x7E, "F15"),
    (0x7F, "F16"),
    (0x80, "F17"),
    (0x81, "F18"),
    (0x82, "F19"),
    (0x83, "F20"),
    (0x84, "F21"),
    (0x85, "F22"),
    (0x86, "F23"),
    (0x87, "F24"),
    (0x90, "NumLock"),
    (0x91, "ScrollLock"),
    (0xAD, "AudioVolumeMute"),
    (0xAE, "AudioVolumeDown"),
    (0xAF, "AudioVolumeUp"),
    (0xB0, "MediaTrackNext"),
    (0xB1, "MediaTrackPrevious"),
    (0xB2, "MediaStop"),
    (0xB3, "MediaPlayPause"),
    (0xBA, "Semicolon"),
    (0xBB, "Equal"),
    (0xBC, "Comma"),
    (0xBD, "Minus"),
    (0xBE, "Period"),
    (0xBF, "Slash"),
    (0xC0, "Backquote"),
    (0xDB, "BracketLeft"),
    (0xDC, "Backslash"),
    (0xDD, "BracketRight"),
    (0xDE, "Quote"),
];

fn snapshot_vk_state() -> [bool; 256] {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let mut state = [false; 256];
    unsafe {
        state[0x1B] = (GetAsyncKeyState(0x1B) as u16 & 0x8000) != 0;
        for &(vk, _) in WIN_VK_MAP {
            state[vk as usize] = (GetAsyncKeyState(vk) as u16 & 0x8000) != 0;
        }
    }
    state
}

fn live_windows_modifiers() -> (bool, bool, bool, bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    unsafe {
        let down = |vk: i32| (GetAsyncKeyState(vk) as u16 & 0x8000) != 0;
        let ctrl = down(VK_CONTROL.0 as i32);
        let alt = down(VK_MENU.0 as i32);
        let shift = down(VK_SHIFT.0 as i32);
        let win_key = down(VK_LWIN.0 as i32) || down(VK_RWIN.0 as i32);
        (ctrl, alt, shift, win_key)
    }
}

fn enable_monitor_without_collision(monitors: &mut [MonitorSummary], idx: usize) {
    let max_right = monitors
        .iter()
        .enumerate()
        .filter(|(i, m)| *i != idx && m.active)
        .map(|(_, m)| m.x + m.width as i32)
        .max()
        .unwrap_or(0);

    let Some(target) = monitors.get(idx).cloned() else {
        return;
    };
    let w = if target.width == 0 { 1920 } else { target.width };
    let h = if target.height == 0 { 1080 } else { target.height };

    let collides = monitors.iter().enumerate().any(|(i, m)| {
        i != idx
            && m.active
            && target.x < m.x + m.width as i32
            && target.x + w as i32 > m.x
            && target.y < m.y + m.height as i32
            && target.y + h as i32 > m.y
    });

    if let Some(m) = monitors.get_mut(idx) {
        m.active = true;
        m.width = w;
        m.height = h;
        if collides {
            m.x = max_right;
            m.y = 0;
        }
    }
    display::normalize_monitor_positions(monitors);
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
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
        ui.spacing_mut().item_spacing.x = 5.0;
        ui.add(
            egui::Button::image_and_text(
                icons::svg_icon(uri, bytes, 14.0, Some(pal.ink_secondary)),
                RichText::new(label).size(12.5).color(pal.ink_primary),
            )
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .min_size(Vec2::new(0.0, 28.0)),
        )
        .on_hover_text(tooltip)
        .clicked()
    })
    .inner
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

fn has_distinct_comm_audio(devices: &[AudioDevice]) -> bool {
    let default_id = devices.iter().find(|d| d.is_default).map(|d| d.id.as_str());
    let comm_id = devices
        .iter()
        .find(|d| d.is_default_communications)
        .map(|d| d.id.as_str());
    matches!((default_id, comm_id), (Some(a), Some(b)) if a != b)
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

fn setup_fonts(ctx: &egui::Context, lang: Language) {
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

    let cjk_candidates: &[&str] = match lang {
        Language::Ja => &[
            "C:\\Windows\\Fonts\\YuGothR.ttc",
            "C:\\Windows\\Fonts\\meiryo.ttc",
            "C:\\Windows\\Fonts\\msgothic.ttc",
        ],
        Language::Zh => &[
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\simhei.ttf",
        ],
        Language::Ko => &["C:\\Windows\\Fonts\\malgun.ttf"],
        _ => &[],
    };
    for path in cjk_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk_fallback".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
                family.push("cjk_fallback".to_owned());
            }
            break;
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
