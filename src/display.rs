// SPDX-License-Identifier: GPL-3.0-or-later

use crate::profile::{
    AdapterMapping, DisplayProfile, LuidData, ModeInfoData, ModePayload, MonitorSummary,
    PathInfoData, PathSourceData, PathTargetData, PointLData, RationalData, RectLData,
    Region2DData,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::core::PCWSTR;
use windows::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes,
    QueryDisplayConfig, SetDisplayConfig, DISPLAYCONFIG_2DREGION, DISPLAYCONFIG_ADAPTER_NAME,
    DISPLAYCONFIG_DESKTOP_IMAGE_INFO, DISPLAYCONFIG_DEVICE_INFO_GET_ADAPTER_NAME,
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_TYPE, DISPLAYCONFIG_MODE_INFO,
    DISPLAYCONFIG_MODE_INFO_0, DISPLAYCONFIG_MODE_INFO_TYPE,
    DISPLAYCONFIG_MODE_INFO_TYPE_DESKTOP_IMAGE, DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE,
    DISPLAYCONFIG_MODE_INFO_TYPE_TARGET, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_PATH_SOURCE_INFO,
    DISPLAYCONFIG_PATH_SOURCE_INFO_0, DISPLAYCONFIG_PATH_TARGET_INFO,
    DISPLAYCONFIG_PATH_TARGET_INFO_0, DISPLAYCONFIG_PIXELFORMAT, DISPLAYCONFIG_RATIONAL,
    DISPLAYCONFIG_ROTATION, DISPLAYCONFIG_ROTATION_IDENTITY, DISPLAYCONFIG_ROTATION_ROTATE180,
    DISPLAYCONFIG_ROTATION_ROTATE270, DISPLAYCONFIG_ROTATION_ROTATE90, DISPLAYCONFIG_SCALING,
    DISPLAYCONFIG_SCALING_PREFERRED, DISPLAYCONFIG_SCANLINE_ORDERING,
    DISPLAYCONFIG_SCANLINE_ORDERING_UNSPECIFIED, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
    DISPLAYCONFIG_SOURCE_MODE, DISPLAYCONFIG_TARGET_DEVICE_NAME, DISPLAYCONFIG_TARGET_MODE,
    DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY, DISPLAYCONFIG_VIDEO_SIGNAL_INFO, QDC_ALL_PATHS,
    QDC_ONLY_ACTIVE_PATHS, QUERY_DISPLAY_CONFIG_FLAGS, SDC_ALLOW_CHANGES, SDC_APPLY,
    SDC_NO_OPTIMIZATION, SDC_SAVE_TO_DATABASE, SDC_TOPOLOGY_CLONE,
    SDC_USE_SUPPLIED_DISPLAY_CONFIG,
};
use windows::Win32::Foundation::{
    ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, HWND, LPARAM, LRESULT, LUID, POINTL, RECT, RECTL,
    WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    SelectObject, SetBkMode, SetTextColor, EnumDisplaySettingsW, DEVMODEW, DT_CENTER, DT_SINGLELINE,
    DT_VCENTER, ENUM_DISPLAY_SETTINGS_MODE, HBRUSH, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    PostQuitMessage, RegisterClassW, SendMessageW, SetTimer, ShowWindow, TranslateMessage,
    HWND_BROADCAST, HWND_TOPMOST, MSG, SC_MONITORPOWER, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SW_SHOWNOACTIVATE, WM_CREATE, WM_DESTROY, WM_DISPLAYCHANGE, WM_PAINT, WM_SYSCOMMAND, WM_TIMER,
    WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const DISPLAYCONFIG_PATH_ACTIVE: u32 = 0x0000_0001;
const DISPLAYCONFIG_PATH_MODE_IDX_INVALID: u32 = 0xFFFF_FFFF;
const DPI_STEPS: &[u32] = &[100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 450, 500];

#[repr(C)]
struct DisplayConfigSourceDpiScaleGet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    min_scale_rel: i32,
    cur_scale_rel: i32,
    max_scale_rel: i32,
}

#[repr(C)]
struct DisplayConfigSourceDpiScaleSet {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    scale_rel: i32,
}

fn get_source_dpi_percent(adapter_id: LUID, source_id: u32) -> u32 {
    unsafe {
        let mut req = DisplayConfigSourceDpiScaleGet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(-3),
                size: std::mem::size_of::<DisplayConfigSourceDpiScaleGet>() as u32,
                adapterId: adapter_id,
                id: source_id,
            },
            min_scale_rel: 0,
            cur_scale_rel: 0,
            max_scale_rel: 0,
        };
        if DisplayConfigGetDeviceInfo(&mut req.header) == ERROR_SUCCESS.0 as i32 {
            let idx = (req.cur_scale_rel - req.min_scale_rel).clamp(0, (DPI_STEPS.len() - 1) as i32);
            return DPI_STEPS[idx as usize];
        }
    }
    100
}

fn set_source_dpi_percent(adapter_id: LUID, source_id: u32, percent: u32) {
    if percent == 0 {
        return;
    }
    let Some(target_idx) = DPI_STEPS.iter().position(|&p| p == percent) else {
        return;
    };
    unsafe {
        let mut get_req = DisplayConfigSourceDpiScaleGet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(-3),
                size: std::mem::size_of::<DisplayConfigSourceDpiScaleGet>() as u32,
                adapterId: adapter_id,
                id: source_id,
            },
            min_scale_rel: 0,
            cur_scale_rel: 0,
            max_scale_rel: 0,
        };
        if DisplayConfigGetDeviceInfo(&mut get_req.header) != ERROR_SUCCESS.0 as i32 {
            return;
        }
        let desired_rel = (target_idx as i32 + get_req.min_scale_rel)
            .clamp(get_req.min_scale_rel, get_req.max_scale_rel);
        if desired_rel == get_req.cur_scale_rel {
            return;
        }
        let set_req = DisplayConfigSourceDpiScaleSet {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_TYPE(-4),
                size: std::mem::size_of::<DisplayConfigSourceDpiScaleSet>() as u32,
                adapterId: adapter_id,
                id: source_id,
            },
            scale_rel: desired_rel,
        };
        let _ = DisplayConfigSetDeviceInfo(&set_req.header);
    }
}

#[derive(Debug, Clone)]
pub struct CapturedDisplayConfig {
    pub monitors: Vec<MonitorSummary>,
    pub adapters: Vec<AdapterMapping>,
    pub paths: Vec<PathInfoData>,
    pub modes: Vec<ModeInfoData>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolutionModes {
    pub width: u32,
    pub height: u32,
    pub refresh_rates: Vec<u32>,
}

fn luid_key(luid: LUID) -> (u32, i32) {
    (luid.LowPart, luid.HighPart)
}

fn to_luid_data(luid: LUID) -> LuidData {
    LuidData {
        low_part: luid.LowPart,
        high_part: luid.HighPart,
    }
}

fn from_luid_data(data: &LuidData) -> LUID {
    LUID {
        LowPart: data.low_part,
        HighPart: data.high_part,
    }
}

fn wide_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

fn query_raw_ccd() -> Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>), String> {
    query_ccd_with_flags(QDC_ALL_PATHS)
}

fn query_active_ccd() -> Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>), String> {
    query_ccd_with_flags(QDC_ONLY_ACTIVE_PATHS)
}

fn query_ccd_with_flags(
    flags: QUERY_DISPLAY_CONFIG_FLAGS,
) -> Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>), String> {
    unsafe {
        for _ in 0..5 {
            let mut num_paths = 0u32;
            let mut num_modes = 0u32;
            let err = GetDisplayConfigBufferSizes(flags, &mut num_paths, &mut num_modes);
            if err != ERROR_SUCCESS {
                return Err(format!(
                    "GetDisplayConfigBufferSizes falló (código {})",
                    err.0
                ));
            }

            let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); num_paths as usize];
            let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); num_modes as usize];

            let q_err = QueryDisplayConfig(
                flags,
                &mut num_paths,
                paths.as_mut_ptr(),
                &mut num_modes,
                modes.as_mut_ptr(),
                None,
            );

            if q_err == ERROR_INSUFFICIENT_BUFFER {
                continue;
            }
            if q_err != ERROR_SUCCESS {
                return Err(format!("QueryDisplayConfig falló (código {})", q_err.0));
            }

            paths.truncate(num_paths as usize);
            modes.truncate(num_modes as usize);
            return Ok((paths, modes));
        }
    }
    Err("QueryDisplayConfig excedió los reintentos por cambio de topología".to_string())
}

fn get_adapter_device_path(adapter_id: LUID) -> Option<String> {
    unsafe {
        let mut info = DISPLAYCONFIG_ADAPTER_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADAPTER_NAME,
                size: std::mem::size_of::<DISPLAYCONFIG_ADAPTER_NAME>() as u32,
                adapterId: adapter_id,
                id: 0,
            },
            adapterDevicePath: [0; 128],
        };
        let status = DisplayConfigGetDeviceInfo(&mut info.header);
        if status == ERROR_SUCCESS.0 as i32 {
            let path = wide_buf_to_string(&info.adapterDevicePath);
            if !path.is_empty() {
                return Some(path);
            }
        }
    }
    None
}

fn get_source_gdi_name(adapter_id: LUID, source_id: u32) -> String {
    unsafe {
        let mut info = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                adapterId: adapter_id,
                id: source_id,
            },
            viewGdiDeviceName: [0; 32],
        };
        let status = DisplayConfigGetDeviceInfo(&mut info.header);
        if status == ERROR_SUCCESS.0 as i32 {
            return wide_buf_to_string(&info.viewGdiDeviceName);
        }
    }
    String::new()
}

fn get_target_device_info(adapter_id: LUID, target_id: u32) -> (String, String) {
    unsafe {
        let mut info = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                size: std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
                adapterId: adapter_id,
                id: target_id,
            },
            ..Default::default()
        };
        let status = DisplayConfigGetDeviceInfo(&mut info.header);
        if status == ERROR_SUCCESS.0 as i32 {
            let friendly = wide_buf_to_string(&info.monitorFriendlyDeviceName);
            let dev_path = wide_buf_to_string(&info.monitorDevicePath);
            let name = if friendly.is_empty() {
                format!("Monitor #{}", target_id)
            } else {
                friendly
            };
            return (name, dev_path);
        }
    }
    (format!("Monitor #{}", target_id), String::new())
}

fn rotation_to_deg(rot: DISPLAYCONFIG_ROTATION) -> u32 {
    if rot == DISPLAYCONFIG_ROTATION_ROTATE90 {
        90
    } else if rot == DISPLAYCONFIG_ROTATION_ROTATE180 {
        180
    } else if rot == DISPLAYCONFIG_ROTATION_ROTATE270 {
        270
    } else {
        0
    }
}

fn deg_to_rotation(deg: u32) -> DISPLAYCONFIG_ROTATION {
    match deg {
        90 => DISPLAYCONFIG_ROTATION_ROTATE90,
        180 => DISPLAYCONFIG_ROTATION_ROTATE180,
        270 => DISPLAYCONFIG_ROTATION_ROTATE270,
        _ => DISPLAYCONFIG_ROTATION_IDENTITY,
    }
}

pub fn query_available_modes(gdi_device_name: &str) -> Vec<ResolutionModes> {
    if gdi_device_name.is_empty() {
        return Vec::new();
    }
    let wide_name: Vec<u16> = OsStr::new(gdi_device_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut map: BTreeMap<(u32, u32), BTreeSet<u32>> = BTreeMap::new();
    let mut mode_idx = 0u32;

    unsafe {
        loop {
            let mut dm = DEVMODEW {
                dmSize: std::mem::size_of::<DEVMODEW>() as u16,
                ..Default::default()
            };
            if !EnumDisplaySettingsW(
                PCWSTR(wide_name.as_ptr()),
                ENUM_DISPLAY_SETTINGS_MODE(mode_idx),
                &mut dm,
            )
            .as_bool()
            {
                break;
            }
            if dm.dmPelsWidth >= 640 && dm.dmPelsHeight >= 480 && dm.dmDisplayFrequency > 0 {
                map.entry((dm.dmPelsWidth, dm.dmPelsHeight))
                    .or_default()
                    .insert(dm.dmDisplayFrequency);
            }
            mode_idx += 1;
            if mode_idx > 2048 {
                break;
            }
        }
    }

    let mut out: Vec<ResolutionModes> = map
        .into_iter()
        .map(|((w, h), rates)| ResolutionModes {
            width: w,
            height: h,
            refresh_rates: rates.into_iter().rev().collect(),
        })
        .collect();
    out.sort_by(|a, b| {
        (b.width * b.height)
            .cmp(&(a.width * a.height))
            .then_with(|| b.width.cmp(&a.width))
    });
    out
}

pub fn capture_current_config() -> Result<CapturedDisplayConfig, String> {
    let (raw_paths, raw_modes) = query_raw_ccd()?;

    let mut adapter_paths_map: HashMap<(u32, i32), String> = HashMap::new();
    let mut adapters = Vec::new();
    for path in &raw_paths {
        for luid in [path.sourceInfo.adapterId, path.targetInfo.adapterId] {
            let key = luid_key(luid);
            if let std::collections::hash_map::Entry::Vacant(e) = adapter_paths_map.entry(key) {
                if let Some(dev_path) = get_adapter_device_path(luid) {
                    e.insert(dev_path.clone());
                    adapters.push(AdapterMapping {
                        luid: to_luid_data(luid),
                        adapter_device_path: dev_path,
                    });
                }
            }
        }
    }

    let mut seen_targets: HashSet<((u32, i32), u32)> = HashSet::new();
    let mut monitors = Vec::new();

    // Pass 1: active paths
    for path in &raw_paths {
        let is_active = (path.flags & DISPLAYCONFIG_PATH_ACTIVE) != 0;
        if !is_active {
            continue;
        }
        let target_key = (luid_key(path.targetInfo.adapterId), path.targetInfo.id);
        if !seen_targets.insert(target_key) {
            continue;
        }

        let (friendly_name, device_path) =
            get_target_device_info(path.targetInfo.adapterId, path.targetInfo.id);
        let gdi_device_name =
            get_source_gdi_name(path.sourceInfo.adapterId, path.sourceInfo.id);
        let adapter_path = adapter_paths_map
            .get(&luid_key(path.targetInfo.adapterId))
            .cloned()
            .unwrap_or_default();

        let src_mode_idx = unsafe { path.sourceInfo.Anonymous.modeInfoIdx } as usize;
        let (x, y, width, height) = if let Some(mode) = raw_modes.get(src_mode_idx) {
            if mode.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE {
                let sm = unsafe { mode.Anonymous.sourceMode };
                (sm.position.x, sm.position.y, sm.width, sm.height)
            } else {
                (0, 0, 0, 0)
            }
        } else {
            (0, 0, 0, 0)
        };

        let num = path.targetInfo.refreshRate.Numerator as f64;
        let den = path.targetInfo.refreshRate.Denominator as f64;
        let refresh_hz = if den > 0.0 { num / den } else { 0.0 };
        let rotation_deg = rotation_to_deg(path.targetInfo.rotation);
        let dpi_scale_percent = get_source_dpi_percent(path.sourceInfo.adapterId, path.sourceInfo.id);

        monitors.push(MonitorSummary {
            index: monitors.len() + 1,
            friendly_name,
            device_path,
            adapter_path,
            source_id: path.sourceInfo.id,
            target_id: path.targetInfo.id,
            gdi_device_name,
            active: true,
            is_primary: x == 0 && y == 0 && width > 0,
            x,
            y,
            width,
            height,
            refresh_hz,
            rotation_deg,
            dpi_scale_percent,
        });
    }

    // Pass 2: inactive but physically connected targets
    for path in &raw_paths {
        let is_active = (path.flags & DISPLAYCONFIG_PATH_ACTIVE) != 0;
        let target_available = path.targetInfo.targetAvailable.as_bool();
        if is_active || !target_available {
            continue;
        }
        let target_key = (luid_key(path.targetInfo.adapterId), path.targetInfo.id);
        if !seen_targets.insert(target_key) {
            continue;
        }

        let (friendly_name, device_path) =
            get_target_device_info(path.targetInfo.adapterId, path.targetInfo.id);
        let gdi_device_name =
            get_source_gdi_name(path.sourceInfo.adapterId, path.sourceInfo.id);
        let adapter_path = adapter_paths_map
            .get(&luid_key(path.targetInfo.adapterId))
            .cloned()
            .unwrap_or_default();

        monitors.push(MonitorSummary {
            index: monitors.len() + 1,
            friendly_name,
            device_path,
            adapter_path,
            source_id: path.sourceInfo.id,
            target_id: path.targetInfo.id,
            gdi_device_name,
            active: false,
            is_primary: false,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            refresh_hz: 60.0,
            rotation_deg: 0,
            dpi_scale_percent: 100,
        });
    }

    let paths = raw_paths.iter().map(serialize_path).collect();
    let modes = raw_modes.iter().filter_map(serialize_mode).collect();

    Ok(CapturedDisplayConfig {
        monitors,
        adapters,
        paths,
        modes,
    })
}

pub fn merge_live_monitors_as_disabled(
    profile_monitors: &[MonitorSummary],
    live_monitors: &[MonitorSummary],
) -> Vec<MonitorSummary> {
    let mut merged = profile_monitors.to_vec();
    for live in live_monitors {
        let already_present = merged.iter().any(|m| {
            (m.adapter_path == live.adapter_path && m.target_id == live.target_id)
                || (!live.device_path.is_empty() && m.device_path == live.device_path)
        });
        if !already_present {
            let mut extra = live.clone();
            extra.index = merged.len() + 1;
            extra.active = false;
            extra.is_primary = false;
            merged.push(extra);
        }
    }
    merged
}

pub fn normalize_monitor_positions(monitors: &mut [MonitorSummary]) {
    let primary_idx = monitors
        .iter()
        .position(|m| m.active && m.is_primary)
        .or_else(|| monitors.iter().position(|m| m.active));

    let Some(p_idx) = primary_idx else {
        return;
    };

    for (i, m) in monitors.iter_mut().enumerate() {
        m.is_primary = i == p_idx && m.active;
    }

    let dx = monitors[p_idx].x;
    let dy = monitors[p_idx].y;
    for m in monitors.iter_mut() {
        if m.active {
            m.x -= dx;
            m.y -= dy;
        }
    }
}

pub fn snap_monitor_position(
    monitors: &[MonitorSummary],
    dragged_idx: usize,
    raw_x: i32,
    raw_y: i32,
) -> (i32, i32) {
    const SNAP_DIST: i32 = 48;
    let Some(dragged) = monitors.get(dragged_idx) else {
        return (raw_x, raw_y);
    };
    let dw = dragged.width as i32;
    let dh = dragged.height as i32;

    let mut best_x = raw_x;
    let mut best_dx = SNAP_DIST + 1;
    let mut best_y = raw_y;
    let mut best_dy = SNAP_DIST + 1;

    for (i, other) in monitors.iter().enumerate() {
        if i == dragged_idx || !other.active || other.width == 0 {
            continue;
        }
        let ow = other.width as i32;
        let oh = other.height as i32;

        let x_candidates = [other.x + ow, other.x - dw, other.x, other.x + ow - dw];
        for cand in x_candidates {
            let d = (raw_x - cand).abs();
            if d < best_dx {
                best_dx = d;
                best_x = cand;
            }
        }

        let y_candidates = [other.y + oh, other.y - dh, other.y, other.y + oh - dh];
        for cand in y_candidates {
            let d = (raw_y - cand).abs();
            if d < best_dy {
                best_dy = d;
                best_y = cand;
            }
        }
    }

    (best_x, best_y)
}

pub fn apply_monitor_edits(
    base_paths: &[PathInfoData],
    _base_modes: &[ModeInfoData],
    base_adapters: &[AdapterMapping],
    edited_monitors: &[MonitorSummary],
) -> Result<(), String> {
    if !edited_monitors.iter().any(|m| m.active) {
        return Err("Debe quedar al menos un monitor activo".to_string());
    }
    if base_paths.is_empty() {
        return Err("No hay rutas base de pantalla disponibles".to_string());
    }

    let mut normalized = edited_monitors.to_vec();
    normalize_monitor_positions(&mut normalized);

    let current = capture_current_config()?;
    let live_by_path: HashMap<&str, LUID> = current
        .adapters
        .iter()
        .map(|a| (a.adapter_device_path.as_str(), from_luid_data(&a.luid)))
        .collect();

    let desired_active_keys: HashSet<(String, u32)> = normalized
        .iter()
        .filter(|m| m.active)
        .map(|m| (m.adapter_path.clone(), m.target_id))
        .collect();
    let live_active_keys: HashSet<(String, u32)> = current
        .monitors
        .iter()
        .filter(|m| m.active)
        .map(|m| (m.adapter_path.clone(), m.target_id))
        .collect();

    let mut monitor_by_key: HashMap<(String, u32), &MonitorSummary> = HashMap::new();
    for m in &normalized {
        if m.active {
            monitor_by_key.insert((m.adapter_path.clone(), m.target_id), m);
        }
    }

    // Step 1: Topology switch when the set of active monitors changed
    if desired_active_keys != live_active_keys {
        let mut remap: HashMap<(u32, i32), LUID> = HashMap::new();
        let mut saved_luid_to_path: HashMap<(u32, i32), String> = HashMap::new();
        for saved in base_adapters {
            saved_luid_to_path.insert(
                (saved.luid.low_part, saved.luid.high_part),
                saved.adapter_device_path.clone(),
            );
            if let Some(&live_luid) = live_by_path.get(saved.adapter_device_path.as_str()) {
                remap.insert((saved.luid.low_part, saved.luid.high_part), live_luid);
            }
        }

        let paths: Vec<DISPLAYCONFIG_PATH_INFO> = base_paths
            .iter()
            .map(|p| deserialize_path(p, &remap))
            .collect();

        let mut active_sources_per_adapter: HashMap<(u32, i32), HashSet<u32>> = HashMap::new();
        let mut active_targets_done: HashSet<(String, u32)> = HashSet::new();
        let mut topo_paths: Vec<DISPLAYCONFIG_PATH_INFO> = Vec::new();

        for (idx, orig_path) in paths.iter().enumerate() {
            if (orig_path.flags & DISPLAYCONFIG_PATH_ACTIVE) == 0 {
                continue;
            }
            let orig_luid = (
                base_paths[idx].target_info.adapter_id.low_part,
                base_paths[idx].target_info.adapter_id.high_part,
            );
            let adapter_path = saved_luid_to_path
                .get(&orig_luid)
                .cloned()
                .unwrap_or_default();
            let target_key = (adapter_path, orig_path.targetInfo.id);

            let Some(mon) = monitor_by_key.get(&target_key) else {
                continue;
            };
            if active_targets_done.contains(&target_key) {
                continue;
            }

            active_targets_done.insert(target_key);
            active_sources_per_adapter
                .entry(luid_key(orig_path.sourceInfo.adapterId))
                .or_default()
                .insert(orig_path.sourceInfo.id);

            let mut path = *orig_path;
            prepare_topology_path(&mut path, mon);
            topo_paths.push(path);
        }

        for mon in normalized.iter().filter(|m| m.active) {
            let key = (mon.adapter_path.clone(), mon.target_id);
            if active_targets_done.contains(&key) {
                continue;
            }
            for (idx, orig_path) in paths.iter().enumerate() {
                if !orig_path.targetInfo.targetAvailable.as_bool() {
                    continue;
                }
                let orig_luid = (
                    base_paths[idx].target_info.adapter_id.low_part,
                    base_paths[idx].target_info.adapter_id.high_part,
                );
                let adapter_path = saved_luid_to_path
                    .get(&orig_luid)
                    .cloned()
                    .unwrap_or_default();
                if adapter_path != mon.adapter_path || orig_path.targetInfo.id != mon.target_id {
                    continue;
                }
                let used_sources = active_sources_per_adapter
                    .entry(luid_key(orig_path.sourceInfo.adapterId))
                    .or_default();
                if used_sources.contains(&orig_path.sourceInfo.id) {
                    continue;
                }

                used_sources.insert(orig_path.sourceInfo.id);
                active_targets_done.insert(key);
                let mut path = *orig_path;
                prepare_topology_path(&mut path, mon);
                topo_paths.push(path);
                break;
            }
        }

        if topo_paths.is_empty() {
            return Err("Debe quedar al menos un monitor activo".to_string());
        }

        apply_topology_paths(&mut topo_paths)?;
    }

    // Step 2: Update exact geometry, resolution, rotation, and refresh rate on active paths
    let (mut active_paths, mut active_modes) = query_active_ccd()?;
    let mut adapter_path_by_luid: HashMap<(u32, i32), String> = HashMap::new();
    for path in &active_paths {
        let k = luid_key(path.targetInfo.adapterId);
        if let std::collections::hash_map::Entry::Vacant(e) = adapter_path_by_luid.entry(k) {
            if let Some(p) = get_adapter_device_path(path.targetInfo.adapterId) {
                e.insert(p);
            }
        }
    }

    let mut needs_apply = false;
    for path in active_paths.iter_mut() {
        let Some(adapter_path) = adapter_path_by_luid.get(&luid_key(path.targetInfo.adapterId))
        else {
            continue;
        };
        let key = (adapter_path.clone(), path.targetInfo.id);
        let Some(mon) = monitor_by_key.get(&key) else {
            continue;
        };

        let w = mon.width.max(640);
        let h = mon.height.max(480);
        let src_idx = unsafe { path.sourceInfo.Anonymous.modeInfoIdx } as usize;
        if let Some(mode) = active_modes.get_mut(src_idx) {
            if mode.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE {
                let sm = unsafe { &mut mode.Anonymous.sourceMode };
                if sm.width != w
                    || sm.height != h
                    || sm.position.x != mon.x
                    || sm.position.y != mon.y
                {
                    sm.width = w;
                    sm.height = h;
                    sm.position = POINTL { x: mon.x, y: mon.y };
                    needs_apply = true;
                }
            }
        }

        let desired_rot = deg_to_rotation(mon.rotation_deg);
        if path.targetInfo.rotation != desired_rot {
            path.targetInfo.rotation = desired_rot;
            needs_apply = true;
        }

        if mon.refresh_hz > 0.0 {
            let orig_num = path.targetInfo.refreshRate.Numerator as f64;
            let orig_den = path.targetInfo.refreshRate.Denominator as f64;
            let orig_hz = if orig_den > 0.0 {
                (orig_num / orig_den).round() as u32
            } else {
                0
            };
            let desired_hz = mon.refresh_hz.round() as u32;
            if orig_hz != desired_hz {
                path.targetInfo.refreshRate = DISPLAYCONFIG_RATIONAL {
                    Numerator: desired_hz.saturating_mul(1000),
                    Denominator: 1000,
                };
                path.targetInfo.Anonymous.modeInfoIdx = DISPLAYCONFIG_PATH_MODE_IDX_INVALID;
                needs_apply = true;
            }
        }
    }

    if needs_apply {
        apply_raw_ccd(&mut active_paths, &mut active_modes)?;
    }

    // Step 3: DPI scaling
    for m in normalized.iter().filter(|m| m.active && m.dpi_scale_percent > 0) {
        if let Some(&live_luid) = live_by_path.get(m.adapter_path.as_str()) {
            if let Some(p) = active_paths.iter().find(|p| {
                luid_key(p.targetInfo.adapterId) == luid_key(live_luid)
                    && p.targetInfo.id == m.target_id
            }) {
                set_source_dpi_percent(p.sourceInfo.adapterId, p.sourceInfo.id, m.dpi_scale_percent);
            }
        }
    }

    Ok(())
}

fn prepare_topology_path(path: &mut DISPLAYCONFIG_PATH_INFO, mon: &MonitorSummary) {
    path.flags = DISPLAYCONFIG_PATH_ACTIVE;
    path.sourceInfo.Anonymous.modeInfoIdx = DISPLAYCONFIG_PATH_MODE_IDX_INVALID;
    path.targetInfo.Anonymous.modeInfoIdx = DISPLAYCONFIG_PATH_MODE_IDX_INVALID;
    path.targetInfo.rotation = deg_to_rotation(mon.rotation_deg);
    path.targetInfo.scaling = DISPLAYCONFIG_SCALING_PREFERRED;
    path.targetInfo.refreshRate = DISPLAYCONFIG_RATIONAL {
        Numerator: 0,
        Denominator: 0,
    };
    path.targetInfo.scanLineOrdering = DISPLAYCONFIG_SCANLINE_ORDERING_UNSPECIFIED;
}

fn apply_topology_paths(paths: &mut [DISPLAYCONFIG_PATH_INFO]) -> Result<(), String> {
    unsafe {
        let primary_flags =
            SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES | SDC_SAVE_TO_DATABASE;
        let res = SetDisplayConfig(Some(paths), None, primary_flags);
        if res == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        let fallback_flags =
            SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES | SDC_NO_OPTIMIZATION;
        let res2 = SetDisplayConfig(Some(paths), None, fallback_flags);
        if res2 == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        let msg = format!(
            "Windows rechazó el cambio de topología (código {res}, reintento {res2})"
        );
        crate::logger::error(&msg);
        Err(msg)
    }
}

fn apply_raw_ccd(
    paths: &mut [DISPLAYCONFIG_PATH_INFO],
    modes: &mut [DISPLAYCONFIG_MODE_INFO],
) -> Result<(), String> {
    unsafe {
        let primary_flags =
            SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES | SDC_SAVE_TO_DATABASE;
        let res = SetDisplayConfig(Some(paths), Some(modes), primary_flags);
        if res == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        // Retry with unspecified refresh rate & preferred scaling so Windows negotiates valid target timing
        for p in paths.iter_mut() {
            p.targetInfo.refreshRate = DISPLAYCONFIG_RATIONAL {
                Numerator: 0,
                Denominator: 0,
            };
            p.targetInfo.scaling = DISPLAYCONFIG_SCALING_PREFERRED;
            p.targetInfo.scanLineOrdering = DISPLAYCONFIG_SCANLINE_ORDERING_UNSPECIFIED;
        }
        let res2 = SetDisplayConfig(Some(paths), Some(modes), primary_flags);
        if res2 == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        let fallback_flags =
            SDC_APPLY | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES | SDC_NO_OPTIMIZATION;
        let res3 = SetDisplayConfig(Some(paths), Some(modes), fallback_flags);
        if res3 == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        // Last resort: let Windows pick valid source/target modes for the active paths
        for p in paths.iter_mut() {
            p.sourceInfo.Anonymous.modeInfoIdx = DISPLAYCONFIG_PATH_MODE_IDX_INVALID;
        }
        let res4 = SetDisplayConfig(Some(paths), None, primary_flags);
        if res4 == ERROR_SUCCESS.0 as i32 {
            return Ok(());
        }

        let msg = format!(
            "Windows rechazó la configuración de pantallas (código {res}, reintento {res2})"
        );
        crate::logger::error(&msg);
        Err(msg)
    }
}

fn serialize_path(p: &DISPLAYCONFIG_PATH_INFO) -> PathInfoData {
    let src_idx = unsafe { p.sourceInfo.Anonymous.modeInfoIdx };
    let tgt_idx = unsafe { p.targetInfo.Anonymous.modeInfoIdx };
    PathInfoData {
        source_info: PathSourceData {
            adapter_id: to_luid_data(p.sourceInfo.adapterId),
            id: p.sourceInfo.id,
            mode_info_idx: src_idx,
            status_flags: p.sourceInfo.statusFlags,
        },
        target_info: PathTargetData {
            adapter_id: to_luid_data(p.targetInfo.adapterId),
            id: p.targetInfo.id,
            mode_info_idx: tgt_idx,
            output_technology: p.targetInfo.outputTechnology.0,
            rotation: p.targetInfo.rotation.0,
            scaling: p.targetInfo.scaling.0,
            refresh_rate: RationalData {
                numerator: p.targetInfo.refreshRate.Numerator,
                denominator: p.targetInfo.refreshRate.Denominator,
            },
            scan_line_ordering: p.targetInfo.scanLineOrdering.0,
            target_available: p.targetInfo.targetAvailable.as_bool(),
            status_flags: p.targetInfo.statusFlags,
        },
        flags: p.flags,
    }
}

fn serialize_mode(m: &DISPLAYCONFIG_MODE_INFO) -> Option<ModeInfoData> {
    let payload = if m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE {
        let sm = unsafe { m.Anonymous.sourceMode };
        ModePayload::Source {
            width: sm.width,
            height: sm.height,
            pixel_format: sm.pixelFormat.0,
            position: PointLData {
                x: sm.position.x,
                y: sm.position.y,
            },
        }
    } else if m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_TARGET {
        let tm = unsafe { m.Anonymous.targetMode.targetVideoSignalInfo };
        ModePayload::Target {
            pixel_rate: tm.pixelRate,
            h_sync_freq: RationalData {
                numerator: tm.hSyncFreq.Numerator,
                denominator: tm.hSyncFreq.Denominator,
            },
            v_sync_freq: RationalData {
                numerator: tm.vSyncFreq.Numerator,
                denominator: tm.vSyncFreq.Denominator,
            },
            active_size: Region2DData {
                cx: tm.activeSize.cx,
                cy: tm.activeSize.cy,
            },
            total_size: Region2DData {
                cx: tm.totalSize.cx,
                cy: tm.totalSize.cy,
            },
            video_standard: unsafe { tm.Anonymous.videoStandard },
            scan_line_ordering: tm.scanLineOrdering.0,
        }
    } else if m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_DESKTOP_IMAGE {
        let di = unsafe { m.Anonymous.desktopImageInfo };
        ModePayload::DesktopImage {
            path_source_size: PointLData {
                x: di.PathSourceSize.x,
                y: di.PathSourceSize.y,
            },
            desktop_image_region: RectLData {
                left: di.DesktopImageRegion.left,
                top: di.DesktopImageRegion.top,
                right: di.DesktopImageRegion.right,
                bottom: di.DesktopImageRegion.bottom,
            },
            desktop_image_clip: RectLData {
                left: di.DesktopImageClip.left,
                top: di.DesktopImageClip.top,
                right: di.DesktopImageClip.right,
                bottom: di.DesktopImageClip.bottom,
            },
        }
    } else {
        return None;
    };

    Some(ModeInfoData {
        info_type: m.infoType.0,
        id: m.id,
        adapter_id: to_luid_data(m.adapterId),
        payload,
    })
}

fn deserialize_path(p: &PathInfoData, remap: &HashMap<(u32, i32), LUID>) -> DISPLAYCONFIG_PATH_INFO {
    let src_luid = remap
        .get(&(
            p.source_info.adapter_id.low_part,
            p.source_info.adapter_id.high_part,
        ))
        .copied()
        .unwrap_or_else(|| from_luid_data(&p.source_info.adapter_id));
    let tgt_luid = remap
        .get(&(
            p.target_info.adapter_id.low_part,
            p.target_info.adapter_id.high_part,
        ))
        .copied()
        .unwrap_or_else(|| from_luid_data(&p.target_info.adapter_id));

    DISPLAYCONFIG_PATH_INFO {
        sourceInfo: DISPLAYCONFIG_PATH_SOURCE_INFO {
            adapterId: src_luid,
            id: p.source_info.id,
            Anonymous: DISPLAYCONFIG_PATH_SOURCE_INFO_0 {
                modeInfoIdx: p.source_info.mode_info_idx,
            },
            statusFlags: p.source_info.status_flags,
        },
        targetInfo: DISPLAYCONFIG_PATH_TARGET_INFO {
            adapterId: tgt_luid,
            id: p.target_info.id,
            Anonymous: DISPLAYCONFIG_PATH_TARGET_INFO_0 {
                modeInfoIdx: p.target_info.mode_info_idx,
            },
            outputTechnology: DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY(p.target_info.output_technology),
            rotation: DISPLAYCONFIG_ROTATION(p.target_info.rotation),
            scaling: DISPLAYCONFIG_SCALING(p.target_info.scaling),
            refreshRate: DISPLAYCONFIG_RATIONAL {
                Numerator: p.target_info.refresh_rate.numerator,
                Denominator: p.target_info.refresh_rate.denominator,
            },
            scanLineOrdering: DISPLAYCONFIG_SCANLINE_ORDERING(p.target_info.scan_line_ordering),
            targetAvailable: p.target_info.target_available.into(),
            statusFlags: p.target_info.status_flags,
        },
        flags: p.flags,
    }
}

fn deserialize_mode(m: &ModeInfoData, remap: &HashMap<(u32, i32), LUID>) -> DISPLAYCONFIG_MODE_INFO {
    let adapter_id = remap
        .get(&(m.adapter_id.low_part, m.adapter_id.high_part))
        .copied()
        .unwrap_or_else(|| from_luid_data(&m.adapter_id));

    let union_val = match &m.payload {
        ModePayload::Source {
            width,
            height,
            pixel_format,
            position,
        } => DISPLAYCONFIG_MODE_INFO_0 {
            sourceMode: DISPLAYCONFIG_SOURCE_MODE {
                width: *width,
                height: *height,
                pixelFormat: DISPLAYCONFIG_PIXELFORMAT(*pixel_format),
                position: POINTL {
                    x: position.x,
                    y: position.y,
                },
            },
        },
        ModePayload::Target {
            pixel_rate,
            h_sync_freq,
            v_sync_freq,
            active_size,
            total_size,
            video_standard,
            scan_line_ordering,
        } => {
            let mut vsi = DISPLAYCONFIG_VIDEO_SIGNAL_INFO {
                pixelRate: *pixel_rate,
                hSyncFreq: DISPLAYCONFIG_RATIONAL {
                    Numerator: h_sync_freq.numerator,
                    Denominator: h_sync_freq.denominator,
                },
                vSyncFreq: DISPLAYCONFIG_RATIONAL {
                    Numerator: v_sync_freq.numerator,
                    Denominator: v_sync_freq.denominator,
                },
                activeSize: DISPLAYCONFIG_2DREGION {
                    cx: active_size.cx,
                    cy: active_size.cy,
                },
                totalSize: DISPLAYCONFIG_2DREGION {
                    cx: total_size.cx,
                    cy: total_size.cy,
                },
                scanLineOrdering: DISPLAYCONFIG_SCANLINE_ORDERING(*scan_line_ordering),
                ..Default::default()
            };
            vsi.Anonymous.videoStandard = *video_standard;
            DISPLAYCONFIG_MODE_INFO_0 {
                targetMode: DISPLAYCONFIG_TARGET_MODE {
                    targetVideoSignalInfo: vsi,
                },
            }
        }
        ModePayload::DesktopImage {
            path_source_size,
            desktop_image_region,
            desktop_image_clip,
        } => DISPLAYCONFIG_MODE_INFO_0 {
            desktopImageInfo: DISPLAYCONFIG_DESKTOP_IMAGE_INFO {
                PathSourceSize: POINTL {
                    x: path_source_size.x,
                    y: path_source_size.y,
                },
                DesktopImageRegion: RECTL {
                    left: desktop_image_region.left,
                    top: desktop_image_region.top,
                    right: desktop_image_region.right,
                    bottom: desktop_image_region.bottom,
                },
                DesktopImageClip: RECTL {
                    left: desktop_image_clip.left,
                    top: desktop_image_clip.top,
                    right: desktop_image_clip.right,
                    bottom: desktop_image_clip.bottom,
                },
            },
        },
    };

    DISPLAYCONFIG_MODE_INFO {
        infoType: DISPLAYCONFIG_MODE_INFO_TYPE(m.info_type),
        id: m.id,
        adapterId: adapter_id,
        Anonymous: union_val,
    }
}

pub fn apply_profile(profile: &DisplayProfile) -> Result<(), String> {
    if !profile.monitors.is_empty() {
        let current = capture_current_config()?;
        return apply_monitor_edits(
            &current.paths,
            &current.modes,
            &current.adapters,
            &profile.monitors,
        );
    }

    if profile.paths.is_empty() {
        return Err("El perfil no contiene rutas de pantalla válidas".to_string());
    }

    let current = capture_current_config()?;
    let live_by_path: HashMap<&str, LUID> = current
        .adapters
        .iter()
        .map(|a| (a.adapter_device_path.as_str(), from_luid_data(&a.luid)))
        .collect();

    let mut remap: HashMap<(u32, i32), LUID> = HashMap::new();
    for saved in &profile.adapters {
        if let Some(&live_luid) = live_by_path.get(saved.adapter_device_path.as_str()) {
            remap.insert((saved.luid.low_part, saved.luid.high_part), live_luid);
        }
    }

    let mut paths: Vec<DISPLAYCONFIG_PATH_INFO> = profile
        .paths
        .iter()
        .map(|p| deserialize_path(p, &remap))
        .collect();
    let mut modes: Vec<DISPLAYCONFIG_MODE_INFO> = profile
        .modes
        .iter()
        .map(|m| deserialize_mode(m, &remap))
        .collect();

    apply_raw_ccd(&mut paths, &mut modes)?;

    for m in profile.monitors.iter().filter(|m| m.active && m.dpi_scale_percent > 0) {
        if let Some(&live_luid) = live_by_path.get(m.adapter_path.as_str()) {
            if let Some(p) = paths.iter().find(|p| {
                (p.flags & DISPLAYCONFIG_PATH_ACTIVE) != 0
                    && luid_key(p.targetInfo.adapterId) == luid_key(live_luid)
                    && p.targetInfo.id == m.target_id
            }) {
                set_source_dpi_percent(p.sourceInfo.adapterId, p.sourceInfo.id, m.dpi_scale_percent);
            }
        }
    }

    Ok(())
}

pub fn apply_captured_config(cfg: &CapturedDisplayConfig) -> Result<(), String> {
    let temp = DisplayProfile {
        id: "revert".to_string(),
        name: "Revert".to_string(),
        hotkey: None,
        created_at_unix: 0,
        monitors: cfg.monitors.clone(),
        adapters: cfg.adapters.clone(),
        paths: cfg.paths.clone(),
        modes: cfg.modes.clone(),
        audio_device_id: None,
        audio_device_name: None,
        audio_comm_device_id: None,
        audio_comm_device_name: None,
    };
    apply_profile(&temp)
}

pub fn apply_solo_primary() -> Result<(), String> {
    let mut cfg = capture_current_config()?;
    let p_idx = cfg
        .monitors
        .iter()
        .position(|m| m.active && m.is_primary)
        .or_else(|| cfg.monitors.iter().position(|m| m.active));
    let Some(p_idx) = p_idx else {
        return Err("No se encontró una pantalla principal activa".to_string());
    };
    for (i, m) in cfg.monitors.iter_mut().enumerate() {
        m.active = i == p_idx;
        m.is_primary = i == p_idx;
    }
    apply_monitor_edits(&cfg.paths, &cfg.modes, &cfg.adapters, &cfg.monitors)
}

pub fn apply_extend_all() -> Result<(), String> {
    let mut cfg = capture_current_config()?;
    let has_primary = cfg.monitors.iter().any(|x| x.is_primary);
    let mut cursor_x = 0i32;
    for (i, m) in cfg.monitors.iter_mut().enumerate() {
        m.active = true;
        if m.width == 0 {
            m.width = 1920;
            m.height = 1080;
        }
        if i == 0 && !has_primary {
            m.is_primary = true;
        }
        m.x = cursor_x;
        m.y = 0;
        cursor_x += m.width as i32;
    }
    apply_monitor_edits(&cfg.paths, &cfg.modes, &cfg.adapters, &cfg.monitors)
}

pub fn apply_clone_all() -> Result<(), String> {
    unsafe {
        let flags = SDC_APPLY | SDC_TOPOLOGY_CLONE | SDC_ALLOW_CHANGES | SDC_SAVE_TO_DATABASE;
        let res = SetDisplayConfig(None, None, flags);
        if res == ERROR_SUCCESS.0 as i32 {
            Ok(())
        } else {
            Err(format!("No se pudo duplicar las pantallas (código {res})"))
        }
    }
}

pub fn identify_monitors(monitors: &[MonitorSummary]) {
    let active: Vec<MonitorSummary> = monitors
        .iter()
        .filter(|m| m.active && m.width > 0)
        .cloned()
        .collect();
    if active.is_empty() {
        return;
    }

    std::thread::spawn(move || unsafe {
        use windows::core::w;
        use windows::Win32::UI::WindowsAndMessaging::SetWindowPos;

        let class_name = w!("DisplayDeckIdentifyOSD");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(identify_wnd_proc),
            lpszClassName: class_name,
            hbrBackground: HBRUSH(std::ptr::null_mut()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let mut hwnds = Vec::new();
        for m in &active {
            let box_w = 190i32;
            let box_h = 120i32;
            let cx = m.x + (m.width as i32 - box_w) / 2;
            let cy = m.y + (m.height as i32 - box_h) / 2;
            let title: Vec<u16> = OsStr::new(&format!("{}\n{}", m.index, m.friendly_name))
                .encode_wide()
                .chain(std::iter::once(0))
                .collect();

            if let Ok(hwnd) = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name,
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                cx,
                cy,
                box_w,
                box_h,
                None,
                None,
                None,
                None,
            ) {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    cx,
                    cy,
                    box_w,
                    box_h,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE,
                );
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                hwnds.push(hwnd);
            }
        }

        if hwnds.is_empty() {
            return;
        }
        SetTimer(hwnds[0], 1, 2200, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        for hwnd in hwnds {
            let _ = DestroyWindow(hwnd);
        }
    });
}

unsafe extern "system" fn identify_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            let mut rc = RECT::default();
            let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc);

            let bg = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00161414));
            FillRect(hdc, &rc, bg);
            let _ = DeleteObject(bg);

            let border = CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x00336AE8));
            windows::Win32::Graphics::Gdi::FrameRect(hdc, &rc, border);
            let _ = DeleteObject(border);

            let mut text_buf = [0u16; 128];
            let len = windows::Win32::UI::WindowsAndMessaging::GetWindowTextW(hwnd, &mut text_buf);
            let full = String::from_utf16_lossy(&text_buf[..len as usize]);
            let mut parts = full.splitn(2, '\n');
            let num_str = parts.next().unwrap_or("1");
            let name_str = parts.next().unwrap_or("");

            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x00E4EAEC));

            let font_big = CreateFontW(
                54,
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                windows::core::w!("Segoe UI"),
            );
            let old_font = SelectObject(hdc, font_big);
            let mut num_w: Vec<u16> = OsStr::new(num_str).encode_wide().collect();
            let mut top_rc = RECT {
                left: rc.left,
                top: rc.top + 14,
                right: rc.right,
                bottom: rc.bottom - 34,
            };
            DrawTextW(hdc, &mut num_w, &mut top_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(hdc, old_font);
            let _ = DeleteObject(font_big);

            SetTextColor(hdc, windows::Win32::Foundation::COLORREF(0x0092999B));
            let font_sm = CreateFontW(
                16,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                1,
                0,
                0,
                4,
                0,
                windows::core::w!("Segoe UI"),
            );
            let old_sm = SelectObject(hdc, font_sm);
            let mut name_w: Vec<u16> = OsStr::new(name_str).encode_wide().collect();
            let mut bot_rc = RECT {
                left: rc.left + 8,
                top: rc.bottom - 36,
                right: rc.right - 8,
                bottom: rc.bottom - 8,
            };
            DrawTextW(hdc, &mut name_w, &mut bot_rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
            SelectObject(hdc, old_sm);
            let _ = DeleteObject(font_sm);

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_TIMER => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_DESTROY => LRESULT(0),
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn spawn_display_change_watcher(on_change: impl Fn() + Send + 'static) {
    std::thread::spawn(move || unsafe {
        use windows::core::w;
        let class_name = w!("DisplayDeckHotplugWatcher");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(watcher_wnd_proc),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let cb_ptr = Box::into_raw(Box::new(Box::new(on_change) as Box<dyn Fn() + Send>));
        let Ok(_hwnd) = CreateWindowExW(
            Default::default(),
            class_name,
            w!("DisplayDeckWatcher"),
            Default::default(),
            0,
            0,
            0,
            0,
            None,
            None,
            None,
            Some(cb_ptr as *const core::ffi::c_void),
        ) else {
            let _ = Box::from_raw(cb_ptr);
            return;
        };

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    });
}

unsafe extern "system" fn watcher_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, CREATESTRUCTW, GWLP_USERDATA,
    };

    match msg {
        WM_CREATE => {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Box<dyn Fn() + Send>;
            if !ptr.is_null() {
                (*ptr)();
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn turn_off_monitors() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(300));
        unsafe {
            let _ = SendMessageW(
                HWND_BROADCAST,
                WM_SYSCOMMAND,
                WPARAM(SC_MONITORPOWER as usize),
                LPARAM(2),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dummy_mon(index: usize, x: i32, y: i32, w: u32, h: u32, primary: bool) -> MonitorSummary {
        MonitorSummary {
            index,
            friendly_name: format!("M{index}"),
            device_path: String::new(),
            adapter_path: String::new(),
            source_id: index as u32,
            target_id: index as u32,
            gdi_device_name: String::new(),
            active: true,
            is_primary: primary,
            x,
            y,
            width: w,
            height: h,
            refresh_hz: 60.0,
            rotation_deg: 0,
            dpi_scale_percent: 100,
        }
    }

    #[test]
    fn capture_current_config_returns_active_monitor() {
        let cfg = capture_current_config().expect("QueryDisplayConfig should succeed on Windows");
        assert!(
            cfg.monitors.iter().any(|m| m.active),
            "Expected at least one active monitor, got: {:?}",
            cfg.monitors
        );
        assert!(!cfg.paths.is_empty());
        assert!(!cfg.modes.is_empty());
    }

    #[test]
    fn normalize_monitor_positions_shifts_primary_to_origin() {
        let mut mons = vec![
            dummy_mon(1, -1920, 0, 1920, 1080, false),
            dummy_mon(2, 500, 200, 2560, 1440, true),
        ];
        normalize_monitor_positions(&mut mons);
        assert_eq!((mons[1].x, mons[1].y), (0, 0));
        assert_eq!((mons[0].x, mons[0].y), (-2420, -200));
    }

    #[test]
    fn snap_monitor_position_snaps_to_adjacent_edge() {
        let mons = vec![
            dummy_mon(1, 0, 0, 1920, 1080, true),
            dummy_mon(2, 1920, 0, 1920, 1080, false),
        ];
        let (sx, sy) = snap_monitor_position(&mons, 1, 1940, 18);
        assert_eq!((sx, sy), (1920, 0));
    }

    #[test]
    fn merge_live_monitors_appends_new_as_disabled() {
        let mut p1 = dummy_mon(1, 0, 0, 1920, 1080, true);
        p1.adapter_path = "gpu0".to_string();
        let mut p2 = dummy_mon(2, 1920, 0, 1920, 1080, false);
        p2.adapter_path = "gpu0".to_string();
        p2.active = false;

        let mut live1 = p1.clone();
        live1.active = true;
        let mut live2 = p2.clone();
        live2.active = true;
        let mut live3 = dummy_mon(3, 3840, 0, 3840, 2160, false);
        live3.adapter_path = "gpu0".to_string();
        live3.friendly_name = "AndroidTV".to_string();
        live3.active = true;

        let merged = merge_live_monitors_as_disabled(&[p1, p2], &[live1, live2, live3]);
        assert_eq!(merged.len(), 3);
        assert!(merged[0].active);
        assert!(!merged[1].active);
        assert!(!merged[2].active);
        assert!(!merged[2].is_primary);
        assert_eq!(merged[2].friendly_name, "AndroidTV");
        assert_eq!(merged[2].index, 3);
    }

    #[test]
    fn validate_ccd_solo_each_connected_monitor() {
        use windows::Win32::Devices::Display::SDC_VALIDATE;

        let cfg = capture_current_config().expect("capture should succeed");
        let live_by_path: HashMap<&str, LUID> = cfg
            .adapters
            .iter()
            .map(|a| (a.adapter_device_path.as_str(), from_luid_data(&a.luid)))
            .collect();

        for target_mon in &cfg.monitors {
            let mut remap: HashMap<(u32, i32), LUID> = HashMap::new();
            for a in &cfg.adapters {
                if let Some(&l) = live_by_path.get(a.adapter_device_path.as_str()) {
                    remap.insert((a.luid.low_part, a.luid.high_part), l);
                }
            }
            let raw_paths: Vec<DISPLAYCONFIG_PATH_INFO> =
                cfg.paths.iter().map(|p| deserialize_path(p, &remap)).collect();
            let mut candidate = raw_paths
                .iter()
                .find(|p| {
                    p.targetInfo.id == target_mon.target_id && p.targetInfo.targetAvailable.as_bool()
                })
                .copied()
                .expect("connected target should have an available path");

            let mut mon = target_mon.clone();
            mon.active = true;
            mon.is_primary = true;
            mon.x = 0;
            mon.y = 0;
            prepare_topology_path(&mut candidate, &mon);

            let res = unsafe {
                SetDisplayConfig(
                    Some(&[candidate]),
                    None,
                    SDC_VALIDATE | SDC_USE_SUPPLIED_DISPLAY_CONFIG | SDC_ALLOW_CHANGES,
                )
            };
            assert_eq!(
                res,
                ERROR_SUCCESS.0 as i32,
                "SDC_VALIDATE failed for monitor '{}' (target {}): code {res}",
                target_mon.friendly_name,
                target_mon.target_id
            );
        }
    }
}
