// SPDX-License-Identifier: GPL-3.0-or-later

use crate::profile::{AppSettings, DisplayProfile, HotkeyBinding};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::GlobalHotKeyManager;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HotkeyAction {
    ApplyProfile(String),
    NextProfile,
    TurnOffMonitors,
}

pub struct HotkeyManager {
    manager: GlobalHotKeyManager,
    registered: Vec<HotKey>,
    id_to_action: HashMap<u32, HotkeyAction>,
}

impl HotkeyManager {
    pub fn new() -> Result<Self, String> {
        let manager = GlobalHotKeyManager::new()
            .map_err(|e| format!("No se pudo inicializar el gestor de atajos: {e}"))?;
        Ok(Self {
            manager,
            registered: Vec::new(),
            id_to_action: HashMap::new(),
        })
    }

    pub fn unregister_all(&mut self) {
        if !self.registered.is_empty() {
            let _ = self.manager.unregister_all(&self.registered);
            self.registered.clear();
            self.id_to_action.clear();
        }
    }

    pub fn sync_all(&mut self, profiles: &[DisplayProfile], settings: &AppSettings) -> Vec<String> {
        self.unregister_all();

        let mut warnings = Vec::new();

        if let Some(binding) = &settings.next_profile_hotkey {
            self.register_one(
                binding,
                "Siguiente perfil",
                HotkeyAction::NextProfile,
                &mut warnings,
            );
        }

        if let Some(binding) = &settings.turn_off_hotkey {
            self.register_one(
                binding,
                "Apagar monitores",
                HotkeyAction::TurnOffMonitors,
                &mut warnings,
            );
        }

        for profile in profiles {
            if let Some(binding) = &profile.hotkey {
                self.register_one(
                    binding,
                    &profile.name,
                    HotkeyAction::ApplyProfile(profile.id.clone()),
                    &mut warnings,
                );
            }
        }

        warnings
    }

    fn register_one(
        &mut self,
        binding: &HotkeyBinding,
        label: &str,
        action: HotkeyAction,
        warnings: &mut Vec<String>,
    ) {
        match binding_to_hotkey(binding) {
            Some(hk) => match self.manager.register(hk) {
                Ok(()) => {
                    self.id_to_action.insert(hk.id(), action);
                    self.registered.push(hk);
                }
                Err(e) => {
                    warnings.push(format!(
                        "Atajo '{}' ({}) ocupado o inválido: {e}",
                        binding.display_label(),
                        label
                    ));
                }
            },
            None => {
                warnings.push(format!(
                    "Tecla no soportada '{}' en '{}'",
                    binding.key, label
                ));
            }
        }
    }
}

pub fn resolve_hotkey_action(
    hotkey_id: u32,
    profiles: &[DisplayProfile],
    settings: &AppSettings,
) -> Option<HotkeyAction> {
    if let Some(binding) = &settings.next_profile_hotkey {
        if let Some(hk) = binding_to_hotkey(binding) {
            if hk.id() == hotkey_id {
                return Some(HotkeyAction::NextProfile);
            }
        }
    }
    if let Some(binding) = &settings.turn_off_hotkey {
        if let Some(hk) = binding_to_hotkey(binding) {
            if hk.id() == hotkey_id {
                return Some(HotkeyAction::TurnOffMonitors);
            }
        }
    }
    for p in profiles {
        if let Some(binding) = &p.hotkey {
            if let Some(hk) = binding_to_hotkey(binding) {
                if hk.id() == hotkey_id {
                    return Some(HotkeyAction::ApplyProfile(p.id.clone()));
                }
            }
        }
    }
    None
}

pub fn binding_to_hotkey(binding: &HotkeyBinding) -> Option<HotKey> {
    let code = parse_key_code(&binding.key)?;
    let mut mods = Modifiers::empty();
    if binding.ctrl {
        mods |= Modifiers::CONTROL;
    }
    if binding.alt {
        mods |= Modifiers::ALT;
    }
    if binding.shift {
        mods |= Modifiers::SHIFT;
    }
    if binding.super_key {
        mods |= Modifiers::SUPER;
    }
    let mods_opt = if mods.is_empty() { None } else { Some(mods) };
    Some(HotKey::new(mods_opt, code))
}

pub fn parse_key_code(key: &str) -> Option<Code> {
    match key {
        "Digit0" => Some(Code::Digit0),
        "Digit1" => Some(Code::Digit1),
        "Digit2" => Some(Code::Digit2),
        "Digit3" => Some(Code::Digit3),
        "Digit4" => Some(Code::Digit4),
        "Digit5" => Some(Code::Digit5),
        "Digit6" => Some(Code::Digit6),
        "Digit7" => Some(Code::Digit7),
        "Digit8" => Some(Code::Digit8),
        "Digit9" => Some(Code::Digit9),
        "KeyA" => Some(Code::KeyA),
        "KeyB" => Some(Code::KeyB),
        "KeyC" => Some(Code::KeyC),
        "KeyD" => Some(Code::KeyD),
        "KeyE" => Some(Code::KeyE),
        "KeyF" => Some(Code::KeyF),
        "KeyG" => Some(Code::KeyG),
        "KeyH" => Some(Code::KeyH),
        "KeyI" => Some(Code::KeyI),
        "KeyJ" => Some(Code::KeyJ),
        "KeyK" => Some(Code::KeyK),
        "KeyL" => Some(Code::KeyL),
        "KeyM" => Some(Code::KeyM),
        "KeyN" => Some(Code::KeyN),
        "KeyO" => Some(Code::KeyO),
        "KeyP" => Some(Code::KeyP),
        "KeyQ" => Some(Code::KeyQ),
        "KeyR" => Some(Code::KeyR),
        "KeyS" => Some(Code::KeyS),
        "KeyT" => Some(Code::KeyT),
        "KeyU" => Some(Code::KeyU),
        "KeyV" => Some(Code::KeyV),
        "KeyW" => Some(Code::KeyW),
        "KeyX" => Some(Code::KeyX),
        "KeyY" => Some(Code::KeyY),
        "KeyZ" => Some(Code::KeyZ),
        "F1" => Some(Code::F1),
        "F2" => Some(Code::F2),
        "F3" => Some(Code::F3),
        "F4" => Some(Code::F4),
        "F5" => Some(Code::F5),
        "F6" => Some(Code::F6),
        "F7" => Some(Code::F7),
        "F8" => Some(Code::F8),
        "F9" => Some(Code::F9),
        "F10" => Some(Code::F10),
        "F11" => Some(Code::F11),
        "F12" => Some(Code::F12),
        "F13" => Some(Code::F13),
        "F14" => Some(Code::F14),
        "F15" => Some(Code::F15),
        "F16" => Some(Code::F16),
        "F17" => Some(Code::F17),
        "F18" => Some(Code::F18),
        "F19" => Some(Code::F19),
        "F20" => Some(Code::F20),
        "F21" => Some(Code::F21),
        "F22" => Some(Code::F22),
        "F23" => Some(Code::F23),
        "F24" => Some(Code::F24),
        "Numpad0" => Some(Code::Numpad0),
        "Numpad1" => Some(Code::Numpad1),
        "Numpad2" => Some(Code::Numpad2),
        "Numpad3" => Some(Code::Numpad3),
        "Numpad4" => Some(Code::Numpad4),
        "Numpad5" => Some(Code::Numpad5),
        "Numpad6" => Some(Code::Numpad6),
        "Numpad7" => Some(Code::Numpad7),
        "Numpad8" => Some(Code::Numpad8),
        "Numpad9" => Some(Code::Numpad9),
        "NumpadAdd" => Some(Code::NumpadAdd),
        "NumpadSubtract" => Some(Code::NumpadSubtract),
        "NumpadMultiply" => Some(Code::NumpadMultiply),
        "NumpadDivide" => Some(Code::NumpadDivide),
        "NumpadDecimal" => Some(Code::NumpadDecimal),
        "Space" => Some(Code::Space),
        "Tab" => Some(Code::Tab),
        "Enter" => Some(Code::Enter),
        "Backspace" => Some(Code::Backspace),
        "Insert" => Some(Code::Insert),
        "Delete" => Some(Code::Delete),
        "Home" => Some(Code::Home),
        "End" => Some(Code::End),
        "PageUp" => Some(Code::PageUp),
        "PageDown" => Some(Code::PageDown),
        "ArrowUp" => Some(Code::ArrowUp),
        "ArrowDown" => Some(Code::ArrowDown),
        "ArrowLeft" => Some(Code::ArrowLeft),
        "ArrowRight" => Some(Code::ArrowRight),
        "PrintScreen" => Some(Code::PrintScreen),
        "ScrollLock" => Some(Code::ScrollLock),
        "Pause" => Some(Code::Pause),
        "CapsLock" => Some(Code::CapsLock),
        "NumLock" => Some(Code::NumLock),
        "Backquote" => Some(Code::Backquote),
        "Minus" => Some(Code::Minus),
        "Equal" => Some(Code::Equal),
        "BracketLeft" => Some(Code::BracketLeft),
        "BracketRight" => Some(Code::BracketRight),
        "Semicolon" => Some(Code::Semicolon),
        "Quote" => Some(Code::Quote),
        "Comma" => Some(Code::Comma),
        "Period" => Some(Code::Period),
        "Slash" => Some(Code::Slash),
        "Backslash" => Some(Code::Backslash),
        "AudioVolumeMute" => Some(Code::AudioVolumeMute),
        "AudioVolumeDown" => Some(Code::AudioVolumeDown),
        "AudioVolumeUp" => Some(Code::AudioVolumeUp),
        "MediaTrackNext" => Some(Code::MediaTrackNext),
        "MediaTrackPrevious" => Some(Code::MediaTrackPrevious),
        "MediaStop" => Some(Code::MediaStop),
        "MediaPlayPause" => Some(Code::MediaPlayPause),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_keys() {
        let binding = HotkeyBinding {
            ctrl: true,
            alt: true,
            shift: false,
            super_key: false,
            key: "Digit1".to_string(),
        };
        assert!(binding_to_hotkey(&binding).is_some());

        let f_key = HotkeyBinding {
            ctrl: true,
            alt: false,
            shift: true,
            super_key: false,
            key: "F9".to_string(),
        };
        assert!(binding_to_hotkey(&f_key).is_some());

        for k in [
            "End",
            "Insert",
            "Delete",
            "F13",
            "F20",
            "F24",
            "NumpadAdd",
            "PrintScreen",
            "MediaPlayPause",
        ] {
            assert!(parse_key_code(k).is_some(), "Expected {k} to parse");
        }
    }

    #[test]
    fn hotkey_manager_registers_and_cleans_up() {
        let mut mgr = HotkeyManager::new().expect("HotkeyManager should initialize");
        let settings = AppSettings {
            turn_off_hotkey: Some(HotkeyBinding {
                ctrl: true,
                alt: true,
                shift: false,
                super_key: false,
                key: "F12".to_string(),
            }),
            ..Default::default()
        };
        let warnings = mgr.sync_all(&[], &settings);
        assert!(warnings.is_empty(), "Unexpected hotkey warnings: {:?}", warnings);
        let clear_warnings = mgr.sync_all(&[], &AppSettings::default());
        assert!(clear_warnings.is_empty());
    }
}
