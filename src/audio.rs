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
            devices.push(AudioDevice {
                id,
                name,
                is_default,
            });
        }
    }
    devices
}

pub fn set_default_playback_device(device_id: &str) -> Result<(), String> {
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

        for role in [eConsole, eMultimedia, eCommunications] {
            let hr = policy.set_default_endpoint(PCWSTR(wide_id.as_ptr()), role);
            if hr.is_err() {
                return Err(format!("No se pudo cambiar la salida de audio (HRESULT 0x{:08X})", hr.0));
            }
        }
    }
    Ok(())
}
