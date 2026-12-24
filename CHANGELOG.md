# Changelog

## [0.7.1] - 2026-12-24

### Added
- **Non-Destructive Setup Rerun & Dedicated General Groups**: Reorganized **Settings → General** into 4 clean groups (**Window behavior**, **Language**, **Backup and diagnostics**, and **Setup and tour**) and added **Re-run setup (keep data)** alongside **Retake tour** and **Reset from scratch**.

### Fixed
- **Auto-Reopen After Update**: Detached the relaunched process with `--relaunch --show` (or `--minimized` when updated silently in tray) and immediately released the single-instance mutex so the updated app reopens reliably.
- **Tour & Modal Polish**: Fixed horizontal box overflows in Settings, centered vertical text padding on modal/onboarding/tour buttons, kept the spotlight highlight inside viewport bounds, and prevented tour callouts from overlapping highlighted UI regions.

### Performance
- Removed unused bundled emoji fonts (`NotoEmoji-Regular`, `emoji-icon-font`) from the font atlas, deferred heavy Task Scheduler/CCD/audio queries when starting minimized to tray, and cleared/shrunk live display caches on tray hide.

## [0.7.0] - 2026-12-24

### Added
- **Wallpaper Engine-Style High-Priority Startup (Administrator / UAC)**: Added a **High priority (Administrator)** toggle in both **Settings → Startup** and the first-run setup wizard. Uses `ShellExecuteExW` (`runas`) to register a Task Scheduler v1.2 logon task with `HighestAvailable` run level and `<Priority>4</Priority>` (Above Normal) so Windows launches DisplayDeck ahead of regular startup apps, cleanly stepping back to standard `HKCU\...\Run` autostart when disabled.
- **Dynamic Spotlight Guided Tour (6 Steps)**: Upgraded the guided tour to spotlight real UI regions with a 4-quadrant dimmed cutout, crisp accent border, directional pointer, and smart callout placement across: Profiles Sidebar, Top Action Bar, Profile/Layout Controls, 2D Display Stage, Display Inspector, and Audio/Hotkey Cards.

## [0.6.0] - 2026-12-24

### Added
- **High-Priority Windows Logon Startup**: Registered autostart via Windows Task Scheduler (`ONLOGON`) with registry fallback and launched the startup profile & audio switch immediately at process start (`0ms` delay, `THREAD_PRIORITY_ABOVE_NORMAL`) before UI/tray initialization.
- **Font Size Scaling (Accessibility)**: Added **Small**, **Normal**, **Large**, and **Extra large** font scaling in **Settings → Appearance** (scaling the entire interface proportionally for low-vision accessibility).
- **First-Run Onboarding Wizard & Guided Tour**: First-time launches open an interactive 4-step setup wizard (language, theme & font size, Windows startup & audio, plus optional 5-step guided tour).
- **Retake Tour & Full Factory Reset**: Added **Retake tour** and **Reset from scratch** (with destructive confirmation warning that all profiles and settings will be erased) in **Settings → General**.

### Changed
- **Movable Settings & Main Window**: Settings is now freely draggable, and the modal backdrop starts below the custom titlebar so the main DisplayDeck window can still be moved, minimized, or maximized while Settings is open.

## [0.5.0] - 2026-12-24

### Added
- **Startup Profile & Audio Restoration**: Dedicated **Startup** tab in Settings to choose **None**, **Last used**, or a **Specific** profile to apply on launch, plus automatic restoration of the active profile's audio endpoint if Windows changed it at boot (`0s`, `+2s`, `+5s` verification).
- **Rich Theme Customization**: Added **System** theme auto-detection (`AppsUseLightTheme`), 4 surface presets (**Default**, **OLED**, **Slate**, **Warm**), custom `#RRGGBB` background picker, corner radius presets (**Sharp**, **Balanced**, **Rounded**), interface scale/density (**Compact**, **Normal**, **Comfortable**), and a **Reset theme** action.
- **24 Languages**: Added 8 new languages rendered natively by Segoe UI (`Čeština`, `Română`, `Magyar`, `Ελληνικά`, `Tiếng Việt`, `Norsk`, `Dansk`, `Suomi`) with automatic Windows UI language detection.
- **First-Run Window Guarantee**: On a fresh install (no `settings.json` yet), DisplayDeck always opens the main window instead of starting hidden in the tray.

### Changed
- **Redesigned Settings & Modals**: Two-pane settings window with left navigation rail (`General`, `Startup`, `Hotkeys`, `Appearance`, `Updates`), compact Language selector moved directly into **General** (removing the standalone Language tab), harmonized Hotkey and Close modals, and luminance-aware text contrast on accent buttons.

### Performance
- Cleared and shrunk display/audio caches, called `forget_all_images()` when hiding to the tray, and dropped startup profile clones before the audio verification sleeps to minimize idle memory usage.

## [0.4.1] - 2026-12-23

### Added
- **Start Minimized to System Tray Setting**: Added a **Start minimized to system tray** toggle in **Settings → General** (translated across all 16 languages) so users can always launch DisplayDeck silently in the tray.

### Fixed
- **Minimized Startup Reliability**: Fixed `--minimized`, Windows autostart, and `start_minimized` startup so `eframe` no longer flashes or restores the main window on the first frame.

## [0.4.0] - 2026-12-22

### Added
- **Native Win32 GDI Tray Flyout**: Replaced the generic system tray context menu with an instant (< 2 ms), zero-flicker, zero-idle-overhead native Win32 popup featuring Windows 11 rounded corners/shadow, exact DisplayDeck theme and accent colors, profile switching, one-click per-profile hotkey editing, **Turn off monitors**, and an explicit **Quit** button.
- **Compact Bottom Audio & Hotkey Cards**: Moved Audio and Keyboard Shortcut controls from the top header into centered bottom cards with an opt-in **Communications** toggle (disabling rather than hiding the secondary selector), a `?` help popover explaining dual-output apps (SteelSeries Sonar, VoiceMeeter, GoXLR), and automatic split-audio detection when saving or capturing profiles.

### Changed
- **UI Polish**: Unified button heights, padding, and centering across the top action bars and profile hotkey card.

## [0.3.3] - 2026-12-22

### Fixed
- **Black Window on Tray Restore via Second Launch**: Added a cross-process wake event (`Local\DisplayDeck_ShowWindow_Event`) and a viewport focus fallback so launching `display-deck.exe` while an instance is minimized to the tray properly restores `window_visible` and repaints the UI instead of showing a black window.

## [0.3.2] - 2026-12-22

### Added
- **Separate Default & Communications Audio Endpoints**: Added independent **Communications** audio device selection in both the profile bar and **Current State** view, plus automatic capture of both `eConsole` (default playback) and `eCommunications` (default communications) endpoints when saving or updating profiles.

### Fixed
- **SteelSeries Sonar & Dual-Channel Audio Switching**: Switching profiles or default audio no longer overwrites the Windows Default Communications device (`eCommunications`), preserving split setups such as `SteelSeries Sonar - Gaming` + `SteelSeries Sonar - Chat`.

## [0.3.1] - 2026-12-22

### Added
- **Automatic Diagnostic Logging**: Added lightweight, zero-idle-overhead logging to `%APPDATA%\DisplayDeck\display-deck.log` (with automatic 256 KB rotation and panic capture) plus an **Open log** button in **Settings → General** and a log attachment field in the GitHub Bug Report template.

### Fixed
- **Windows CCD Topology Switch (`ERROR_INVALID_PARAMETER` / 87)**: Rewrote `apply_monitor_edits` into a clean 2-step flow (Step 1: topology switch with `modeInfoIdx = INVALID` and `modes = None` when active monitors change; Step 2: update active `SOURCE` modes while preserving valid `TARGET` modes). Fixes switching to single-TV/newly-enabled monitor profiles such as *Solo TV*.

## [0.3.0] - 2026-12-22

### Added
- **Multi-Language Support (16 Languages + System Auto-Detection)**: Dedicated **Language** tab in Settings with automatic Windows UI language detection (`GetUserDefaultUILanguage`) and dynamic CJK system font fallback for Japanese, Chinese, and Korean.
- **Native GitHub Auto-Updater**: Dedicated **Updates** tab in Settings using WinHTTP (`github.com/.../releases/latest` redirect check + optional automatic download/install and `--relaunch` mutex handoff).
- **Live Audio Selector**: Added default audio playback switcher directly in the **Current State** view and automatic capture of the active audio device when saving/updating profiles.
- **Full-Keyboard Hotkey Recorder**: Click-to-record capture box supporting standalone keys and combinations across `F1`–`F24`, `Insert`, `Delete`, `Home`, `End`, `PageUp`, `PageDown`, `Numpad`, arrows, punctuation, and media keys, with automatic stop on focus loss.

### Fixed
- **Profile Monitor Persistence & Newly Connected Monitors**: Applying or editing a saved profile now preserves disabled monitors (e.g. TVs), keeps unsaved edit state when previewing in Windows, and shows newly plugged monitors as disabled by default without altering saved profiles.
- **Responsive Fullscreen Layout**: Removed the fixed width cap and expanded the 2D monitor stage and 4-column inspector on wide/maximized windows.
- **UI & Process Polish**: Fixed `+ Guardar perfil` button padding, toast notification wrapping/dismissal, and Windows Task Manager `FileDescription` (`DisplayDeck`).

### Performance
- Eliminated per-frame deep clones of `DisplayProfile` and audio device lists in UI rendering.
- Cleared mode caches on tray minimize and skipped UI layout/painting while hidden in the tray.

## [0.2.0] - 2026-12-21

### Changed
- **Direct `.exe` GitHub Release**: Releases now publish `display-deck.exe` and `SHA256SUMS.txt` directly without wrapping the executable inside a `.zip` archive.
- **2x2 Monitor Inspector Grid**: Reorganized monitor controls (Resolución, Frecuencia, Orientación, Escala) into a clean 2x2 grid card layout so controls never feel cramped or overflow horizontally.
- **Unified Widget Theme**: Harmonized `ComboBox` dropdowns, inputs, buttons, and sidebar profile cards with the app's border/surface tokens in both Dark and Light modes.

### Fixed
- Stripped UTF-8 BOM from JSON profile/config files on load for full interoperability with PowerShell/Windows editors.
- Hardened GitHub Issue templates and automated `issue-guard.yml` triage.

## [0.1.0] - 2026-12-21

### Added
- Motor nativo Win32 CCD (`QueryDisplayConfig` / `SetDisplayConfig`) con remapeo automático de LUID de adaptadores.
- Interfaz nativa en Rust (`egui` / `eframe`) sin barra nativa, con tema Oscuro/Claro, 12 colores de acento y selector personalizado `#RRGGBB`.
- Escenario visual 2D interactivo para arrastrar monitores, encender/apagar pantallas individuales y mostrar monitores desactivados.
- Inspector por monitor: resolución (`EnumDisplaySettingsW`), frecuencia (Hz), orientación (`0°`/`90°`/`180°`/`270°`), escala DPI (`100%`–`250%`) y monitor principal.
- Cambio automático de dispositivo de audio predeterminado por perfil (`IPolicyConfig`).
- Botones rápidos de topología (`Solo principal`, `Extender`, `Duplicar`, `Identificar` con OSD nativo) y confirmación de seguridad de 15 segundos.
- Gestión centralizada de atajos globales en **Ajustes -> Atajos** (para cada perfil, *Siguiente perfil* y *Apagar monitores*).
- Bandeja del sistema con cambio rápido al siguiente perfil, acciones rápidas de topología, 0% de CPU en reposo y liberación de RAM al minimizar.
- Instancia única con enfoque automático de la ventana existente, detección automática de conexión/desconexión (`WM_DISPLAYCHANGE`), exportar/importar perfiles `.json` y CLI completa.
- Icono `.ico` incrustado en `display-deck.exe` y licencia `GPL-3.0-or-later`.
