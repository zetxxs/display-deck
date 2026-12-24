// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod autostart;
mod display;
mod flyout;
mod hotkeys;
mod i18n;
mod icons;
mod logger;
mod profile;
mod tray;
mod ui;
mod updater;

use crate::hotkeys::{HotkeyAction, HotkeyManager};
use crate::profile::DisplayProfile;
use crate::tray::TrayManager;
use crate::ui::{AppEvent, DisplayDeckApp};
use crossbeam_channel::{select, unbounded};
use eframe::egui::{IconData, ViewportBuilder};
use global_hotkey::GlobalHotKeyEvent;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};

pub fn trim_process_memory() {
    unsafe {
        use windows::Win32::System::Memory::{
            SetProcessWorkingSetSizeEx, SETPROCESSWORKINGSETSIZEEX_FLAGS,
        };
        use windows::Win32::System::Threading::GetCurrentProcess;
        let _ = SetProcessWorkingSetSizeEx(
            GetCurrentProcess(),
            usize::MAX,
            usize::MAX,
            SETPROCESSWORKINGSETSIZEEX_FLAGS(0),
        );
    }
}

pub fn show_main_window_native() {
    unsafe {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{
            FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
        };
        if let Ok(hwnd) = FindWindowW(None, w!("DisplayDeck")) {
            if !hwnd.0.is_null() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }
}

pub fn hide_main_window_native() {
    unsafe {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, ShowWindow, SW_HIDE};
        if let Ok(hwnd) = FindWindowW(None, w!("DisplayDeck")) {
            if !hwnd.0.is_null() {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }
}

pub fn signal_existing_instance_show() {
    unsafe {
        use windows::core::w;
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{OpenEventW, SetEvent, EVENT_MODIFY_STATE};
        if let Ok(ev) = OpenEventW(EVENT_MODIFY_STATE, false, w!("Local\\DisplayDeck_ShowWindow_Event")) {
            let _ = SetEvent(ev);
            let _ = CloseHandle(ev);
        }
    }
}

fn acquire_single_instance_or_focus(wait_for_release: bool) -> Option<windows::Win32::Foundation::HANDLE> {
    unsafe {
        use windows::core::w;
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;

        let attempts = if wait_for_release { 50 } else { 1 };
        for i in 0..attempts {
            let handle =
                CreateMutexW(None, false, w!("Local\\DisplayDeck_SingleInstance_Mutex")).ok()?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = windows::Win32::Foundation::CloseHandle(handle);
                if wait_for_release && i + 1 < attempts {
                    std::thread::sleep(Duration::from_millis(100));
                    continue;
                }
                show_main_window_native();
                signal_existing_instance_show();
                return None;
            }
            return Some(handle);
        }
        None
    }
}

fn attach_parent_console_if_needed() {
    #[cfg(not(debug_assertions))]
    unsafe {
        use windows::Win32::System::Console::{AttachConsole, ATTACH_PARENT_PROCESS};
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn handle_cli_if_present() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        return None;
    }

    let mut start_minimized = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--minimized" => {
                start_minimized = true;
                i += 1;
            }
            "--relaunch" | "--show" => {
                i += 1;
            }
            "--install-high-priority-autostart" => {
                return Some(if autostart::install_high_priority_task_now().is_ok() {
                    0
                } else {
                    1
                });
            }
            "--remove-high-priority-autostart" => {
                return Some(if autostart::remove_high_priority_task_now().is_ok() {
                    0
                } else {
                    1
                });
            }
            "--help" | "-h" => {
                attach_parent_console_if_needed();
                println!(
                    "DisplayDeck - Gestor moderno de perfiles de monitores\n\n\
                     Uso:\n  \
                     display-deck.exe                 Abre la interfaz gráfica\n  \
                     display-deck.exe --minimized     Inicia oculto en la bandeja del sistema\n  \
                     display-deck.exe --list          Lista los perfiles guardados\n  \
                     display-deck.exe --apply <name>  Aplica un perfil por nombre o ID\n  \
                     display-deck.exe --save <name>   Guarda el layout actual como perfil\n  \
                     display-deck.exe --off           Apaga todos los monitores\n  \
                     display-deck.exe --help          Muestra esta ayuda"
                );
                return Some(0);
            }
            "--list" => {
                attach_parent_console_if_needed();
                match profile::load_all_profiles() {
                    Ok(profiles) => {
                        if profiles.is_empty() {
                            println!("No hay perfiles guardados.");
                        } else {
                            for p in profiles {
                                let hk = p
                                    .hotkey
                                    .as_ref()
                                    .map(|h| format!(" [{}]", h.display_label()))
                                    .unwrap_or_default();
                                println!(
                                    "- {}{} ({}/{} activos)",
                                    p.name,
                                    hk,
                                    p.active_monitor_count(),
                                    p.total_monitor_count()
                                );
                            }
                        }
                        return Some(0);
                    }
                    Err(e) => {
                        eprintln!("Error: {e}");
                        return Some(1);
                    }
                }
            }
            "--apply" => {
                attach_parent_console_if_needed();
                let Some(target) = args.get(i + 1) else {
                    eprintln!("Falta el nombre del perfil después de --apply");
                    return Some(1);
                };
                match profile::load_all_profiles() {
                    Ok(profiles) => {
                        let found = profiles.iter().find(|p| {
                            p.name.eq_ignore_ascii_case(target) || p.id.eq_ignore_ascii_case(target)
                        });
                        if let Some(p) = found {
                            match display::apply_profile(p) {
                                Ok(()) => {
                                    let _ = audio::apply_profile_audio(
                                        p.audio_device_id.as_deref(),
                                        p.audio_comm_device_id.as_deref(),
                                    );
                                    let mut sets = profile::load_settings();
                                    if sets.last_applied_profile_id.as_deref() != Some(p.id.as_str()) {
                                        sets.last_applied_profile_id = Some(p.id.clone());
                                        let _ = profile::save_settings(&sets);
                                    }
                                    println!("Perfil '{}' aplicado.", p.name);
                                    return Some(0);
                                }
                                Err(e) => {
                                    eprintln!("Error al aplicar perfil: {e}");
                                    return Some(1);
                                }
                            }
                        } else {
                            eprintln!("No se encontró ningún perfil llamado '{target}'.");
                            return Some(1);
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {e}");
                        return Some(1);
                    }
                }
            }
            "--save" => {
                attach_parent_console_if_needed();
                let Some(name) = args.get(i + 1) else {
                    eprintln!("Falta el nombre del perfil después de --save");
                    return Some(1);
                };
                match display::capture_current_config() {
                    Ok(cfg) => {
                        let audio_devices = audio::list_playback_devices();
                        let default_audio = audio_devices.iter().find(|d| d.is_default).cloned();
                        let comm_audio = audio_devices
                            .iter()
                            .find(|d| d.is_default_communications)
                            .filter(|d| default_audio.as_ref().map(|def| def.id.as_str()) != Some(d.id.as_str()))
                            .cloned();
                        let prof = DisplayProfile {
                            id: profile::generate_profile_id(name),
                            name: name.clone(),
                            hotkey: None,
                            created_at_unix: profile::now_unix(),
                            monitors: cfg.monitors,
                            adapters: cfg.adapters,
                            paths: cfg.paths,
                            modes: cfg.modes,
                            audio_device_id: default_audio.as_ref().map(|d| d.id.clone()),
                            audio_device_name: default_audio.map(|d| d.name),
                            audio_comm_device_id: comm_audio.as_ref().map(|d| d.id.clone()),
                            audio_comm_device_name: comm_audio.map(|d| d.name),
                        };
                        match profile::save_profile(&prof) {
                            Ok(()) => {
                                println!("Perfil '{}' guardado.", prof.name);
                                return Some(0);
                            }
                            Err(e) => {
                                eprintln!("Error: {e}");
                                return Some(1);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Error: {e}");
                        return Some(1);
                    }
                }
            }
            "--off" => {
                display::turn_off_monitors();
                std::thread::sleep(Duration::from_millis(500));
                return Some(0);
            }
            other => {
                attach_parent_console_if_needed();
                eprintln!("Argumento desconocido: {other}. Usa --help para ver opciones.");
                return Some(1);
            }
        }
    }

    if start_minimized {
        return None;
    }
    None
}

fn main() -> eframe::Result<()> {
    updater::cleanup_old_binary();

    if let Some(exit_code) = handle_cli_if_present() {
        std::process::exit(exit_code);
    }

    let wait_relaunch = std::env::args().any(|a| a == "--relaunch");
    let _single_instance = match acquire_single_instance_or_focus(wait_relaunch) {
        Some(h) => h,
        None => std::process::exit(0),
    };

    let is_first_run = !profile::settings_path().exists();
    let mut settings = profile::load_settings();
    settings.start_with_windows = autostart::is_enabled();
    if is_first_run {
        let _ = profile::save_settings(&settings);
    }
    let force_show = std::env::args().any(|a| a == "--show");
    let force_minimized = std::env::args().any(|a| a == "--minimized");
    let start_minimized = if is_first_run || force_show {
        false
    } else if wait_relaunch {
        force_minimized
    } else {
        force_minimized || settings.start_minimized
    };
    logger::init();
    let shared_settings = Arc::new(Mutex::new(settings.clone()));

    let profiles = profile::load_all_profiles().unwrap_or_default();
    logger::info(&format!(
        "Loaded {} profile(s), language={}, first_run={}, start_minimized={}",
        profiles.len(),
        settings.language,
        is_first_run,
        start_minimized
    ));
    let shared_profiles = Arc::new(Mutex::new(profiles.clone()));
    let last_applied_profile_id = Arc::new(Mutex::new(settings.last_applied_profile_id.clone()));
    let window_visible = Arc::new(AtomicBool::new(!start_minimized));
    let (event_tx, event_rx) = unbounded::<AppEvent>();

    if !wait_relaunch && !is_first_run {
        let profs_st = Arc::clone(&shared_profiles);
        let sets_st = Arc::clone(&shared_settings);
        let last_st = Arc::clone(&last_applied_profile_id);
        let vis_st = Arc::clone(&window_visible);
        let tx_st = event_tx.clone();
        std::thread::spawn(move || {
            unsafe {
                use windows::Win32::System::Threading::{
                    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL,
                };
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
            }

            let sets = sets_st.lock().unwrap().clone();
            let profs = profs_st.lock().unwrap().clone();

            let mut applied_startup_profile: Option<DisplayProfile> = None;
            if let Some(p) = profile::resolve_startup_profile(&sets, &profs) {
                match display::apply_profile(p) {
                    Ok(()) => {
                        logger::info(&format!("Startup applied profile '{}'", p.name));
                        record_last_applied_profile(&last_st, &sets_st, &p.id);
                        if let Err(e) = audio::apply_profile_audio(
                            p.audio_device_id.as_deref(),
                            p.audio_comm_device_id.as_deref(),
                        ) {
                            logger::error(&format!("Startup audio switch failed: {e}"));
                        }
                        if vis_st.load(Ordering::Relaxed) {
                            let _ = tx_st.send(AppEvent::DisplayTopologyChanged);
                        }
                        applied_startup_profile = Some(p.clone());
                    }
                    Err(e) => {
                        logger::error(&format!("Startup apply '{}' failed: {e}", p.name));
                    }
                }
            }

            let audio_target_data: Option<(String, Option<String>, Option<String>)> =
                if sets.enforce_profile_audio_on_startup {
                    let has_audio = |p: &DisplayProfile| {
                        p.audio_device_id.as_deref().is_some_and(|s| !s.is_empty())
                            || p.audio_comm_device_id
                                .as_deref()
                                .is_some_and(|s| !s.is_empty())
                    };
                    applied_startup_profile
                        .as_ref()
                        .filter(|p| has_audio(p))
                        .or_else(|| {
                            sets.last_applied_profile_id.as_deref().and_then(|id| {
                                profs.iter().find(|p| p.id == id && has_audio(p))
                            })
                        })
                        .or_else(|| {
                            display::capture_current_config().ok().and_then(|cfg| {
                                profile::match_profile_by_live_monitors(&cfg.monitors, &profs)
                                    .filter(|p| has_audio(p))
                            })
                        })
                        .map(|p| {
                            (
                                p.name.clone(),
                                p.audio_device_id.clone(),
                                p.audio_comm_device_id.clone(),
                            )
                        })
                } else {
                    None
                };

            drop(applied_startup_profile);
            drop(profs);
            drop(sets);

            unsafe {
                use windows::Win32::System::Threading::{
                    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_NORMAL,
                };
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL);
            }

            if let Some((target_name, target_def, target_comm)) = audio_target_data {
                for delay_ms in [0u64, 1500, 4000] {
                    if delay_ms > 0 {
                        std::thread::sleep(Duration::from_millis(delay_ms));
                    }
                    match audio::ensure_profile_audio(
                        target_def.as_deref(),
                        target_comm.as_deref(),
                    ) {
                        Ok(true) => logger::info(&format!(
                            "Startup audio enforced for profile '{target_name}'"
                        )),
                        Ok(false) => {}
                        Err(e) => logger::error(&format!(
                            "Startup audio enforcement failed for '{target_name}': {e}"
                        )),
                    }
                }
            }

            if !vis_st.load(Ordering::Relaxed) {
                trim_process_memory();
            }
        });
    }

    let mut hotkey_manager = HotkeyManager::new().ok();
    if let Some(hm) = &mut hotkey_manager {
        let _ = hm.sync_all(&profiles, &settings);
    }

    let tray_lang = i18n::resolve_language(&settings.language);
    let tray_manager = TrayManager::new(&profiles, tray_lang).ok();
    let (rgba, w, h) = tray::generate_icon_rgba();
    let icon = IconData {
        rgba,
        width: w,
        height: h,
    };

    let viewport = ViewportBuilder::default()
        .with_title("DisplayDeck")
        .with_decorations(false)
        .with_inner_size([960.0, 630.0])
        .with_min_inner_size([760.0, 520.0])
        .with_visible(!start_minimized)
        .with_active(!start_minimized)
        .with_icon(icon);

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let shared_for_bg = Arc::clone(&shared_profiles);
    let settings_for_bg = Arc::clone(&shared_settings);
    let settings_for_ui = Arc::clone(&shared_settings);
    let last_id_for_bg = Arc::clone(&last_applied_profile_id);
    let last_id_for_ui = Arc::clone(&last_applied_profile_id);
    let visible_for_bg = Arc::clone(&window_visible);
    let visible_for_ui = Arc::clone(&window_visible);

    if start_minimized {
        trim_process_memory();
    }

    let tx_ui = event_tx.clone();
    eframe::run_native(
        "DisplayDeck",
        native_options,
        Box::new(move |cc| {
            let egui_ctx = cc.egui_ctx.clone();
            let tx = event_tx.clone();
            let tx_hotplug = event_tx.clone();
            let ctx_hotplug = cc.egui_ctx.clone();
            let vis_hotplug = Arc::clone(&visible_for_bg);

            display::spawn_display_change_watcher(move || {
                if vis_hotplug.load(Ordering::Relaxed) {
                    let _ = tx_hotplug.send(AppEvent::DisplayTopologyChanged);
                    ctx_hotplug.request_repaint();
                }
            });

            let profiles_bg = Arc::clone(&shared_for_bg);
            let settings_bg = Arc::clone(&settings_for_bg);
            let last_bg = Arc::clone(&last_id_for_bg);
            let vis_bg = Arc::clone(&visible_for_bg);

            {
                let vis_wake = Arc::clone(&visible_for_bg);
                let tx_wake = event_tx.clone();
                let ctx_wake = cc.egui_ctx.clone();
                unsafe {
                    use windows::core::w;
                    use windows::Win32::System::Threading::CreateEventW;
                    if let Ok(ev) = CreateEventW(None, false, false, w!("Local\\DisplayDeck_ShowWindow_Event")) {
                        let raw_ev = ev.0 as usize;
                        std::thread::spawn(move || {
                            use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
                            use windows::Win32::System::Threading::{WaitForSingleObject, INFINITE};
                            let handle = HANDLE(raw_ev as *mut _);
                            while WaitForSingleObject(handle, INFINITE) == WAIT_OBJECT_0 {
                                vis_wake.store(true, Ordering::Relaxed);
                                show_main_window_native();
                                let _ = tx_wake.send(AppEvent::ShowWindow);
                                ctx_wake.request_repaint();
                            }
                        });
                    }
                }
            }

            // Event-driven listener: blocks with 0% CPU until a tray or hotkey event arrives.
            std::thread::spawn(move || {
                let tray_rx = TrayIconEvent::receiver();
                let hk_rx = GlobalHotKeyEvent::receiver();

                let handle_profile_trigger = |pid: &str| {
                    record_last_applied_profile(&last_bg, &settings_bg, pid);
                    if vis_bg.load(Ordering::Relaxed) {
                        let _ = tx.send(AppEvent::ApplyProfileById(pid.to_string()));
                        egui_ctx.request_repaint();
                    } else {
                        let prof = {
                            let guard = profiles_bg.lock().unwrap();
                            guard.iter().find(|p| p.id == pid).cloned()
                        };
                        if let Some(p) = prof {
                            match display::apply_profile(&p) {
                                Ok(()) => {
                                    logger::info(&format!("Background applied profile '{}'", p.name));
                                    if let Err(e) = audio::apply_profile_audio(
                                        p.audio_device_id.as_deref(),
                                        p.audio_comm_device_id.as_deref(),
                                    ) {
                                        logger::error(&format!("Audio switch failed: {e}"));
                                    }
                                }
                                Err(e) => {
                                    logger::error(&format!("Background apply '{}' failed: {e}", p.name));
                                }
                            }
                        }
                    }
                };

                let handle_next_profile = || {
                    let next_pid = {
                        let guard = profiles_bg.lock().unwrap();
                        if guard.is_empty() {
                            None
                        } else {
                            let last = last_bg.lock().unwrap().clone();
                            let next_idx = last
                                .and_then(|lid| guard.iter().position(|p| p.id == lid))
                                .map(|i| (i + 1) % guard.len())
                                .unwrap_or(0);
                            Some(guard[next_idx].id.clone())
                        }
                    };
                    if let Some(pid) = next_pid {
                        handle_profile_trigger(&pid);
                    }
                };

                let handle_turn_off = || {
                    if vis_bg.load(Ordering::Relaxed) {
                        let _ = tx.send(AppEvent::TurnOffMonitors);
                        egui_ctx.request_repaint();
                    } else {
                        display::turn_off_monitors();
                    }
                };

                loop {
                    select! {
                        recv(tray_rx) -> msg => {
                            if let Ok(ev) = msg {
                                match ev {
                                    TrayIconEvent::Click {
                                        button: MouseButton::Left,
                                        button_state: MouseButtonState::Up,
                                        ..
                                    }
                                    | TrayIconEvent::DoubleClick {
                                        button: MouseButton::Left,
                                        ..
                                    } => {
                                        vis_bg.store(true, Ordering::Relaxed);
                                        show_main_window_native();
                                        let _ = tx.send(AppEvent::ShowWindow);
                                        egui_ctx.request_repaint();
                                    }
                                    TrayIconEvent::Click {
                                        button: MouseButton::Right,
                                        button_state: MouseButtonState::Up,
                                        ..
                                    } => {
                                        let profs = profiles_bg.lock().unwrap().clone();
                                        let active_id = last_bg.lock().unwrap().clone();
                                        let sets = settings_bg.lock().unwrap().clone();
                                        let tx_f = tx.clone();
                                        let ctx_f = egui_ctx.clone();
                                        let vis_f = Arc::clone(&vis_bg);
                                        let profs_f = Arc::clone(&profiles_bg);
                                        let sets_f = Arc::clone(&settings_bg);
                                        let last_f = Arc::clone(&last_bg);
                                        flyout::toggle_tray_flyout(profs, active_id, sets, move |act| {
                                            use flyout::FlyoutAction;
                                            match act {
                                                FlyoutAction::ShowMain => {
                                                    vis_f.store(true, Ordering::Relaxed);
                                                    show_main_window_native();
                                                    let _ = tx_f.send(AppEvent::ShowWindow);
                                                    ctx_f.request_repaint();
                                                }
                                                FlyoutAction::EditProfileHotkey(pid) => {
                                                    vis_f.store(true, Ordering::Relaxed);
                                                    show_main_window_native();
                                                    let _ = tx_f.send(AppEvent::EditProfileHotkey(pid));
                                                    ctx_f.request_repaint();
                                                }
                                                FlyoutAction::ApplyProfile(pid) => {
                                                    record_last_applied_profile(&last_f, &sets_f, &pid);
                                                    if vis_f.load(Ordering::Relaxed) {
                                                        let _ = tx_f.send(AppEvent::ApplyProfileById(pid));
                                                        ctx_f.request_repaint();
                                                    } else {
                                                        let prof = profs_f
                                                            .lock()
                                                            .unwrap()
                                                            .iter()
                                                            .find(|p| p.id == pid)
                                                            .cloned();
                                                        if let Some(p) = prof {
                                                            if display::apply_profile(&p).is_ok() {
                                                                let _ = audio::apply_profile_audio(
                                                                    p.audio_device_id.as_deref(),
                                                                    p.audio_comm_device_id.as_deref(),
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                                FlyoutAction::TurnOff => {
                                                    if vis_f.load(Ordering::Relaxed) {
                                                        let _ = tx_f.send(AppEvent::TurnOffMonitors);
                                                        ctx_f.request_repaint();
                                                    } else {
                                                        display::turn_off_monitors();
                                                    }
                                                }
                                                FlyoutAction::Quit => {
                                                    if !vis_f.load(Ordering::Relaxed) {
                                                        std::process::exit(0);
                                                    }
                                                    let _ = tx_f.send(AppEvent::QuitApp);
                                                    ctx_f.request_repaint();
                                                }
                                            }
                                        });
                                    }
                                    _ => {}
                                }
                            }
                        }
                        recv(hk_rx) -> msg => {
                            if let Ok(ev) = msg {
                                if ev.state == global_hotkey::HotKeyState::Pressed {
                                    let profs = profiles_bg.lock().unwrap().clone();
                                    let sets = settings_bg.lock().unwrap().clone();
                                    if let Some(act) = hotkeys::resolve_hotkey_action(ev.id, &profs, &sets) {
                                        match act {
                                            HotkeyAction::ApplyProfile(pid) => handle_profile_trigger(&pid),
                                            HotkeyAction::NextProfile => handle_next_profile(),
                                            HotkeyAction::TurnOffMonitors => handle_turn_off(),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            });

            let app = DisplayDeckApp::new(
                cc,
                shared_profiles,
                settings_for_ui,
                hotkey_manager,
                tray_manager,
                tx_ui,
                event_rx,
                visible_for_ui,
                last_id_for_ui,
                is_first_run,
            );
            if start_minimized {
                trim_process_memory();
            }
            Ok(Box::new(app))
        }),
    )
}

fn record_last_applied_profile(
    last_applied: &Arc<Mutex<Option<String>>>,
    shared_settings: &Arc<Mutex<profile::AppSettings>>,
    pid: &str,
) {
    *last_applied.lock().unwrap() = Some(pid.to_string());
    let mut sets = shared_settings.lock().unwrap();
    if sets.last_applied_profile_id.as_deref() != Some(pid) {
        sets.last_applied_profile_id = Some(pid.to_string());
        let _ = profile::save_settings(&sets);
    }
}
