<div align="center">
  <img src="assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <strong>English</strong> ·
    <a href="docs/README.es.md">Español</a> ·
    <a href="docs/README.pt.md">Português</a> ·
    <a href="docs/README.fr.md">Français</a> ·
    <a href="docs/README.de.md">Deutsch</a> ·
    <a href="docs/README.ja.md">日本語</a> ·
    <a href="docs/README.zh.md">简体中文</a>
  </p>

  <p>
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPLv3-E86A33?style=flat-square" alt="License: GPL-3.0-or-later" /></a>
    <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D4?style=flat-square" alt="Platform: Windows 10/11" />
    <img src="https://img.shields.io/badge/Built%20with-Rust-1E1E22?style=flat-square&logo=rust" alt="Built with Rust" />
    <img src="https://img.shields.io/badge/Binary-~2.5%20MB-2FB380?style=flat-square" alt="Binary size ~2.5 MB" />
  </p>
</div>

---

**DisplayDeck** is a modern, lightweight, native Windows multi-monitor profile switcher written in pure Rust. Inspired by *Monitor Profile Switcher*, it replaces legacy .NET dependencies with a ~2.5 MB standalone executable featuring an interactive 2D monitor topology editor, automatic per-profile audio output switching, per-display DPI scaling, global hotkeys, and a 0%-CPU background tray mode.

<div align="center">
  <img src="assets/screenshots/main-dark.png" alt="DisplayDeck Main Interface" width="88%" />
</div>

## Features

- **Full Display Profiles (Win32 CCD API)**: Save and restore resolution, refresh rate (Hz), orientation (`0°`/`90°`/`180°`/`270°`), DPI scaling (`100%`–`250%`), relative coordinates, primary monitor, and active/disabled displays, with automatic adapter LUID remapping across reboots.
- **Interactive 2D Topology Editor**: Drag monitors with magnetic edge snapping, view disabled displays inside the stage dock, and double-click to re-enable them.
- **Per-Profile Audio Switching**: Automatically switch the Windows default playback device (e.g., desk speakers vs. HDMI TV) when applying a profile.
- **Centralized Global Hotkeys**: Configure hotkeys for every profile, *Next Profile*, and *Turn Off Monitors* from **Settings -> Hotkeys**, with live capture or manual selection.
- **Quick Modes & Native OSD Identify**: One-click **Primary Only**, **Extend**, **Duplicate**, **Identify** (native floating OSD numbers), and a **15-second safety revert** prompt.
- **System Tray & Low Resource Usage**: Event-driven background listener (0% idle CPU), working-set memory trimming when minimized, quick-cycle to next profile, and configurable close (`X`) behavior (Ask, Minimize to Tray, or Exit).
- **Hot-Plug & Single Instance**: Automatically refreshes on `WM_DISPLAYCHANGE` and brings the existing window to front when launched again.
- **Themes & Backup**: Dark/Light mode, 12 accent presets + custom `#RRGGBB` color picker, JSON Export/Import, and CLI automation.

## Comparison

| Feature | Monitor Profile Switcher | DisplayDeck |
|---|---|---|
| Runtime dependency | .NET Framework 4.0+ | None (single ~2.5 MB `.exe`) |
| 2D Interactive Drag Editor | No | Yes |
| Per-profile Audio Output | No | Yes |
| Per-monitor DPI Scaling | No | Yes |
| 15s Safety Revert Prompt | No | Yes |
| Dark/Light Themes & Accents | No | Yes |
| CLI Automation | Separate `.exe` | Built-in (`--apply`, `--save`, `--off`) |

## CLI Usage

```powershell
display-deck.exe                  # Open the GUI
display-deck.exe --minimized      # Start hidden in the system tray
display-deck.exe --list           # List saved profiles
display-deck.exe --apply "TV"     # Apply a profile by name or ID
display-deck.exe --save "Work"    # Save current display layout
display-deck.exe --off            # Turn off all monitors
display-deck.exe --help           # Show help
```

Profiles and settings are stored in `%APPDATA%\DisplayDeck\`.

## Build from Source

```powershell
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

The compiled executable is output to `target\release\display-deck.exe` with its embedded icon and version metadata.

## License

Licensed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE).
