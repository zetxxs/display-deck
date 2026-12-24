// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows::core::{interface, IUnknown, IUnknown_Vtbl, GUID, HRESULT, PCWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{
    eCommunications, eConsole, eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator,
    DEVICE_STATE_ACTIVE, ERole,
};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
    STGM_READ,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub is_default_communications: bool,
}

const CLSID_POLICY_CONFIG_CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);

#[interface("f8679f50-850a-41cf-9c72-430f290290c8")]
unsafe trait IPolicyConfig: IUnknown {
    fn get_mix_format(&self, psz_device_name: PCWSTR, pp_format: *mut *mut core::ffi::c_void) -> HRESULT;
    fn get_device_format(&self, psz_device_name: PCWSTR, b_default: i32, pp_format: *mut *mut core::ffi::c_void) -> HRESULT;
    fn reset_device_format(&self, psz_device_name: PCWSTR) -> HRESULT;
    fn set_device_format(&self, psz_device_name: PCWSTR, p_endpoint_format: *const core::ffi::c_void, mix_format: *const core::ffi::c_void) -> HRESULT;
    fn get_processing_period(&self, psz_device_name: PCWSTR, b_default: i32, pmft_default_period: *mut i64, pmft_min_period: *mut i64) -> HRESULT;
    fn set_processing_period(&self, psz_device_name: PCWSTR, pmft_period: *const i64) -> HRESULT;
    fn get_share_mode(&self, psz_device_name: PCWSTR, p_mode: *mut core::ffi::c_void) -> HRESULT;
    fn set_share_mode(&self, psz_device_name: PCWSTR, mode: *const core::ffi::c_void) -> HRESULT;
    fn get_property_value(&self, psz_device_name: PCWSTR, b_fx_store: i32, key: *const core::ffi::c_void, pv: *mut core::ffi::c_void) -> HRESULT;
    fn set_property_value(&self, psz_device_name: PCWSTR, b_fx_store: i32, key: *const core::ffi::c_void, pv: *const core::ffi::c_void) -> HRESULT;
    fn set_default_endpoint(&self, psz_device_name: PCWSTR, role: ERole) -> HRESULT;
    fn set_endpoint_visibility(&self, psz_device_name: PCWSTR, b_visible: i32) -> HRESULT;
}

pub fn list_playback_devices() -> Vec<AudioDevice> {
    let mut devices = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let Ok(enumerator): Result<IMMDeviceEnumerator, _> =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return devices;
        };

        let default_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .ok()
            .and_then(|d| d.GetId().ok())
            .and_then(|pw| {
                let s = pw.to_string().ok();
                CoTaskMemFree(Some(pw.as_ptr() as *const _));
                s
            });

        let default_comm_id = enumerator
            .GetDefaultAudioEndpoint(eRender, eCommunications)
            .ok()
            .and_then(|d| d.GetId().ok())
            .and_then(|pw| {
                let s = pw.to_string().ok();
                CoTaskMemFree(Some(pw.as_ptr() as *const _));
                s
            });

        let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else {
            return devices;
        };
        let count = collection.GetCount().unwrap_or(0);

        for i in 0..count {
            let Ok(dev) = collection.Item(i) else {
                continue;
            };
            let Ok(pw_id) = dev.GetId() else {
                continue;
            };
            let id = pw_id.to_string().unwrap_or_default();
            CoTaskMemFree(Some(pw_id.as_ptr() as *const _));
            if id.is_empty() {
                continue;
            }

            let name = dev
                .OpenPropertyStore(STGM_READ)
                .ok()
                .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName).ok())
                .and_then(|prop| {
                    PropVariantToStringAlloc(&prop).ok().map(|pw_name| {
                        let s = pw_name.to_string().unwrap_or_default();
                        CoTaskMemFree(Some(pw_name.as_ptr() as *const _));
                        s
                    })
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Dispositivo de audio".to_string());

            let is_default = default_id.as_deref() == Some(id.as_str());
            let is_default_communications = default_comm_id.as_deref() == Some(id.as_str());
            devices.push(AudioDevice {
                id,
                name,
                is_default,
                is_default_communications,
            });
        }
    }
    devices
}

fn set_endpoint_roles(device_id: &str, roles: &[ERole]) -> Result<(), String> {
    if device_id.is_empty() {
        return Ok(());
    }
    let wide_id: Vec<u16> = OsStr::new(device_id)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let policy: IPolicyConfig = CoCreateInstance(&CLSID_POLICY_CONFIG_CLIENT, None, CLSCTX_ALL)
            .map_err(|e| format!("No se pudo inicializar IPolicyConfig: {e}"))?;

        for &role in roles {
            let hr = policy.set_default_endpoint(PCWSTR(wide_id.as_ptr()), role);
            if hr.is_err() {
                return Err(format!("No se pudo cambiar la salida de audio (HRESULT 0x{:08X})", hr.0));
            }
        }
    }
    Ok(())
}

pub fn set_default_playback_device(device_id: &str) -> Result<(), String> {
    set_endpoint_roles(device_id, &[eConsole, eMultimedia])
}

pub fn set_default_communications_device(device_id: &str) -> Result<(), String> {
    set_endpoint_roles(device_id, &[eCommunications])
}

pub fn set_all_playback_roles(device_id: &str) -> Result<(), String> {
    set_endpoint_roles(device_id, &[eConsole, eMultimedia, eCommunications])
}

pub fn apply_profile_audio(
    default_device_id: Option<&str>,
    comm_device_id: Option<&str>,
) -> Result<(), String> {
    let default_id = default_device_id.filter(|id| !id.is_empty());
    let comm_id = comm_device_id.filter(|id| !id.is_empty());
    match (default_id, comm_id) {
        (Some(def), Some(comm)) => {
            set_default_playback_device(def)?;
            set_default_communications_device(comm)?;
        }
        (Some(def), None) => {
            set_all_playback_roles(def)?;
        }
        (None, Some(comm)) => {
            set_default_communications_device(comm)?;
        }
        (None, None) => {}
    }
    Ok(())
}

pub fn needs_audio_sync(
    devices: &[AudioDevice],
    desired_default: Option<&str>,
    desired_comm: Option<&str>,
) -> bool {
    let def_id = desired_default.filter(|id| !id.is_empty());
    let comm_id = desired_comm.filter(|id| !id.is_empty());
    if def_id.is_none() && comm_id.is_none() {
        return false;
    }

    if let Some(id) = def_id {
        if let Some(dev) = devices.iter().find(|d| d.id == id) {
            if !dev.is_default {
                return true;
            }
            if comm_id.is_none() && !dev.is_default_communications {
                return true;
            }
        }
    }

    if let Some(id) = comm_id {
        if let Some(dev) = devices.iter().find(|d| d.id == id) {
            if !dev.is_default_communications {
                return true;
            }
        }
    }

    false
}

pub fn ensure_profile_audio(
    default_device_id: Option<&str>,
    comm_device_id: Option<&str>,
) -> Result<bool, String> {
    let devices = list_playback_devices();
    if !needs_audio_sync(&devices, default_device_id, comm_device_id) {
        return Ok(false);
    }
    apply_profile_audio(default_device_id, comm_device_id)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_profile_audio_none_is_noop() {
        assert!(apply_profile_audio(None, None).is_ok());
        assert!(apply_profile_audio(Some(""), Some("")).is_ok());
    }

    #[test]
    fn list_playback_devices_runs_cleanly() {
        let devices = list_playback_devices();
        let default_count = devices.iter().filter(|d| d.is_default).count();
        let comm_count = devices.iter().filter(|d| d.is_default_communications).count();
        assert!(default_count <= 1);
        assert!(comm_count <= 1);
        for d in &devices {
            if d.is_default || d.is_default_communications {
                println!(
                    "Detected audio endpoint: name='{}', default={}, comm={}",
                    d.name, d.is_default, d.is_default_communications
                );
            }
        }
    }

    #[test]
    fn needs_audio_sync_detects_mismatches() {
        let devices = vec![
            AudioDevice {
                id: "speakers".to_string(),
                name: "Speakers".to_string(),
                is_default: true,
                is_default_communications: true,
            },
            AudioDevice {
                id: "headphones".to_string(),
                name: "Headphones".to_string(),
                is_default: false,
                is_default_communications: false,
            },
        ];

        assert!(!needs_audio_sync(&devices, None, None));
        assert!(!needs_audio_sync(&devices, Some("speakers"), None));
        assert!(needs_audio_sync(&devices, Some("headphones"), None));
        assert!(needs_audio_sync(&devices, Some("speakers"), Some("headphones")));
        assert!(!needs_audio_sync(&devices, Some("missing-dev"), None));
    }
}
