// SPDX-License-Identifier: GPL-3.0-or-later

use crate::profile;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MAX_LOG_BYTES: u64 = 256 * 1024;
static LOG_MUTEX: Mutex<()> = Mutex::new(());

pub fn log_path() -> PathBuf {
    profile::app_data_dir().join("display-deck.log")
}

pub fn init() {
    let path = log_path();
    let _ = init_at(&path);

    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info_arg| {
        let loc = info_arg
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown".to_string());
        let msg = if let Some(s) = info_arg.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info_arg.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".to_string()
        };
        error(&format!("PANIC at {loc}: {msg}"));
        prev_hook(info_arg);
    }));

    info(&format!(
        "DisplayDeck v{} started (os={}, arch={})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    ));
}

fn init_at(path: &Path) -> std::io::Result<()> {
    let _guard = LOG_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() > MAX_LOG_BYTES {
            let mut old_os = path.as_os_str().to_os_string();
            old_os.push(".old");
            let old_path = PathBuf::from(old_os);
            let _ = fs::remove_file(&old_path);
            let _ = fs::rename(path, old_path);
        }
    }
    if !path.exists() {
        let _ = fs::write(path, "");
    }
    Ok(())
}

pub fn info(msg: &str) {
    write_line(&log_path(), "INFO", msg);
}

pub fn error(msg: &str) {
    write_line(&log_path(), "ERROR", msg);
}

fn write_line(path: &Path, level: &str, msg: &str) {
    let _guard = LOG_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let ts = profile::now_unix();
        let clean = msg.replace(['\r', '\n'], " ");
        let _ = writeln!(file, "[{ts}] [{level}] {clean}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_and_rotate_log_works() {
        let dir = std::env::temp_dir().join(format!("display_deck_log_test_{}", profile::now_unix()));
        let path = dir.join("display-deck.log");
        init_at(&path).expect("init_at should succeed");
        write_line(&path, "INFO", "hello\nworld");
        let content = fs::read_to_string(&path).expect("log should be readable");
        assert!(content.contains("[INFO] hello world"));

        let big = vec![b'a'; (MAX_LOG_BYTES as usize) + 64];
        fs::write(&path, big).expect("write big log");
        init_at(&path).expect("rotation should succeed");
        let old_path = dir.join("display-deck.log.old");
        assert!(old_path.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
