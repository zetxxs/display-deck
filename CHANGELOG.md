# Changelog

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
