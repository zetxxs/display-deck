// SPDX-License-Identifier: GPL-3.0-or-later

use crate::i18n;
use crate::profile::{AppSettings, DisplayProfile};
use crate::ui::Palette;
use eframe::egui::Color32;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateFontW, CreatePen,
    CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint, FillRect, GetDC,
    GetDeviceCaps, GetMonitorInfoW, InvalidateRect, LineTo, MonitorFromPoint, MoveToEx, ReleaseDC,
    RoundRect, SelectObject, SetBkMode, SetTextColor, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS,
    DEFAULT_CHARSET, DEFAULT_PITCH, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE,
    DT_VCENTER, FF_SWISS, LOGPIXELSX, MONITORINFO, MONITOR_DEFAULTTONEAREST, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, PS_SOLID, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetClientRect, GetCursorPos,
    GetWindowLongPtrW, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, SetWindowLongPtrW, TranslateMessage, CS_DROPSHADOW, GWLP_USERDATA, HMENU,
    IDC_ARROW, IDC_HAND, MSG, WA_INACTIVE, WM_ACTIVATE, WM_CLOSE, WM_DESTROY, WM_KEYDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_PAINT, WM_SETCURSOR, WNDCLASSW, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP, WS_VISIBLE,
};

const WM_MOUSELEAVE: u32 = 0x02A3;

#[derive(Debug, Clone)]
pub enum FlyoutAction {
    ShowMain,
    ApplyProfile(String),
    EditProfileHotkey(String),
    TurnOff,
    Quit,
}

static ACTIVE_FLYOUT_HWND: AtomicUsize = AtomicUsize::new(0);
static CLASS_REG: Once = Once::new();

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn colorref(c: Color32) -> COLORREF {
    COLORREF((c.r() as u32) | ((c.g() as u32) << 8) | ((c.b() as u32) << 16))
}

#[derive(Clone)]
enum ItemKind {
    OpenButton { label: String },
    CloseButton,
    ProfileCard {
        name: String,
        counts: String,
        active: bool,
    },
    HotkeyPill {
        label: String,
        has_hotkey: bool,
    },
    TurnOffButton { label: String },
    QuitButton { label: String },
}

struct HitItem {
    rect: RECT,
    kind: ItemKind,
    action: Option<FlyoutAction>,
}

struct FlyoutWindowState {
    pal: Palette,
    scale: f32,
    header_title: String,
    profiles_title: String,
    no_profiles_text: String,
    empty_rect: Option<RECT>,
    divider_y: i32,
    items: Vec<HitItem>,
    hovered_idx: Option<usize>,
    tracking_mouse: bool,
    chosen_action: Option<FlyoutAction>,
}

fn sc(val: f32, scale: f32) -> i32 {
    (val * scale).round() as i32
}

pub fn toggle_tray_flyout<F>(
    profiles: Vec<DisplayProfile>,
    active_profile_id: Option<String>,
    settings: AppSettings,
    on_action: F,
) where
    F: FnOnce(FlyoutAction) + Send + 'static,
{
    let existing = ACTIVE_FLYOUT_HWND.load(Ordering::Acquire);
    if existing != 0 {
        unsafe {
            let _ = PostMessageW(HWND(existing as *mut _), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        return;
    }

    std::thread::spawn(move || {
        if let Some(action) = run_flyout_window(profiles, active_profile_id, settings) {
            on_action(action);
        }
    });
}

fn run_flyout_window(
    profiles: Vec<DisplayProfile>,
    active_profile_id: Option<String>,
    settings: AppSettings,
) -> Option<FlyoutAction> {
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let hmon = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            mi.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1040,
            }
        };

        let screen_dc = GetDC(HWND::default());
        let dpi = if !screen_dc.is_invalid() {
            let d = GetDeviceCaps(screen_dc, LOGPIXELSX);
            ReleaseDC(HWND::default(), screen_dc);
            d.max(96)
        } else {
            96
        };
        let scale = dpi as f32 / 96.0;

        let pal = Palette::from_settings(&settings);
        let lang = i18n::resolve_language(&settings.language);
        let s = i18n::tr(lang);

        let w_log = 308.0_f32;
        let pad = 12.0_f32;
        let inner_w = w_log - pad * 2.0;

        let mut items = Vec::new();
        let mut y = pad;

        // Header row: Brand on left, "Abrir DisplayDeck" + "×" (dismiss popup) on right
        let close_w = 24.0_f32;
        let open_w = 112.0_f32;
        let btn_h = 24.0_f32;
        items.push(HitItem {
            rect: RECT {
                left: sc(w_log - pad - close_w, scale),
                top: sc(y, scale),
                right: sc(w_log - pad, scale),
                bottom: sc(y + btn_h, scale),
            },
            kind: ItemKind::CloseButton,
            action: None,
        });
        items.push(HitItem {
            rect: RECT {
                left: sc(w_log - pad - close_w - 6.0 - open_w, scale),
                top: sc(y, scale),
                right: sc(w_log - pad - close_w - 6.0, scale),
                bottom: sc(y + btn_h, scale),
            },
            kind: ItemKind::OpenButton {
                label: s.tray_open.to_string(),
            },
            action: Some(FlyoutAction::ShowMain),
        });
        y += 34.0;

        // Profiles section label
        y += 20.0;

        let mut empty_rect = None;
        if profiles.is_empty() {
            empty_rect = Some(RECT {
                left: sc(pad, scale),
                top: sc(y, scale),
                right: sc(w_log - pad, scale),
                bottom: sc(y + 26.0, scale),
            });
            y += 30.0;
        } else {
            let pill_w = 98.0_f32;
            let pill_h = 24.0_f32;
            for prof in profiles.iter().take(6) {
                let card_h = 38.0_f32;
                let active = active_profile_id.as_deref() == Some(prof.id.as_str());
                items.push(HitItem {
                    rect: RECT {
                        left: sc(pad, scale),
                        top: sc(y, scale),
                        right: sc(w_log - pad, scale),
                        bottom: sc(y + card_h, scale),
                    },
                    kind: ItemKind::ProfileCard {
                        name: prof.name.clone(),
                        counts: format!("{}/{}", prof.active_monitor_count(), prof.total_monitor_count()),
                        active,
                    },
                    action: Some(FlyoutAction::ApplyProfile(prof.id.clone())),
                });

                let pill_top = y + (card_h - pill_h) * 0.5;
                let hk_label = prof
                    .hotkey
                    .as_ref()
                    .map(|h| h.display_label())
                    .unwrap_or_else(|| s.assign_hotkey.to_string());
                items.push(HitItem {
                    rect: RECT {
                        left: sc(w_log - pad - 8.0 - pill_w, scale),
                        top: sc(pill_top, scale),
                        right: sc(w_log - pad - 8.0, scale),
                        bottom: sc(pill_top + pill_h, scale),
                    },
                    kind: ItemKind::HotkeyPill {
                        label: hk_label,
                        has_hotkey: prof.hotkey.is_some(),
                    },
                    action: Some(FlyoutAction::EditProfileHotkey(prof.id.clone())),
                });
                y += card_h + 6.0;
            }
        }

        y += 4.0;
        let divider_y = sc(y, scale);
        y += 10.0;

        // Footer row: Turn off monitors + Quit app
        let gap = 8.0_f32;
        let quit_w = 88.0_f32;
        let off_w = inner_w - gap - quit_w;
        let foot_h = 30.0_f32;
        items.push(HitItem {
            rect: RECT {
                left: sc(pad, scale),
                top: sc(y, scale),
                right: sc(pad + off_w, scale),
                bottom: sc(y + foot_h, scale),
            },
            kind: ItemKind::TurnOffButton {
                label: s.tray_turn_off.to_string(),
            },
            action: Some(FlyoutAction::TurnOff),
        });
        items.push(HitItem {
            rect: RECT {
                left: sc(pad + off_w + gap, scale),
                top: sc(y, scale),
                right: sc(w_log - pad, scale),
                bottom: sc(y + foot_h, scale),
            },
            kind: ItemKind::QuitButton {
                label: s.tray_quit.to_string(),
            },
            action: Some(FlyoutAction::Quit),
        });
        y += foot_h + pad;

        let win_w = sc(w_log, scale);
        let win_h = sc(y, scale);

        let margin = sc(8.0, scale);
        let win_x = (pt.x - win_w / 2).clamp(
            work.left + margin,
            (work.right - win_w - margin).max(work.left + margin),
        );
        let win_y = (pt.y - win_h - sc(10.0, scale)).clamp(
            work.top + margin,
            (work.bottom - win_h - margin).max(work.top + margin),
        );

        let class_name = to_wide("DisplayDeckTrayFlyout");
        let hinstance = GetModuleHandleW(None).unwrap_or_default();

        CLASS_REG.call_once(|| {
            let wc = WNDCLASSW {
                style: CS_DROPSHADOW,
                lpfnWndProc: Some(flyout_wnd_proc),
                hInstance: hinstance.into(),
                hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&wc);
        });

        let mut state = Box::new(FlyoutWindowState {
            pal,
            scale,
            header_title: "DisplayDeck".to_string(),
            profiles_title: s.profiles_section.to_string(),
            no_profiles_text: s.tray_no_profiles.to_string(),
            empty_rect,
            divider_y,
            items,
            hovered_idx: None,
            tracking_mouse: false,
            chosen_action: None,
        });
        let state_ptr: *mut FlyoutWindowState = &mut *state;

        let title = to_wide("DisplayDeck Flyout");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_POPUP | WS_VISIBLE,
            win_x,
            win_y,
            win_w,
            win_h,
            HWND::default(),
            HMENU::default(),
            hinstance,
            None,
        )
        .unwrap_or_default();

        if hwnd.0.is_null() {
            return None;
        }

        ACTIVE_FLYOUT_HWND.store(hwnd.0 as usize, Ordering::Release);
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

        let corner = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const _,
            std::mem::size_of::<u32>() as u32,
        );

        let _ = SetForegroundWindow(hwnd);
        let _ = InvalidateRect(hwnd, None, false);

        let mut msg = MSG::default();
        while windows::Win32::UI::WindowsAndMessaging::GetMessageW(&mut msg, HWND::default(), 0, 0)
            .as_bool()
        {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        ACTIVE_FLYOUT_HWND.store(0, Ordering::Release);
        state.chosen_action.take()
    }
}

unsafe fn hit_test(state: &FlyoutWindowState, x: i32, y: i32) -> Option<usize> {
    state.items.iter().rposition(|it| {
        x >= it.rect.left && x < it.rect.right && y >= it.rect.top && y < it.rect.bottom
    })
}

unsafe extern "system" fn flyout_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut FlyoutWindowState;
    match msg {
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) as u32 == WA_INACTIVE {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            if wparam.0 == VK_ESCAPE.0 as usize {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            if !ptr.is_null() && (*ptr).hovered_idx.is_some() {
                if let Ok(cur) = LoadCursorW(None, IDC_HAND) {
                    windows::Win32::UI::WindowsAndMessaging::SetCursor(cur);
                    return LRESULT(1);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                if !state.tracking_mouse {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                    state.tracking_mouse = true;
                }
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let new_hover = hit_test(state, x, y);
                if new_hover != state.hovered_idx {
                    state.hovered_idx = new_hover;
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                state.tracking_mouse = false;
                if state.hovered_idx.take().is_some() {
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if !ptr.is_null() {
                let state = &mut *ptr;
                let x = (lparam.0 & 0xFFFF) as i16 as i32;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                if let Some(idx) = hit_test(state, x, y) {
                    state.chosen_action = state.items[idx].action.clone();
                }
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !ptr.is_null() {
                paint_flyout(hwnd, hdc, &*ptr);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn paint_flyout(
    hwnd: HWND,
    hdc: windows::Win32::Graphics::Gdi::HDC,
    state: &FlyoutWindowState,
) {
    let mut rc = RECT::default();
    let _ = GetClientRect(hwnd, &mut rc);
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    if w <= 0 || h <= 0 {
        return;
    }

    let mem_dc = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, w, h);
    let old_bmp = SelectObject(mem_dc, bmp);

    let pal = state.pal;
    let s = state.scale;

    let bg_brush = CreateSolidBrush(colorref(pal.bg_workspace));
    FillRect(mem_dc, &rc, bg_brush);
    let _ = DeleteObject(bg_brush);

    let border_pen = CreatePen(PS_SOLID, 1, colorref(pal.hairline));
    let null_brush = CreateSolidBrush(colorref(pal.bg_workspace));
    let old_pen = SelectObject(mem_dc, border_pen);
    let old_br = SelectObject(mem_dc, null_brush);
    let _ = windows::Win32::Graphics::Gdi::Rectangle(mem_dc, 0, 0, w, h);
    SelectObject(mem_dc, old_pen);
    SelectObject(mem_dc, old_br);
    let _ = DeleteObject(border_pen);
    let _ = DeleteObject(null_brush);

    let font_face = to_wide("Segoe UI");
    let make_font = |pt: f32, weight: i32| {
        CreateFontW(
            -sc(pt, s),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            CLEARTYPE_QUALITY.0 as u32,
            (DEFAULT_PITCH.0 | FF_SWISS.0) as u32,
            PCWSTR(font_face.as_ptr()),
        )
    };

    let f_title = make_font(12.5, 700);
    let f_bold = make_font(11.5, 600);
    let f_regular = make_font(11.0, 400);
    let f_small = make_font(10.0, 400);

    let _ = SetBkMode(mem_dc, windows::Win32::Graphics::Gdi::TRANSPARENT);

    // Draw mini dual-monitor brand mark in header
    let pad = sc(12.0, s);
    let icon_y = sc(16.0, s);
    let p_acc = CreatePen(PS_SOLID, 1, colorref(pal.accent));
    let b_chrome = CreateSolidBrush(colorref(pal.bg_chrome));
    let old_p = SelectObject(mem_dc, p_acc);
    let old_b = SelectObject(mem_dc, b_chrome);
    let _ = RoundRect(
        mem_dc,
        pad + sc(5.0, s),
        icon_y,
        pad + sc(16.0, s),
        icon_y + sc(9.0, s),
        sc(2.0, s),
        sc(2.0, s),
    );
    let p_fg = CreatePen(PS_SOLID, 1, colorref(pal.ink_primary));
    SelectObject(mem_dc, p_fg);
    let _ = RoundRect(
        mem_dc,
        pad,
        icon_y + sc(4.0, s),
        pad + sc(12.0, s),
        icon_y + sc(14.0, s),
        sc(2.0, s),
        sc(2.0, s),
    );
    SelectObject(mem_dc, old_p);
    SelectObject(mem_dc, old_b);
    let _ = DeleteObject(p_acc);
    let _ = DeleteObject(p_fg);
    let _ = DeleteObject(b_chrome);

    // Brand title
    let old_font = SelectObject(mem_dc, f_title);
    let _ = SetTextColor(mem_dc, colorref(pal.ink_primary));
    let mut title_rc = RECT {
        left: pad + sc(22.0, s),
        top: sc(10.0, s),
        right: sc(160.0, s),
        bottom: sc(38.0, s),
    };
    let mut title_w = to_wide(&state.header_title);
    let _ = DrawTextW(
        mem_dc,
        &mut title_w,
        &mut title_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    // Section title
    SelectObject(mem_dc, f_small);
    let _ = SetTextColor(mem_dc, colorref(pal.ink_secondary));
    let mut sec_rc = RECT {
        left: pad,
        top: sc(44.0, s),
        right: sc(180.0, s),
        bottom: sc(63.0, s),
    };
    let mut sec_w = to_wide(&state.profiles_title);
    let _ = DrawTextW(
        mem_dc,
        &mut sec_w,
        &mut sec_rc,
        DT_LEFT | DT_VCENTER | DT_SINGLELINE,
    );

    if let Some(mut erc) = state.empty_rect {
        SelectObject(mem_dc, f_regular);
        let _ = SetTextColor(mem_dc, colorref(pal.ink_muted));
        let mut ew = to_wide(&state.no_profiles_text);
        let _ = DrawTextW(
            mem_dc,
            &mut ew,
            &mut erc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    }

    // Divider
    let div_pen = CreatePen(PS_SOLID, 1, colorref(pal.hairline));
    let old_div_p = SelectObject(mem_dc, div_pen);
    let _ = MoveToEx(mem_dc, pad, state.divider_y, None);
    let _ = LineTo(mem_dc, w - pad, state.divider_y);
    SelectObject(mem_dc, old_div_p);
    let _ = DeleteObject(div_pen);

    // Draw hit items in insertion order (ProfileCard before HotkeyPill)
    for (idx, item) in state.items.iter().enumerate() {
        let hovered = state.hovered_idx == Some(idx);
        let r = item.rect;
        match &item.kind {
            ItemKind::OpenButton { label } => {
                let bg = if hovered { pal.bg_hover } else { pal.bg_chrome };
                let brd = if hovered { pal.accent } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(6.0, s));
                SelectObject(mem_dc, f_regular);
                let _ = SetTextColor(mem_dc, colorref(pal.ink_primary));
                let mut tr = r;
                let mut tw = to_wide(label);
                let _ = DrawTextW(
                    mem_dc,
                    &mut tw,
                    &mut tr,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }
            ItemKind::CloseButton => {
                let bg = if hovered { pal.bg_hover } else { pal.bg_chrome };
                let brd = if hovered { pal.accent } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(6.0, s));

                // Geometrically centered X
                let cx = (r.left + r.right) / 2;
                let cy = (r.top + r.bottom) / 2;
                let arm = sc(3.5, s).max(3);
                let x_color = if hovered { pal.ink_primary } else { pal.ink_secondary };
                let x_pen = CreatePen(PS_SOLID, sc(1.4, s).max(1), colorref(x_color));
                let old_xp = SelectObject(mem_dc, x_pen);
                let _ = MoveToEx(mem_dc, cx - arm, cy - arm, None);
                let _ = LineTo(mem_dc, cx + arm + 1, cy + arm + 1);
                let _ = MoveToEx(mem_dc, cx + arm, cy - arm, None);
                let _ = LineTo(mem_dc, cx - arm - 1, cy + arm + 1);
                SelectObject(mem_dc, old_xp);
                let _ = DeleteObject(x_pen);
            }
            ItemKind::ProfileCard {
                name,
                counts,
                active,
            } => {
                let bg = if hovered { pal.bg_hover } else { pal.bg_chrome };
                let brd = if *active || hovered { pal.accent } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(7.0, s));

                // Status dot
                let dot_c = if *active { pal.accent } else { pal.ink_muted };
                let dot_p = CreatePen(PS_SOLID, 1, colorref(dot_c));
                let dot_b = CreateSolidBrush(colorref(dot_c));
                let old_dp = SelectObject(mem_dc, dot_p);
                let old_db = SelectObject(mem_dc, dot_b);
                let cx = r.left + sc(13.0, s);
                let cy = (r.top + r.bottom) / 2;
                let rad = sc(3.2, s);
                let _ = Ellipse(mem_dc, cx - rad, cy - rad, cx + rad, cy + rad);
                SelectObject(mem_dc, old_dp);
                SelectObject(mem_dc, old_db);
                let _ = DeleteObject(dot_p);
                let _ = DeleteObject(dot_b);

                // Profile name + monitor counts
                SelectObject(mem_dc, f_bold);
                let _ = SetTextColor(mem_dc, colorref(pal.ink_primary));
                let mut name_rc = RECT {
                    left: r.left + sc(23.0, s),
                    top: r.top,
                    right: r.right - sc(144.0, s),
                    bottom: r.bottom,
                };
                let mut name_w = to_wide(name);
                let _ = DrawTextW(
                    mem_dc,
                    &mut name_w,
                    &mut name_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );

                SelectObject(mem_dc, f_small);
                let _ = SetTextColor(mem_dc, colorref(pal.ink_muted));
                let mut cnt_rc = RECT {
                    left: r.right - sc(140.0, s),
                    top: r.top,
                    right: r.right - sc(112.0, s),
                    bottom: r.bottom,
                };
                let mut cnt_w = to_wide(counts);
                let _ = DrawTextW(
                    mem_dc,
                    &mut cnt_w,
                    &mut cnt_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
            }
            ItemKind::HotkeyPill { label, has_hotkey } => {
                let bg = if hovered { pal.bg_hover } else { pal.bg_elevated };
                let brd = if hovered || *has_hotkey { pal.accent } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(5.0, s));
                SelectObject(mem_dc, f_small);
                let _ = SetTextColor(
                    mem_dc,
                    colorref(if *has_hotkey { pal.accent } else { pal.ink_secondary }),
                );
                let mut tr = RECT {
                    left: r.left + sc(6.0, s),
                    top: r.top,
                    right: r.right - sc(6.0, s),
                    bottom: r.bottom,
                };
                let mut tw = to_wide(label);
                let _ = DrawTextW(
                    mem_dc,
                    &mut tw,
                    &mut tr,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
            ItemKind::TurnOffButton { label } => {
                let bg = if hovered { pal.bg_hover } else { pal.bg_chrome };
                let brd = if hovered { pal.accent } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(6.0, s));
                SelectObject(mem_dc, f_regular);
                let _ = SetTextColor(mem_dc, colorref(pal.ink_primary));
                let mut tr = r;
                let mut tw = to_wide(label);
                let _ = DrawTextW(
                    mem_dc,
                    &mut tw,
                    &mut tr,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
            ItemKind::QuitButton { label } => {
                let bg = if hovered { pal.danger } else { pal.bg_chrome };
                let brd = if hovered { pal.danger } else { pal.hairline };
                draw_rounded_box(mem_dc, r, bg, brd, sc(6.0, s));
                SelectObject(mem_dc, f_regular);
                let _ = SetTextColor(
                    mem_dc,
                    colorref(if hovered { Color32::WHITE } else { pal.ink_secondary }),
                );
                let mut tr = r;
                let mut tw = to_wide(label);
                let _ = DrawTextW(
                    mem_dc,
                    &mut tw,
                    &mut tr,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
                );
            }
        }
    }

    let _ = BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);

    SelectObject(mem_dc, old_font);
    let _ = DeleteObject(f_title);
    let _ = DeleteObject(f_bold);
    let _ = DeleteObject(f_regular);
    let _ = DeleteObject(f_small);
    SelectObject(mem_dc, old_bmp);
    let _ = DeleteObject(bmp);
    let _ = DeleteDC(mem_dc);
}

unsafe fn draw_rounded_box(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    r: RECT,
    fill: Color32,
    stroke: Color32,
    radius: i32,
) {
    let pen = CreatePen(PS_SOLID, 1, colorref(stroke));
    let brush = CreateSolidBrush(colorref(fill));
    let old_p = SelectObject(hdc, pen);
    let old_b = SelectObject(hdc, brush);
    let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(hdc, old_p);
    SelectObject(hdc, old_b);
    let _ = DeleteObject(pen);
    let _ = DeleteObject(brush);
}
