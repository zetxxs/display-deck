// SPDX-License-Identifier: GPL-3.0-or-later

use crate::i18n::{self, Language};
use crate::profile::DisplayProfile;
use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const ACTION_SHOW: &str = "action:show";
pub const ACTION_OFF: &str = "action:off";
pub const ACTION_SOLO_PRIMARY: &str = "action:solo_primary";
pub const ACTION_EXTEND_ALL: &str = "action:extend_all";
pub const ACTION_CLONE_ALL: &str = "action:clone_all";
pub const ACTION_QUICK_SAVE: &str = "action:quick_save";
pub const ACTION_NEXT_PROFILE: &str = "action:next_profile";
pub const ACTION_QUIT: &str = "action:quit";
pub const PROFILE_PREFIX: &str = "profile:";

pub struct TrayManager {
    tray: TrayIcon,
}

impl TrayManager {
    pub fn new(profiles: &[DisplayProfile], lang: Language) -> Result<Self, String> {
        let s = i18n::tr(lang);
        let icon = build_tray_icon()?;
        let menu = build_menu(profiles, lang)?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(s.tray_tooltip)
            .with_icon(icon)
            .build()
            .map_err(|e| format!("No se pudo crear el icono de bandeja: {e}"))?;
        Ok(Self { tray })
    }

    pub fn rebuild_menu(&self, profiles: &[DisplayProfile], lang: Language) -> Result<(), String> {
        let s = i18n::tr(lang);
        let menu = build_menu(profiles, lang)?;
        self.tray.set_menu(Some(Box::new(menu)));
        let _ = self.tray.set_tooltip(Some(s.tray_tooltip));
        Ok(())
    }
}

fn build_menu(profiles: &[DisplayProfile], lang: Language) -> Result<Menu, String> {
    let s = i18n::tr(lang);
    let menu = Menu::new();
    if profiles.is_empty() {
        let empty = MenuItem::new(s.tray_no_profiles, false, None);
        menu.append(&empty)
            .map_err(|e| format!("Error en menú de bandeja: {e}"))?;
    } else {
        let quick_next = MenuItem::with_id(
            ACTION_NEXT_PROFILE,
            s.tray_quick_next,
            true,
            None,
        );
        menu.append(&quick_next)
            .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
            .map_err(|e| format!("Error en menú de bandeja: {e}"))?;

        for profile in profiles {
            let label = match &profile.hotkey {
                Some(hk) => format!("{}  ({})", profile.name, hk.display_label()),
                None => profile.name.clone(),
            };
            let item = MenuItem::with_id(
                format!("{PROFILE_PREFIX}{}", profile.id),
                label,
                true,
                None,
            );
            menu.append(&item)
                .map_err(|e| format!("Error en menú de bandeja: {e}"))?;
        }
    }

    menu.append(&PredefinedMenuItem::separator())
        .map_err(|e| format!("Error en menú de bandeja: {e}"))?;

    let solo_item = MenuItem::with_id(ACTION_SOLO_PRIMARY, s.tray_solo_primary, true, None);
    let extend_item = MenuItem::with_id(ACTION_EXTEND_ALL, s.tray_extend_all, true, None);
    let clone_item = MenuItem::with_id(ACTION_CLONE_ALL, s.tray_clone_all, true, None);
    let save_item = MenuItem::with_id(ACTION_QUICK_SAVE, s.tray_save_current, true, None);

    menu.append(&solo_item)
        .and_then(|_| menu.append(&extend_item))
        .and_then(|_| menu.append(&clone_item))
        .and_then(|_| menu.append(&save_item))
        .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
        .map_err(|e| format!("Error en menú de bandeja: {e}"))?;

    let off_item = MenuItem::with_id(ACTION_OFF, s.tray_turn_off, true, None);
    let show_item = MenuItem::with_id(ACTION_SHOW, s.tray_open, true, None);
    let quit_item = MenuItem::with_id(ACTION_QUIT, s.tray_quit, true, None);

    menu.append(&off_item)
        .and_then(|_| menu.append(&show_item))
        .and_then(|_| menu.append(&quit_item))
        .map_err(|e| format!("Error en menú de bandeja: {e}"))?;

    Ok(menu)
}

pub fn generate_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];

    for y in 0..size {
        for x in 0..size {
            let idx = (y * size + x) * 4;
            let fx = x as f32;
            let fy = y as f32;

            // Rounded dark matte graphite background (#17171A)
            let in_bg = rounded_rect_sdf(fx + 0.5, fy + 0.5, 1.0, 1.0, 30.0, 30.0, 6.0) <= 0.0;
            if !in_bg {
                continue;
            }

            // Subtle hairline border (#2C2C32)
            let border = rounded_rect_sdf(fx + 0.5, fy + 0.5, 1.0, 1.0, 30.0, 30.0, 6.0) > -1.2;
            let mut r = if border { 44 } else { 23 };
            let mut g = if border { 44 } else { 23 };
            let mut b = if border { 50 } else { 26 };

            // Back secondary monitor (top-right, Signal Orange #E86A33)
            let m2 = rounded_rect_sdf(fx + 0.5, fy + 0.5, 13.0, 6.0, 27.0, 18.0, 2.0) <= 0.0;
            let m2_inner = rounded_rect_sdf(fx + 0.5, fy + 0.5, 14.8, 7.8, 25.2, 16.2, 1.0) <= 0.0;
            if m2 {
                if m2_inner {
                    r = 30;
                    g = 30;
                    b = 34;
                } else {
                    r = 232;
                    g = 106;
                    b = 51;
                }
            }

            // Front primary monitor (bottom-left, warm bone #ECEAE4)
            let m1 = rounded_rect_sdf(fx + 0.5, fy + 0.5, 5.0, 11.0, 21.0, 24.0, 2.0) <= 0.0;
            let m1_inner = rounded_rect_sdf(fx + 0.5, fy + 0.5, 6.8, 12.8, 19.2, 22.2, 1.0) <= 0.0;
            if m1 {
                if m1_inner {
                    r = 20;
                    g = 20;
                    b = 22;
                } else {
                    r = 236;
                    g = 234;
                    b = 228;
                }
            }

            // Stand under front monitor
            if (10..=16).contains(&x) && (24..=26).contains(&y) {
                r = 155;
                g = 153;
                b = 146;
            }

            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = 255;
        }
    }

    (rgba, size as u32, size as u32)
}

fn rounded_rect_sdf(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32, radius: f32) -> f32 {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - radius;
    let hy = (y1 - y0) * 0.5 - radius;
    let dx = (px - cx).abs() - hx;
    let dy = (py - cy).abs() - hy;
    let outside = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt();
    let inside = dx.max(dy).min(0.0);
    outside + inside - radius
}

fn build_tray_icon() -> Result<Icon, String> {
    let (rgba, w, h) = generate_icon_rgba();
    Icon::from_rgba(rgba, w, h).map_err(|e| format!("Error al generar icono: {e}"))
}
