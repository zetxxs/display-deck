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

pub fn is_high_priority_enabled() -> bool {
    is_task_scheduler_enabled()
}

pub fn is_enabled() -> bool {
    is_registry_enabled() || is_task_scheduler_enabled()
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn build_high_priority_task_xml(exe_path: &str) -> String {
    let escaped = xml_escape(exe_path);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\r\n\
<Task version=\"1.2\" xmlns=\"http://schemas.microsoft.com/windows/2004/02/mit/task\">\r\n\
  <RegistrationInfo>\r\n\
    <Description>DisplayDeck high-priority startup</Description>\r\n\
  </RegistrationInfo>\r\n\
  <Triggers>\r\n\
    <LogonTrigger>\r\n\
      <Enabled>true</Enabled>\r\n\
    </LogonTrigger>\r\n\
  </Triggers>\r\n\
  <Principals>\r\n\
    <Principal id=\"Author\">\r\n\
      <LogonType>InteractiveToken</LogonType>\r\n\
      <RunLevel>HighestAvailable</RunLevel>\r\n\
    </Principal>\r\n\
  </Principals>\r\n\
  <Settings>\r\n\
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>\r\n\
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>\r\n\
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>\r\n\
    <AllowHardTerminate>true</AllowHardTerminate>\r\n\
    <StartWhenAvailable>true</StartWhenAvailable>\r\n\
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>\r\n\
    <AllowStartOnDemand>true</AllowStartOnDemand>\r\n\
    <Enabled>true</Enabled>\r\n\
    <Hidden>false</Hidden>\r\n\
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>\r\n\
    <Priority>4</Priority>\r\n\
  </Settings>\r\n\
  <Actions Context=\"Author\">\r\n\
    <Exec>\r\n\
      <Command>{escaped}</Command>\r\n\
      <Arguments>--minimized</Arguments>\r\n\
    </Exec>\r\n\
  </Actions>\r\n\
</Task>\r\n"
    )
}

pub fn install_high_priority_task_now() -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
    let xml = build_high_priority_task_xml(&exe.to_string_lossy());
    let mut bytes = Vec::with_capacity(2 + xml.len() * 2);
    bytes.extend_from_slice(&0xFEFFu16.to_le_bytes());
    for unit in xml.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }

    let xml_path = std::env::temp_dir().join("display-deck-autostart.xml");
    std::fs::write(&xml_path, &bytes)
        .map_err(|e| format!("No se pudo escribir el XML de tarea: {e}"))?;

    let output = Command::new("schtasks.exe")
        .args([
            "/Create",
            "/TN",
            TASK_NAME,
            "/XML",
            &xml_path.to_string_lossy(),
            "/F",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let _ = std::fs::remove_file(&xml_path);

    match output {
        Ok(o) if o.status.success() => {
            let _ = delete_registry_run();
            Ok(())
        }
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr).trim().to_string();
            let out = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let detail = if !err.is_empty() { err } else { out };
            Err(if detail.is_empty() {
                "Windows rechazó crear la tarea prioritaria".to_string()
            } else {
                format!("No se pudo crear la tarea prioritaria: {detail}")
            })
        }
        Err(e) => Err(format!("No se pudo ejecutar schtasks.exe: {e}")),
    }
}

pub fn remove_high_priority_task_now() -> Result<(), String> {
    if !is_task_scheduler_enabled() {
        return Ok(());
    }
    let output = Command::new("schtasks.exe")
        .args(["/Delete", "/TN", TASK_NAME, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("No se pudo ejecutar schtasks.exe: {e}"))?;

    if output.status.success() || !is_task_scheduler_enabled() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            "No se pudo eliminar la tarea prioritaria".to_string()
        } else {
            format!("No se pudo eliminar la tarea prioritaria: {err}")
        })
    }
}

fn run_self_elevated(arg: &str) -> Result<(), String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;

    let exe = std::env::current_exe()
        .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
    let verb = to_wide_null("runas");
    let file = to_wide_null(&exe.to_string_lossy());
    let params = to_wide_null(arg);

    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };

    unsafe {
        if ShellExecuteExW(&mut sei).is_err() {
            return Err("Se cancelaron o denegaron los permisos de administrador (UAC)".to_string());
        }
        if sei.hProcess.0.is_null() {
            return Err("No se pudo iniciar el proceso elevado".to_string());
        }
        let _ = WaitForSingleObject(sei.hProcess, 30_000);
        let mut exit_code: u32 = 1;
        let _ = GetExitCodeProcess(sei.hProcess, &mut exit_code);
        let _ = CloseHandle(sei.hProcess);
        if exit_code == 0 {
            Ok(())
        } else {
            Err(format!(
                "La configuración de administrador falló (código {exit_code})"
            ))
        }
    }
}

pub fn set_high_priority_enabled(enable: bool) -> Result<(), String> {
    if enable {
        if install_high_priority_task_now().is_ok() {
            return Ok(());
        }
        run_self_elevated("--install-high-priority-autostart")
    } else {
        if remove_high_priority_task_now().is_err() {
            run_self_elevated("--remove-high-priority-autostart")?;
        }
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
        let command = format!("\"{}\" --minimized", exe.display());
        let _ = set_registry_run(&command);
        Ok(())
    }
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    if enable {
        if is_task_scheduler_enabled() {
            return Ok(());
        }
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo obtener la ruta del ejecutable: {e}"))?;
        let command = format!("\"{}\" --minimized", exe.display());
        set_registry_run(&command)
    } else {
        let _ = delete_registry_run();
        if is_task_scheduler_enabled() && remove_high_priority_task_now().is_err() {
            run_self_elevated("--remove-high-priority-autostart")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_xml_contains_high_priority_and_escapes_path() {
        let xml = build_high_priority_task_xml(r"C:\Apps\A&B <Test>\display-deck.exe");
        assert!(xml.contains("<RunLevel>HighestAvailable</RunLevel>"));
        assert!(xml.contains("<Priority>4</Priority>"));
        assert!(xml.contains("<LogonTrigger>"));
        assert!(xml.contains("<Arguments>--minimized</Arguments>"));
        assert!(xml.contains(r"C:\Apps\A&amp;B &lt;Test&gt;\display-deck.exe"));
    }
}
