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
    <img src="https://img.shields.io/badge/Binary-2.47%20MB-2FB380?style=flat-square" alt="Binary size 2.47 MB" />
  </p>
</div>

---

**DisplayDeck** is a modern, lightweight, native Windows multi-monitor profile switcher written in pure Rust. Inspired by *Monitor Profile Switcher*, it replaces legacy .NET dependencies with a **2.47 MB** standalone executable featuring an interactive 2D monitor topology editor, automatic per-profile audio output switching, per-display DPI scaling, global hotkeys, and a **0%-CPU** background tray mode.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="assets/screenshots/main-dark.png" alt="DisplayDeck Dark Mode" width="100%" /><br />
      <sub><strong>Dark Mode</strong> (Estudio Hardware)</sub>
    </td>
    <td align="center" width="50%">
      <img src="assets/screenshots/main-light.png" alt="DisplayDeck Light Mode" width="100%" /><br />
      <sub><strong>Light Mode</strong> (Custom Accents)</sub>
    </td>
  </tr>
</table>

## Performance & Resource Footprint

<div align="center">
  <img src="assets/resource-chart.svg" alt="DisplayDeck Resource Footprint" width="100%" />
</div>

Measured on Windows 11 x64 (`release` build):

| Metric | Measured Value | How it is achieved |
|---|---|---|
| Standalone `.exe` size | **2.47 MB** (`2,593,280` bytes) | `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `strip = true`, `eframe` without `default_fonts` / `persistence` |
| Tray mode RAM (`--minimized`) | **~37.1 MB** Working Set | `SetProcessWorkingSetSizeEx` memory trim after OpenGL initialization & whenever hiding to tray |
| Active GUI RAM | **~71.5 MB** Working Set | Native Windows `segoeui.ttf` + `CascadiaMono.ttf` (bundled `Ubuntu-Light` & `Hack` removed), unified SVG texture URIs |
| Idle CPU in Tray | **0%** | Blocking `crossbeam_channel::select!` & `GetMessageW` hot-plug watcher (zero polling loops, zero GPU frames when hidden) |
| External runtimes | **None** | Zero .NET Framework, zero Node.js, zero WebView2 |

## Download & Installation

1. Download `display-deck.exe` from [**GitHub Releases**](https://github.com/zetxxs/display-deck/releases/latest).
2. *(Optional)* Verify integrity against `SHA256SUMS.txt` in PowerShell:
   ```powershell
   Get-FileHash display-deck.exe -Algorithm SHA256
   ```
3. Run `display-deck.exe` directly from any folder (portable, no installer or archive extraction required).

## Features

<div align="center">
  <img src="assets/workflow-cards.svg" alt="DisplayDeck Key Workflows" width="100%" />
</div>

- **Full Display Profiles (Win32 CCD API)**: Save and restore resolution, refresh rate (Hz), orientation (`0°`/`90°`/`180°`/`270°`), DPI scaling (`100%`–`250%`), relative coordinates, primary monitor, and active/disabled displays, with automatic adapter LUID remapping across reboots.
- **Interactive 2D Topology Editor**: Drag monitors with magnetic edge snapping, view disabled displays inside the stage dock, and double-click to re-enable them.
- **Per-Profile Audio Switching**: Automatically switch the Windows default playback device (e.g., desk speakers vs. HDMI TV) when applying a profile.
- **Centralized Global Hotkeys**: Configure hotkeys for every profile, *Next Profile*, and *Turn Off Monitors* from **Settings -> Hotkeys**, with live capture or manual selection.
- **Quick Modes & Native OSD Identify**: One-click **Primary Only**, **Extend**, **Duplicate**, **Identify** (native floating OSD numbers), and a **15-second safety revert** prompt.
- **System Tray & Close Behavior**: Quick-cycle to next profile from the tray, execute profile/topology changes directly in background without waking the UI, and choose what clicking `X` does (*Ask*, *Minimize to Tray*, or *Exit*).
- **Hot-Plug & Single Instance**: Automatically refreshes on `WM_DISPLAYCHANGE` and brings the existing window to front when launched again.
- **Themes & Backup**: Dark/Light mode, 12 accent presets + custom `#RRGGBB` color picker, JSON Export/Import, and CLI automation.

## System Tray & Hotkeys

- **Tray Menu**: Includes *Quick Switch (Next Profile)*, all saved profiles with their assigned hotkeys, *Primary Only*, *Extend All*, *Duplicate Displays*, *Save Current Layout...*, *Turn Off Monitors*, *Open DisplayDeck*, and *Exit*.
- **Profile 3-Dots (`⋮`) Menu**: Apply, assign/edit/clear hotkey, rename, update with current Windows layout, duplicate, or delete.
- **Autostart**: Enable *Start automatically with Windows (minimized)* in **Settings -> General** to register `--minimized` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

## Comparison

| Feature | Monitor Profile Switcher | DisplayDeck |
|---|---|---|
| Runtime dependency | .NET Framework 4.0+ | None (single `2.47 MB` `.exe`) |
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

## Architecture

<div align="center">
  <img src="assets/architecture.svg" alt="DisplayDeck Architecture" width="100%" />
</div>

| Module | Responsibility |
|---|---|
| `src/display.rs` | Win32 CCD (`QueryDisplayConfig` / `SetDisplayConfig`), DPI scaling, `EnumDisplaySettingsW`, Clone/Extend/Solo, Identify OSD, `WM_DISPLAYCHANGE` watcher |
| `src/audio.rs` | Core Audio enumeration (`IMMDeviceEnumerator`) & default playback switching (`IPolicyConfig`) |
| `src/hotkeys.rs` | Global shortcut registration (`RegisterHotKey`) for profiles, Next Profile, and Turn Off Monitors |
| `src/tray.rs` | Dynamic system tray menu & programmatic icon |
| `src/autostart.rs` | Windows `HKCU\...\Run` startup registration |
| `src/profile.rs` | JSON persistence, settings, duplication, and batch Export/Import |
| `src/ui.rs` | Frameless `egui` UI, 2D topology editor, tabbed Settings, and safety revert modal |
| `src/main.rs` | CLI parser, single-instance guard, working-set trim, and 0%-CPU event loop |

## FAQ & Troubleshooting

- **What if a display change leaves a screen blank?** Every manual layout change starts a **15-second safety countdown** and automatically reverts to the previous topology if you do not confirm.
- **Why did a hotkey fail to register?** Windows reserves certain combinations (or another app already registered it). Try another combo in **Settings -> Hotkeys** using either live capture or the manual selector.
- **Where are my profiles backed up?** All profiles live in `%APPDATA%\DisplayDeck\profiles\`. You can also export/import a single `.json` bundle from **Settings -> General**.

## Build from Source

```powershell
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

The compiled executable is output to `target\release\display-deck.exe` with its embedded icon and version metadata.

## License

Licensed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [LICENSE](LICENSE).
