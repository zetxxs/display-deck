// SPDX-License-Identifier: GPL-3.0-or-later

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum CloseBehavior {
    #[default]
    Ask,
    MinimizeToTray,
    Exit,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum StartupProfileMode {
    #[default]
    None,
    LastApplied,
    Specific,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UpdateCheckFrequency {
    Never,
    OnStartup,
    #[default]
    Daily,
    Weekly,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SurfacePreset {
    #[default]
    Default,
    Oled,
    Slate,
    Warm,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiRadius {
    Sharp,
    #[default]
    Balanced,
    Rounded,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum UiDensity {
    Compact,
    #[default]
    Normal,
    Comfortable,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FontSizeScale {
    Small,
    #[default]
    Normal,
    Large,
    ExtraLarge,
}

impl FontSizeScale {
    pub fn factor(self) -> f32 {
        match self {
            Self::Small => 0.90,
            Self::Normal => 1.00,
            Self::Large => 1.15,
            Self::ExtraLarge => 1.30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppSettings {
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default)]
    pub close_behavior: CloseBehavior,
    #[serde(default)]
    pub start_minimized: bool,
    #[serde(default)]
    pub startup_profile_mode: StartupProfileMode,
    #[serde(default)]
    pub startup_profile_id: Option<String>,
    #[serde(default)]
    pub last_applied_profile_id: Option<String>,
    #[serde(default = "default_true")]
    pub enforce_profile_audio_on_startup: bool,
    #[serde(default = "default_accent")]
    pub accent_color: String,
    #[serde(default)]
    pub light_mode: bool,
    #[serde(default)]
    pub follow_system_theme: bool,
    #[serde(default)]
    pub surface_preset: SurfacePreset,
    #[serde(default)]
    pub custom_bg_color: Option<String>,
    #[serde(default)]
    pub ui_radius: UiRadius,
    #[serde(default)]
    pub ui_density: UiDensity,
    #[serde(default)]
    pub font_size_scale: FontSizeScale,
    #[serde(default)]
    pub next_profile_hotkey: Option<HotkeyBinding>,
    #[serde(default)]
    pub turn_off_hotkey: Option<HotkeyBinding>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub auto_install_updates: bool,
    #[serde(default)]
    pub update_check_frequency: UpdateCheckFrequency,
    #[serde(default)]
    pub last_update_check_unix: u64,
}

fn default_true() -> bool {
    true
}

fn default_accent() -> String {
    "orange".to_string()
}

fn default_language() -> String {
    "auto".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            close_to_tray: true,
            close_behavior: CloseBehavior::Ask,
            start_minimized: false,
            startup_profile_mode: StartupProfileMode::None,
            startup_profile_id: None,
            last_applied_profile_id: None,
            enforce_profile_audio_on_startup: true,
            accent_color: default_accent(),
            light_mode: false,
            follow_system_theme: false,
            surface_preset: SurfacePreset::Default,
            custom_bg_color: None,
            ui_radius: UiRadius::Balanced,
            ui_density: UiDensity::Normal,
            font_size_scale: FontSizeScale::Normal,
            next_profile_hotkey: None,
            turn_off_hotkey: None,
            language: default_language(),
            auto_check_updates: true,
            auto_install_updates: false,
            update_check_frequency: UpdateCheckFrequency::Daily,
            last_update_check_unix: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HotkeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub super_key: bool,
    pub key: String,
}

impl HotkeyBinding {
    pub fn display_label(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.super_key {
            parts.push("Win");
        }
        let key_label = pretty_key_name(&self.key);
        let mut out = parts.join(" + ");
        if !out.is_empty() {
            out.push_str(" + ");
        }
        out.push_str(&key_label);
        out
    }
}

fn pretty_key_name(key: &str) -> String {
    if let Some(rest) = key.strip_prefix("Digit") {
        return rest.to_string();
    }
    if let Some(rest) = key.strip_prefix("Key") {
        return rest.to_string();
    }
    match key {
        "NumpadAdd" => "Num +".to_string(),
        "NumpadSubtract" => "Num -".to_string(),
        "NumpadMultiply" => "Num *".to_string(),
        "NumpadDivide" => "Num /".to_string(),
        "NumpadDecimal" => "Num .".to_string(),
        "Insert" => "Ins".to_string(),
        "Delete" => "Del".to_string(),
        "PageUp" => "PgUp".to_string(),
        "PageDown" => "PgDn".to_string(),
        "PrintScreen" => "PrtSc".to_string(),
        "ArrowUp" => "Up".to_string(),
        "ArrowDown" => "Down".to_string(),
        "ArrowLeft" => "Left".to_string(),
        "ArrowRight" => "Right".to_string(),
        "AudioVolumeUp" => "Vol +".to_string(),
        "AudioVolumeDown" => "Vol -".to_string(),
        "AudioVolumeMute" => "Mute".to_string(),
        "MediaPlayPause" => "Play/Pause".to_string(),
        "MediaTrackNext" => "Next".to_string(),
        "MediaTrackPrevious" => "Prev".to_string(),
        "MediaStop" => "Stop".to_string(),
        _ => {
            if let Some(rest) = key.strip_prefix("Numpad") {
                return format!("Num {rest}");
            }
            key.to_string()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MonitorSummary {
    pub index: usize,
    pub friendly_name: String,
    pub device_path: String,
    pub adapter_path: String,
    #[serde(default)]
    pub source_id: u32,
    #[serde(default)]
    pub target_id: u32,
    #[serde(default)]
    pub gdi_device_name: String,
    pub active: bool,
    pub is_primary: bool,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: f64,
    pub rotation_deg: u32,
    #[serde(default)]
    pub dpi_scale_percent: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LuidData {
    pub low_part: u32,
    pub high_part: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AdapterMapping {
    pub luid: LuidData,
    pub adapter_device_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RationalData {
    pub numerator: u32,
    pub denominator: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PointLData {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RectLData {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Region2DData {
    pub cx: u32,
    pub cy: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PathSourceData {
    pub adapter_id: LuidData,
    pub id: u32,
    pub mode_info_idx: u32,
    pub status_flags: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PathTargetData {
    pub adapter_id: LuidData,
    pub id: u32,
    pub mode_info_idx: u32,
    pub output_technology: i32,
    pub rotation: i32,
    pub scaling: i32,
    pub refresh_rate: RationalData,
    pub scan_line_ordering: i32,
    pub target_available: bool,
    pub status_flags: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PathInfoData {
    pub source_info: PathSourceData,
    pub target_info: PathTargetData,
    pub flags: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModePayload {
    Source {
        width: u32,
        height: u32,
        pixel_format: i32,
        position: PointLData,
    },
    Target {
        pixel_rate: u64,
        h_sync_freq: RationalData,
        v_sync_freq: RationalData,
        active_size: Region2DData,
        total_size: Region2DData,
        video_standard: u32,
        scan_line_ordering: i32,
    },
    DesktopImage {
        path_source_size: PointLData,
        desktop_image_region: RectLData,
        desktop_image_clip: RectLData,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModeInfoData {
    pub info_type: i32,
    pub id: u32,
    pub adapter_id: LuidData,
    pub payload: ModePayload,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DisplayProfile {
    pub id: String,
    pub name: String,
    pub hotkey: Option<HotkeyBinding>,
    pub created_at_unix: u64,
    pub monitors: Vec<MonitorSummary>,
    pub adapters: Vec<AdapterMapping>,
    pub paths: Vec<PathInfoData>,
    pub modes: Vec<ModeInfoData>,
    #[serde(default)]
    pub audio_device_id: Option<String>,
    #[serde(default)]
    pub audio_device_name: Option<String>,
    #[serde(default)]
    pub audio_comm_device_id: Option<String>,
    #[serde(default)]
    pub audio_comm_device_name: Option<String>,
}

impl DisplayProfile {
    pub fn active_monitor_count(&self) -> usize {
        self.monitors.iter().filter(|m| m.active).count()
    }

    pub fn total_monitor_count(&self) -> usize {
        self.monitors.len()
    }
}

pub fn app_data_dir() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("DisplayDeck")
    } else if let Some(home) = std::env::var_os("USERPROFILE") {
        PathBuf::from(home).join(".display-deck")
    } else {
        PathBuf::from("DisplayDeckData")
    }
}

pub fn profiles_dir() -> PathBuf {
    app_data_dir().join("profiles")
}

pub fn settings_path() -> PathBuf {
    app_data_dir().join("settings.json")
}

pub fn ensure_dirs() -> Result<(), String> {
    fs::create_dir_all(profiles_dir())
        .map_err(|e| format!("No se pudo crear el directorio de perfiles: {e}"))
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    let Ok(text) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    let clean = text.trim_start_matches('\u{feff}');
    serde_json::from_str(clean).unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    ensure_dirs()?;
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Error al serializar configuración: {e}"))?;
    fs::write(settings_path(), json)
        .map_err(|e| format!("Error al guardar configuración: {e}"))
}

pub fn load_all_profiles() -> Result<Vec<DisplayProfile>, String> {
    load_profiles_from_dir(&profiles_dir())
}

pub fn load_profiles_from_dir(dir: &Path) -> Result<Vec<DisplayProfile>, String> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let entries = fs::read_dir(dir)
        .map_err(|e| format!("No se pudo leer la carpeta de perfiles: {e}"))?;
    let mut profiles = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        if let Ok(content) = fs::read_to_string(&path) {
            let clean = content.trim_start_matches('\u{feff}');
            if let Ok(profile) = serde_json::from_str::<DisplayProfile>(clean) {
                profiles.push(profile);
            }
        }
    }
    profiles.sort_by(|a, b| a.created_at_unix.cmp(&b.created_at_unix).then_with(|| a.name.cmp(&b.name)));
    Ok(profiles)
}

pub fn save_profile(profile: &DisplayProfile) -> Result<(), String> {
    ensure_dirs()?;
    save_profile_to_dir(profile, &profiles_dir())
}

pub fn save_profile_to_dir(profile: &DisplayProfile, dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("No se pudo crear carpeta de perfiles: {e}"))?;
    let file_path = dir.join(format!("{}.json", profile.id));
    let json = serde_json::to_string_pretty(profile)
        .map_err(|e| format!("Error al serializar perfil: {e}"))?;
    fs::write(file_path, json).map_err(|e| format!("Error al escribir perfil: {e}"))
}

pub fn delete_profile(profile_id: &str) -> Result<(), String> {
    let file_path = profiles_dir().join(format!("{profile_id}.json"));
    if file_path.exists() {
        fs::remove_file(file_path)
            .map_err(|e| format!("No se pudo eliminar el perfil: {e}"))?;
    }
    Ok(())
}

pub fn generate_profile_id(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let slug = if slug.is_empty() {
        "perfil".to_string()
    } else {
        slug.chars().take(28).collect()
    };
    let ts = now_unix();
    format!("{slug}-{ts}")
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn duplicate_profile(source: &DisplayProfile) -> DisplayProfile {
    let new_name = format!("{} (copia)", source.name);
    DisplayProfile {
        id: generate_profile_id(&new_name),
        name: new_name,
        hotkey: None,
        created_at_unix: now_unix(),
        monitors: source.monitors.clone(),
        adapters: source.adapters.clone(),
        paths: source.paths.clone(),
        modes: source.modes.clone(),
        audio_device_id: source.audio_device_id.clone(),
        audio_device_name: source.audio_device_name.clone(),
        audio_comm_device_id: source.audio_comm_device_id.clone(),
        audio_comm_device_name: source.audio_comm_device_name.clone(),
    }
}

pub fn export_profiles_to_file(profiles: &[DisplayProfile], path: &Path) -> Result<(), String> {
    let json = serde_json::to_string_pretty(profiles)
        .map_err(|e| format!("Error al serializar perfiles: {e}"))?;
    fs::write(path, json).map_err(|e| format!("No se pudo escribir el archivo: {e}"))
}

pub fn import_profiles_from_file(path: &Path) -> Result<Vec<DisplayProfile>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    if let Ok(list) = serde_json::from_str::<Vec<DisplayProfile>>(&content) {
        return Ok(list);
    }
    if let Ok(single) = serde_json::from_str::<DisplayProfile>(&content) {
        return Ok(vec![single]);
    }
    Err("El archivo no contiene perfiles válidos de DisplayDeck".to_string())
}

pub fn factory_reset_in_dir(profiles_directory: &Path, settings_file: &Path) -> Result<(), String> {
    if profiles_directory.exists() {
        let entries = fs::read_dir(profiles_directory)
            .map_err(|e| format!("No se pudo leer la carpeta de perfiles: {e}"))?;
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("json") {
                fs::remove_file(&p)
                    .map_err(|e| format!("No se pudo eliminar perfil '{}': {e}", p.display()))?;
            }
        }
    }
    if settings_file.exists() {
        fs::remove_file(settings_file)
            .map_err(|e| format!("No se pudo eliminar configuración: {e}"))?;
    }
    Ok(())
}

pub fn factory_reset_all_data() -> Result<(), String> {
    factory_reset_in_dir(&profiles_dir(), &settings_path())
}

pub fn resolve_startup_profile<'a>(
    settings: &AppSettings,
    profiles: &'a [DisplayProfile],
) -> Option<&'a DisplayProfile> {
    match settings.startup_profile_mode {
        StartupProfileMode::None => None,
        StartupProfileMode::LastApplied => settings
            .last_applied_profile_id
            .as_deref()
            .and_then(|id| profiles.iter().find(|p| p.id == id)),
        StartupProfileMode::Specific => settings
            .startup_profile_id
            .as_deref()
            .and_then(|id| profiles.iter().find(|p| p.id == id)),
    }
}

fn active_monitor_signature(monitors: &[MonitorSummary]) -> Vec<(String, bool)> {
    let mut sig: Vec<(String, bool)> = monitors
        .iter()
        .filter(|m| m.active)
        .map(|m| {
            let key = if m.device_path.is_empty() {
                m.friendly_name.clone()
            } else {
                m.device_path.clone()
            };
            (key, m.is_primary)
        })
        .collect();
    sig.sort();
    sig
}

pub fn match_profile_by_live_monitors<'a>(
    live_monitors: &[MonitorSummary],
    profiles: &'a [DisplayProfile],
) -> Option<&'a DisplayProfile> {
    let live_sig = active_monitor_signature(live_monitors);
    if live_sig.is_empty() {
        return None;
    }
    profiles
        .iter()
        .find(|p| active_monitor_signature(&p.monitors) == live_sig)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_display_label_formats_cleanly() {
        let hk = HotkeyBinding {
            ctrl: true,
            alt: true,
            shift: false,
            super_key: false,
            key: "Digit1".to_string(),
        };
        assert_eq!(hk.display_label(), "Ctrl + Alt + 1");

        let hk2 = HotkeyBinding {
            ctrl: false,
            alt: false,
            shift: true,
            super_key: true,
            key: "F10".to_string(),
        };
        assert_eq!(hk2.display_label(), "Shift + Win + F10");
    }

    #[test]
    fn profile_json_roundtrip_works() {
        let profile = DisplayProfile {
            id: "test-123".to_string(),
            name: "Trabajo Dual".to_string(),
            hotkey: Some(HotkeyBinding {
                ctrl: true,
                alt: false,
                shift: true,
                super_key: false,
                key: "KeyW".to_string(),
            }),
            created_at_unix: 1700000000,
            monitors: vec![MonitorSummary {
                index: 1,
                friendly_name: "LG UltraGear".to_string(),
                device_path: "\\\\?\\DISPLAY#GSM5B7F".to_string(),
                adapter_path: "\\\\?\\PCI#VEN_10DE".to_string(),
                source_id: 0,
                target_id: 1,
                gdi_device_name: "\\\\.\\DISPLAY1".to_string(),
                active: true,
                is_primary: true,
                x: 0,
                y: 0,
                width: 2560,
                height: 1440,
                refresh_hz: 144.0,
                rotation_deg: 0,
                dpi_scale_percent: 100,
            }],
            adapters: vec![AdapterMapping {
                luid: LuidData {
                    low_part: 42,
                    high_part: 0,
                },
                adapter_device_path: "\\\\?\\PCI#VEN_10DE".to_string(),
            }],
            paths: vec![],
            modes: vec![],
            audio_device_id: None,
            audio_device_name: None,
            audio_comm_device_id: None,
            audio_comm_device_name: None,
        };

        let temp_dir = std::env::temp_dir().join(format!("display_deck_test_{}", now_unix()));
        save_profile_to_dir(&profile, &temp_dir).expect("save should succeed");
        let loaded = load_profiles_from_dir(&temp_dir).expect("load should succeed");
        let _ = fs::remove_dir_all(&temp_dir);

        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0], profile);
    }

    #[test]
    fn export_and_import_profiles_roundtrip() {
        let profile = DisplayProfile {
            id: "exp-1".to_string(),
            name: "TV".to_string(),
            hotkey: None,
            created_at_unix: 1700000001,
            monitors: vec![],
            adapters: vec![],
            paths: vec![],
            modes: vec![],
            audio_device_id: Some("dev-1".to_string()),
            audio_device_name: Some("HDMI TV".to_string()),
            audio_comm_device_id: None,
            audio_comm_device_name: None,
        };
        let path = std::env::temp_dir().join(format!("display_deck_exp_{}.json", now_unix()));
        export_profiles_to_file(std::slice::from_ref(&profile), &path).expect("export ok");
        let imported = import_profiles_from_file(&path).expect("import ok");
        let _ = fs::remove_file(&path);
        assert_eq!(imported, vec![profile]);
    }

    #[test]
    fn legacy_profile_without_comm_audio_deserializes_cleanly() {
        let legacy_json = r#"{
            "id": "legacy-1",
            "name": "Legacy",
            "hotkey": null,
            "created_at_unix": 1700000000,
            "monitors": [],
            "adapters": [],
            "paths": [],
            "modes": [],
            "audio_device_id": "dev-gaming",
            "audio_device_name": "SteelSeries Sonar - Gaming"
        }"#;
        let parsed: DisplayProfile = serde_json::from_str(legacy_json).expect("legacy json should parse");
        assert_eq!(parsed.audio_device_id.as_deref(), Some("dev-gaming"));
        assert_eq!(parsed.audio_device_name.as_deref(), Some("SteelSeries Sonar - Gaming"));
        assert_eq!(parsed.audio_comm_device_id, None);
        assert_eq!(parsed.audio_comm_device_name, None);
    }

    #[test]
    fn dual_audio_profile_roundtrip_and_duplicate() {
        let profile = DisplayProfile {
            id: "sonar-1".to_string(),
            name: "Gaming Sonar".to_string(),
            hotkey: None,
            created_at_unix: 1700000002,
            monitors: vec![],
            adapters: vec![],
            paths: vec![],
            modes: vec![],
            audio_device_id: Some("dev-gaming".to_string()),
            audio_device_name: Some("SteelSeries Sonar - Gaming".to_string()),
            audio_comm_device_id: Some("dev-chat".to_string()),
            audio_comm_device_name: Some("SteelSeries Sonar - Chat".to_string()),
        };

        let copy = duplicate_profile(&profile);
        assert_eq!(copy.audio_device_id, profile.audio_device_id);
        assert_eq!(copy.audio_device_name, profile.audio_device_name);
        assert_eq!(copy.audio_comm_device_id, profile.audio_comm_device_id);
        assert_eq!(copy.audio_comm_device_name, profile.audio_comm_device_name);

        let temp_dir = std::env::temp_dir().join(format!("display_deck_sonar_{}", now_unix()));
        save_profile_to_dir(&profile, &temp_dir).expect("save should succeed");
        let loaded = load_profiles_from_dir(&temp_dir).expect("load should succeed");
        let _ = fs::remove_dir_all(&temp_dir);

        assert_eq!(loaded, vec![profile]);
    }

    #[test]
    fn legacy_settings_json_deserializes_with_startup_defaults() {
        let json = r#"{
            "start_with_windows": true,
            "light_mode": true
        }"#;
        let parsed: AppSettings = serde_json::from_str(json).expect("legacy settings should parse");
        assert!(parsed.start_with_windows);
        assert!(parsed.light_mode);
        assert_eq!(parsed.startup_profile_mode, StartupProfileMode::None);
        assert_eq!(parsed.startup_profile_id, None);
        assert_eq!(parsed.last_applied_profile_id, None);
        assert!(parsed.enforce_profile_audio_on_startup);
        assert!(!parsed.follow_system_theme);
        assert_eq!(parsed.surface_preset, SurfacePreset::Default);
        assert_eq!(parsed.custom_bg_color, None);
        assert_eq!(parsed.ui_radius, UiRadius::Balanced);
        assert_eq!(parsed.ui_density, UiDensity::Normal);
    }

    #[test]
    fn resolve_startup_profile_handles_none_last_and_specific() {
        let p1 = DisplayProfile {
            id: "p1".to_string(),
            name: "Desk".to_string(),
            hotkey: None,
            created_at_unix: 1,
            monitors: vec![],
            adapters: vec![],
            paths: vec![],
            modes: vec![],
            audio_device_id: None,
            audio_device_name: None,
            audio_comm_device_id: None,
            audio_comm_device_name: None,
        };
        let p2 = DisplayProfile {
            id: "p2".to_string(),
            name: "TV".to_string(),
            ..p1.clone()
        };
        let profiles = vec![p1, p2];

        let mut s = AppSettings::default();
        assert!(resolve_startup_profile(&s, &profiles).is_none());

        s.startup_profile_mode = StartupProfileMode::LastApplied;
        s.last_applied_profile_id = Some("p2".to_string());
        assert_eq!(
            resolve_startup_profile(&s, &profiles).map(|p| p.id.as_str()),
            Some("p2")
        );

        s.startup_profile_mode = StartupProfileMode::Specific;
        s.startup_profile_id = Some("p1".to_string());
        assert_eq!(
            resolve_startup_profile(&s, &profiles).map(|p| p.id.as_str()),
            Some("p1")
        );

        s.startup_profile_id = Some("missing".to_string());
        assert!(resolve_startup_profile(&s, &profiles).is_none());
    }

    #[test]
    fn match_profile_by_live_monitors_matches_active_topology() {
        let make_mon = |path: &str, active: bool, primary: bool| MonitorSummary {
            index: 1,
            friendly_name: path.to_string(),
            device_path: path.to_string(),
            adapter_path: String::new(),
            source_id: 0,
            target_id: 0,
            gdi_device_name: String::new(),
            active,
            is_primary: primary,
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            refresh_hz: 60.0,
            rotation_deg: 0,
            dpi_scale_percent: 100,
        };

        let p_tv = DisplayProfile {
            id: "tv".to_string(),
            name: "TV".to_string(),
            hotkey: None,
            created_at_unix: 1,
            monitors: vec![make_mon("MON-A", false, false), make_mon("MON-TV", true, true)],
            adapters: vec![],
            paths: vec![],
            modes: vec![],
            audio_device_id: Some("hdmi".to_string()),
            audio_device_name: None,
            audio_comm_device_id: None,
            audio_comm_device_name: None,
        };
        let p_desk = DisplayProfile {
            id: "desk".to_string(),
            name: "Desk".to_string(),
            monitors: vec![make_mon("MON-A", true, true), make_mon("MON-TV", false, false)],
            ..p_tv.clone()
        };
        let profiles = vec![p_tv, p_desk];

        let live = vec![make_mon("MON-A", true, true)];
        let matched = match_profile_by_live_monitors(&live, &profiles);
        assert_eq!(matched.map(|p| p.id.as_str()), Some("desk"));
    }

    #[test]
    fn factory_reset_clears_profiles_and_settings() {
        let root = std::env::temp_dir().join(format!("display_deck_reset_{}", now_unix()));
        let profs = root.join("profiles");
        let sets = root.join("settings.json");
        fs::create_dir_all(&profs).unwrap();
        fs::write(profs.join("p1.json"), "{}").unwrap();
        fs::write(&sets, "{}").unwrap();

        factory_reset_in_dir(&profs, &sets).expect("reset should succeed");
        assert!(!profs.join("p1.json").exists());
        assert!(!sets.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_settings_defaults_include_font_size_scale() {
        let parsed: AppSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed.font_size_scale, FontSizeScale::Normal);
    }
}
