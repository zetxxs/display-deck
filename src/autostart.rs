// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};

const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const VALUE_NAME: &str = "DisplayDeck";
const TASK_NAME: &str = "DisplayDeck";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

fn is_registry_enabled() -> bool {
    let subkey = to_wide_null(RUN_KEY);
    let value_name = to_wide_null(VALUE_NAME);
    let mut hkey = HKEY::default();

    unsafe {
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        );
        if status != ERROR_SUCCESS {
            return false;
        }
        let query_status = RegQueryValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            None,
            None,
            None,
            None,
        );
        let _ = RegCloseKey(hkey);
        query_status == ERROR_SUCCESS
    }
}

fn is_task_scheduler_enabled() -> bool {
    Command::new("schtasks.exe")
        .args(["/Query", "/TN", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .is_ok_and(|o| o.status.success())
}

fn delete_registry_run() -> Result<(), String> {
    let subkey = to_wide_null(RUN_KEY);
    let value_name = to_wide_null(VALUE_NAME);
    let mut hkey = HKEY::default();
    unsafe {
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_WRITE,
            &mut hkey,
        );
        if status != ERROR_SUCCESS {
            return Ok(());
        }
        let del_status = RegDeleteValueW(hkey, PCWSTR(value_name.as_ptr()));
        let _ = RegCloseKey(hkey);
        if del_status == ERROR_SUCCESS || del_status.0 == 2 {
            Ok(())
        } else {
            Err(format!(
                "No se pudo quitar el inicio automático (código {})",
                del_status.0
            ))
        }
    }
}

fn set_registry_run(command: &str) -> Result<(), String> {
    let subkey = to_wide_null(RUN_KEY);
    let value_name = to_wide_null(VALUE_NAME);
    let mut hkey = HKEY::default();
    unsafe {
        let status = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_WRITE,
            &mut hkey,
        );
        if status != ERROR_SUCCESS {
            return Err(format!(
                "No se pudo abrir la clave de inicio de Windows (código {})",
                status.0
            ));
        }
        let wide_cmd = to_wide_null(command);
        let byte_len = wide_cmd.len() * std::mem::size_of::<u16>();
        let data = std::slice::from_raw_parts(wide_cmd.as_ptr() as *const u8, byte_len);
        let set_status = RegSetValueExW(
            hkey,
            PCWSTR(value_name.as_ptr()),
            0,
            REG_SZ,
            Some(data),
        );
        let _ = RegCloseKey(hkey);
        if set_status != ERROR_SUCCESS {
            Err(format!(
                "No se pudo registrar el inicio automático (código {})",
                set_status.0
            ))
        } else {
            Ok(())
        }
    }
}

pub fn is_enabled() -> bool {
    is_registry_enabled() || is_task_scheduler_enabled()
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    if enable {
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
        let command = format!("\"{}\" --minimized", exe.display());
        let task_ok = Command::new("schtasks.exe")
            .args([
                "/Create",
                "/TN",
                TASK_NAME,
                "/TR",
                &command,
                "/SC",
                "ONLOGON",
                "/RL",
                "LIMITED",
                "/F",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|o| o.status.success());

        if task_ok {
            let _ = delete_registry_run();
            Ok(())
        } else {
            set_registry_run(&command)
        }
    } else {
        let _ = Command::new("schtasks.exe")
            .args(["/Delete", "/TN", TASK_NAME, "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        delete_registry_run()
    }
}
