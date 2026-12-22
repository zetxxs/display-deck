// SPDX-License-Identifier: GPL-3.0-or-later

use crate::profile::{AppSettings, UpdateCheckFrequency};
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use windows::core::PCWSTR;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpCrackUrl, WinHttpOpen, WinHttpOpenRequest,
    WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, URL_COMPONENTS, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
    WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
};

pub const REPO_OWNER: &str = "zetxxs";
pub const REPO_NAME: &str = "display-deck";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag_name: String,
    pub html_url: String,
    pub download_url: Option<String>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCheckResult {
    pub latest: Option<ReleaseInfo>,
    pub is_newer: bool,
}

fn parse_semver(s: &str) -> (u64, u64, u64) {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let main_part = clean.split(['-', '+']).next().unwrap_or("");
    let mut parts = main_part.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    parse_semver(candidate) > parse_semver(current)
}

pub fn should_auto_check(settings: &AppSettings, now_unix: u64) -> bool {
    if !settings.auto_check_updates {
        return false;
    }
    match settings.update_check_frequency {
        UpdateCheckFrequency::Never => false,
        UpdateCheckFrequency::OnStartup => true,
        UpdateCheckFrequency::Daily => now_unix >= settings.last_update_check_unix.saturating_add(86_400),
        UpdateCheckFrequency::Weekly => now_unix >= settings.last_update_check_unix.saturating_add(604_800),
    }
}

pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let mut old_os = exe.as_os_str().to_os_string();
        old_os.push(".old");
        let old_path = PathBuf::from(old_os);
        if old_path.exists() {
            let _ = fs::remove_file(old_path);
        }
    }
}

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

pub fn http_get_bytes(url: &str, accept: Option<&str>) -> Result<Vec<u8>, String> {
    let url_w = to_wide_null(url);
    let mut host_buf = [0u16; 256];
    let mut path_buf = [0u16; 2048];
    let mut extra_buf = [0u16; 1024];
    let mut comps = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host_buf.as_mut_ptr()),
        dwHostNameLength: host_buf.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path_buf.as_mut_ptr()),
        dwUrlPathLength: path_buf.len() as u32,
        lpszExtraInfo: windows::core::PWSTR(extra_buf.as_mut_ptr()),
        dwExtraInfoLength: extra_buf.len() as u32,
        ..Default::default()
    };

    unsafe {
        WinHttpCrackUrl(&url_w[..url_w.len() - 1], 0, &mut comps)
            .map_err(|e| format!("URL inválida: {e}"))?;

        let host_len = comps.dwHostNameLength as usize;
        let path_len = comps.dwUrlPathLength as usize;
        let extra_len = comps.dwExtraInfoLength as usize;

        let host = String::from_utf16_lossy(&host_buf[..host_len]);
        let mut full_path = String::from_utf16_lossy(&path_buf[..path_len]);
        if extra_len > 0 {
            full_path.push_str(&String::from_utf16_lossy(&extra_buf[..extra_len]));
        }
        if full_path.is_empty() {
            full_path.push('/');
        }

        let agent_w = to_wide_null(&format!("DisplayDeck/{CURRENT_VERSION}"));
        let session = WinHttpOpen(
            PCWSTR(agent_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen falló".to_string());
        }

        struct HandleGuard(*mut core::ffi::c_void);
        impl Drop for HandleGuard {
            fn drop(&mut self) {
                if !self.0.is_null() {
                    unsafe {
                        let _ = WinHttpCloseHandle(self.0);
                    }
                }
            }
        }
        let _sess_guard = HandleGuard(session);

        let host_w = to_wide_null(&host);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), comps.nPort, 0);
        if conn.is_null() {
            return Err(format!("No se pudo conectar a {host}"));
        }
        let _conn_guard = HandleGuard(conn);

        let verb_w = to_wide_null("GET");
        let path_w = to_wide_null(&full_path);
        let flags = if comps.nPort == 443 || url.starts_with("https://") {
            WINHTTP_FLAG_SECURE
        } else {
            windows::Win32::Networking::WinHttp::WINHTTP_OPEN_REQUEST_FLAGS(0)
        };
        let req = WinHttpOpenRequest(
            conn,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            flags,
        );
        if req.is_null() {
            return Err("WinHttpOpenRequest falló".to_string());
        }
        let _req_guard = HandleGuard(req);

        let headers_str = match accept {
            Some(a) => format!("Accept: {a}\r\nUser-Agent: DisplayDeck/{CURRENT_VERSION}\r\n"),
            None => format!("User-Agent: DisplayDeck/{CURRENT_VERSION}\r\n"),
        };
        let headers_w = to_wide_null(&headers_str);

        WinHttpSendRequest(
            req,
            Some(&headers_w[..headers_w.len() - 1]),
            None,
            0,
            0,
            0,
        )
        .map_err(|e| format!("Error de red al enviar solicitud: {e}"))?;

        WinHttpReceiveResponse(req, std::ptr::null_mut())
            .map_err(|e| format!("Error al recibir respuesta: {e}"))?;

        let mut status_code: u32 = 0;
        let mut status_size = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status_code as *mut u32).cast()),
            &mut status_size,
            std::ptr::null_mut(),
        )
        .map_err(|e| format!("No se pudo leer estado HTTP: {e}"))?;

        if status_code != 200 {
            return Err(format!("HTTP {status_code}"));
        }

        let mut body = Vec::new();
        loop {
            let mut avail: u32 = 0;
            WinHttpQueryDataAvailable(req, &mut avail)
                .map_err(|e| format!("Error leyendo datos: {e}"))?;
            if avail == 0 {
                break;
            }
            let mut chunk = vec![0u8; avail as usize];
            let mut read: u32 = 0;
            WinHttpReadData(req, chunk.as_mut_ptr().cast(), avail, &mut read)
                .map_err(|e| format!("Error al descargar cuerpo: {e}"))?;
            if read == 0 {
                break;
            }
            chunk.truncate(read as usize);
            body.extend_from_slice(&chunk);
        }

        Ok(body)
    }
}

pub fn parse_latest_release_from_json(bytes: &[u8]) -> Result<Option<ReleaseInfo>, String> {
    let val: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("JSON inválido: {e}"))?;

    let items: Vec<&serde_json::Value> = if let Some(arr) = val.as_array() {
        arr.iter().collect()
    } else if val.is_object() {
        vec![&val]
    } else {
        return Ok(None);
    };

    let mut best: Option<(u64, u64, u64, ReleaseInfo)> = None;
    for item in items {
        if item.get("draft").and_then(|d| d.as_bool()).unwrap_or(false) {
            continue;
        }
        let tag_name = item
            .get("tag_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if tag_name.is_empty() {
            continue;
        }
        let version = tag_name.trim_start_matches(['v', 'V']).to_string();
        let html_url = item
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let notes = item
            .get("body")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let download_url = item
            .get("assets")
            .and_then(|a| a.as_array())
            .and_then(|assets| {
                assets.iter().find_map(|asset| {
                    let name = asset.get("name").and_then(|n| n.as_str())?;
                    if name.eq_ignore_ascii_case("display-deck.exe") {
                        asset
                            .get("browser_download_url")
                            .and_then(|u| u.as_str())
                            .map(|s| s.to_string())
                    } else {
                        None
                    }
                })
            });

        let sv = parse_semver(&version);
        let info = ReleaseInfo {
            version,
            tag_name,
            html_url,
            download_url,
            notes,
        };
        let replace = match &best {
            None => true,
            Some((b0, b1, b2, _)) => sv > (*b0, *b1, *b2),
        };
        if replace {
            best = Some((sv.0, sv.1, sv.2, info));
        }
    }

    Ok(best.map(|(_, _, _, info)| info))
}

pub fn extract_tag_from_redirect_url(location: &str) -> Option<String> {
    let trimmed = location.trim();
    let idx = trimmed.find("/releases/tag/")?;
    let after = &trimmed[idx + "/releases/tag/".len()..];
    let tag = after
        .split(['?', '#', '/'])
        .next()
        .unwrap_or("")
        .trim();
    if tag.is_empty() {
        None
    } else {
        Some(tag.to_string())
    }
}

fn check_latest_via_redirect() -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/latest");
    let url_w = to_wide_null(&url);
    let mut host_buf = [0u16; 256];
    let mut path_buf = [0u16; 2048];
    let mut comps = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host_buf.as_mut_ptr()),
        dwHostNameLength: host_buf.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path_buf.as_mut_ptr()),
        dwUrlPathLength: path_buf.len() as u32,
        ..Default::default()
    };

    unsafe {
        WinHttpCrackUrl(&url_w[..url_w.len() - 1], 0, &mut comps)
            .map_err(|e| format!("URL inválida: {e}"))?;

        let host = String::from_utf16_lossy(&host_buf[..comps.dwHostNameLength as usize]);
        let full_path = String::from_utf16_lossy(&path_buf[..comps.dwUrlPathLength as usize]);

        let agent_w = to_wide_null(&format!("DisplayDeck/{CURRENT_VERSION}"));
        let session = WinHttpOpen(
            PCWSTR(agent_w.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen falló".to_string());
        }

        struct HandleGuard(*mut core::ffi::c_void);
        impl Drop for HandleGuard {
            fn drop(&mut self) {
                if !self.0.is_null() {
                    unsafe {
                        let _ = WinHttpCloseHandle(self.0);
                    }
                }
            }
        }
        let _sess_guard = HandleGuard(session);

        let host_w = to_wide_null(&host);
        let conn = WinHttpConnect(session, PCWSTR(host_w.as_ptr()), comps.nPort, 0);
        if conn.is_null() {
            return Err(format!("No se pudo conectar a {host}"));
        }
        let _conn_guard = HandleGuard(conn);

        let verb_w = to_wide_null("HEAD");
        let path_w = to_wide_null(&full_path);
        let req = WinHttpOpenRequest(
            conn,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            return Err("WinHttpOpenRequest falló".to_string());
        }
        let _req_guard = HandleGuard(req);

        let policy_bytes = WINHTTP_OPTION_REDIRECT_POLICY_NEVER.to_ne_bytes();
        let _ = WinHttpSetOption(Some(req), WINHTTP_OPTION_REDIRECT_POLICY, Some(&policy_bytes));

        let headers_w = to_wide_null(&format!("User-Agent: DisplayDeck/{CURRENT_VERSION}\r\n"));
        WinHttpSendRequest(req, Some(&headers_w[..headers_w.len() - 1]), None, 0, 0, 0)
            .map_err(|e| format!("Error de red: {e}"))?;

        WinHttpReceiveResponse(req, std::ptr::null_mut())
            .map_err(|e| format!("Error de respuesta: {e}"))?;

        let mut status_code: u32 = 0;
        let mut status_size = std::mem::size_of::<u32>() as u32;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut status_code as *mut u32).cast()),
            &mut status_size,
            std::ptr::null_mut(),
        )
        .map_err(|e| format!("No se pudo leer estado HTTP: {e}"))?;

        if !matches!(status_code, 301 | 302 | 303 | 307 | 308) {
            return Ok(None);
        }

        let mut loc_buf = [0u16; 1024];
        let mut loc_bytes = (loc_buf.len() * std::mem::size_of::<u16>()) as u32;
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_LOCATION,
            PCWSTR::null(),
            Some(loc_buf.as_mut_ptr().cast()),
            &mut loc_bytes,
            std::ptr::null_mut(),
        )
        .map_err(|e| format!("No se pudo leer Location: {e}"))?;

        let loc_len = (loc_bytes as usize / 2).min(loc_buf.len());
        let location = String::from_utf16_lossy(&loc_buf[..loc_len])
            .trim_end_matches('\0')
            .to_string();

        let Some(tag) = extract_tag_from_redirect_url(&location) else {
            return Ok(None);
        };
        let version = tag.trim_start_matches(['v', 'V']).to_string();
        let html_url = format!("https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/tag/{tag}");
        let download_url = Some(format!(
            "https://github.com/{REPO_OWNER}/{REPO_NAME}/releases/download/{tag}/display-deck.exe"
        ));

        Ok(Some(ReleaseInfo {
            version,
            tag_name: tag,
            html_url,
            download_url,
            notes: String::new(),
        }))
    }
}

pub fn check_for_update() -> Result<UpdateCheckResult, String> {
    if let Ok(Some(latest)) = check_latest_via_redirect() {
        let is_newer = is_newer_version(CURRENT_VERSION, &latest.version);
        return Ok(UpdateCheckResult {
            latest: Some(latest),
            is_newer,
        });
    }

    let api_url =
        format!("https://api.github.com/repos/{REPO_OWNER}/{REPO_NAME}/releases?per_page=10");
    let bytes = http_get_bytes(&api_url, Some("application/vnd.github+json"))?;
    let latest = parse_latest_release_from_json(&bytes)?;
    let is_newer = latest
        .as_ref()
        .is_some_and(|r| is_newer_version(CURRENT_VERSION, &r.version));
    Ok(UpdateCheckResult { latest, is_newer })
}

pub fn download_and_install(download_url: &str) -> Result<PathBuf, String> {
    let bytes = http_get_bytes(download_url, Some("application/octet-stream"))?;
    if bytes.len() < 100_000 || &bytes[..2] != b"MZ" {
        return Err("El archivo descargado no es un ejecutable válido".to_string());
    }

    let current_exe =
        std::env::current_exe().map_err(|e| format!("No se pudo ubicar el ejecutable: {e}"))?;

    let mut new_os = current_exe.as_os_str().to_os_string();
    new_os.push(".new");
    let new_path = PathBuf::from(new_os);

    let mut old_os = current_exe.as_os_str().to_os_string();
    old_os.push(".old");
    let old_path = PathBuf::from(old_os);

    fs::write(&new_path, &bytes).map_err(|e| format!("No se pudo escribir la actualización: {e}"))?;

    if old_path.exists() {
        let _ = fs::remove_file(&old_path);
    }

    fs::rename(&current_exe, &old_path)
        .map_err(|e| format!("No se pudo reemplazar el ejecutable actual: {e}"))?;

    if let Err(e) = fs::rename(&new_path, &current_exe) {
        let _ = fs::rename(&old_path, &current_exe);
        return Err(format!("No se pudo activar la nueva versión: {e}"));
    }

    Ok(current_exe)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_newer_version_compares_semver_cleanly() {
        assert!(is_newer_version("0.2.0", "0.2.1"));
        assert!(is_newer_version("0.2.0", "v0.3.0"));
        assert!(is_newer_version("0.2.0", "1.0.0"));
        assert!(!is_newer_version("0.2.0", "0.2.0"));
        assert!(!is_newer_version("0.2.0", "v0.1.9"));
    }

    #[test]
    fn should_auto_check_respects_frequency() {
        let mut s = AppSettings {
            auto_check_updates: false,
            ..Default::default()
        };
        assert!(!should_auto_check(&s, 2_000_000));

        s.auto_check_updates = true;
        s.update_check_frequency = UpdateCheckFrequency::Never;
        assert!(!should_auto_check(&s, 2_000_000));

        s.update_check_frequency = UpdateCheckFrequency::OnStartup;
        s.last_update_check_unix = 2_000_000;
        assert!(should_auto_check(&s, 2_000_000));

        s.update_check_frequency = UpdateCheckFrequency::Daily;
        s.last_update_check_unix = 1_000_000;
        assert!(!should_auto_check(&s, 1_050_000));
        assert!(should_auto_check(&s, 1_086_400));

        s.update_check_frequency = UpdateCheckFrequency::Weekly;
        assert!(!should_auto_check(&s, 1_500_000));
        assert!(should_auto_check(&s, 1_604_800));
    }

    #[test]
    fn parse_latest_release_ignores_drafts_and_picks_highest_semver() {
        let json = br#"[
            {"tag_name": "v0.9.0", "draft": true, "html_url": "https://example.com/draft", "assets": []},
            {"tag_name": "v0.2.0", "draft": false, "html_url": "https://example.com/0.2.0", "assets": []},
            {"tag_name": "v0.3.1", "draft": false, "html_url": "https://example.com/0.3.1", "body": "Notes", "assets": [
                {"name": "display-deck.exe", "browser_download_url": "https://example.com/display-deck.exe"}
            ]}
        ]"#;
        let parsed = parse_latest_release_from_json(json)
            .expect("should parse")
            .expect("should find release");
        assert_eq!(parsed.tag_name, "v0.3.1");
        assert_eq!(parsed.version, "0.3.1");
        assert_eq!(
            parsed.download_url.as_deref(),
            Some("https://example.com/display-deck.exe")
        );
    }

    #[test]
    fn extract_tag_from_redirect_url_parses_tag_cleanly() {
        assert_eq!(
            extract_tag_from_redirect_url("https://github.com/zetxxs/display-deck/releases/tag/v0.2.0"),
            Some("v0.2.0".to_string())
        );
        assert_eq!(
            extract_tag_from_redirect_url("https://github.com/zetxxs/display-deck/releases/tag/v1.0.3/?foo=bar"),
            Some("v1.0.3".to_string())
        );
        assert_eq!(
            extract_tag_from_redirect_url("https://github.com/zetxxs/display-deck/releases"),
            None
        );
    }
}
