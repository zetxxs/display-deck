<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <strong>Español</strong> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh.md">简体中文</a>
  </p>
</div>

---

**DisplayDeck** es un gestor moderno, nativo y ultraligero de perfiles de monitores para Windows, escrito 100% en Rust. Inspirado en *Monitor Profile Switcher*, prescinde de .NET Framework en un único ejecutable de **2.47 MB** con editor visual 2D interactivo, cambio automático de salida de audio, escala DPI por pantalla, atajos globales y **0% de CPU** en bandeja.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="../assets/screenshots/main-dark.png" alt="DisplayDeck Modo Oscuro" width="100%" /><br />
      <sub><strong>Modo Oscuro</strong> (Estudio Hardware)</sub>
    </td>
    <td align="center" width="50%">
      <img src="../assets/screenshots/main-light.png" alt="DisplayDeck Modo Claro" width="100%" /><br />
      <sub><strong>Modo Claro</strong> (Acentos personalizados)</sub>
    </td>
  </tr>
</table>

## Consumo y optimización

<div align="center">
  <img src="../assets/resource-chart.svg" alt="Consumo de recursos de DisplayDeck" width="100%" />
</div>

Medido en Windows 11 x64 (compilación `release`):

| Métrica | Valor medido | Cómo se logra |
|---|---|---|
| Tamaño del `.exe` | **2.47 MB** (`2,593,280` bytes) | `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `strip = true`, `eframe` sin fuentes ni persistencia extra |
| RAM en bandeja (`--minimized`) | **~37.1 MB** Working Set | `SetProcessWorkingSetSizeEx` al iniciar minimizado y al ocultar la ventana |
| RAM con ventana abierta | **~71.5 MB** Working Set | Fuentes nativas de Windows (`segoeui.ttf` + `CascadiaMono.ttf`), URIs únicas para texturas SVG |
| CPU en reposo (bandeja) | **0%** | Espera bloqueante con `crossbeam_channel::select!` y `GetMessageW` (sin sondeo ni renderizado oculto) |
| Dependencias externas | **Ninguna** | Cero .NET Framework, cero Node.js, cero WebView2 |

## Descarga rápida

1. Descarga `display-deck.exe` desde [**GitHub Releases**](https://github.com/zetxxs/display-deck/releases/latest).
2. *(Opcional)* Verifica el hash con `SHA256SUMS.txt` en PowerShell:
   ```powershell
   Get-FileHash display-deck.exe -Algorithm SHA256
   ```
3. Ejecuta `display-deck.exe` directamente desde cualquier carpeta (portable, sin instalador ni archivos comprimidos).

## Características

<div align="center">
  <img src="../assets/workflow-cards.svg" alt="Flujos principales de DisplayDeck" width="100%" />
</div>

- **Perfiles completos (Win32 CCD API)**: guarda y restaura resolución, frecuencia (Hz), orientación (`0°`/`90°`/`180°`/`270°`), escala DPI (`100%`–`250%`), posición relativa, monitor principal y pantallas activas/desactivadas.
- **Editor visual 2D interactivo**: arrastra pantallas con ajuste magnético, visualiza las pantallas desactivadas dentro del escenario y haz doble clic para reactivarlas.
- **Audio automático por perfil**: cambia el dispositivo de reproducción predeterminado de Windows al aplicar un perfil.
- **Atajos globales centralizados**: configura atajos para cada perfil, *Siguiente perfil* y *Apagar monitores* desde **Ajustes -> Atajos**.
- **Modos rápidos e Identificar**: **Solo principal**, **Extender**, **Duplicar**, **Identificar** (OSD nativo) y confirmación automática de seguridad de 15 segundos.
- **Bandeja y cierre configurable**: cambio rápido al siguiente perfil desde la bandeja, ejecución directa en segundo plano y opción al cerrar (`X`) entre *Preguntar siempre*, *Minimizar a la bandeja* o *Cerrar por completo*.
- **Hot-Plug e Instancia única**: detecta cambios de monitores (`WM_DISPLAYCHANGE`) y enfoca la ventana existente si vuelves a abrir la app.
- **Temas y respaldo**: modo Oscuro/Claro, 12 colores de acento + selector `#RRGGBB`, exportar/importar `.json` y CLI integrada.

## Arquitectura

<div align="center">
  <img src="../assets/architecture.svg" alt="Arquitectura de DisplayDeck" width="100%" />
</div>

| Módulo | Función |
|---|---|
| `src/display.rs` | Win32 CCD (`QueryDisplayConfig` / `SetDisplayConfig`), escala DPI, `EnumDisplaySettingsW`, Duplicar/Extender/Solo, OSD Identificar, watcher `WM_DISPLAYCHANGE` |
| `src/audio.rs` | Enumeración de audio (`IMMDeviceEnumerator`) y cambio de salida predeterminada (`IPolicyConfig`) |
| `src/hotkeys.rs` | Atajos globales (`RegisterHotKey`) para perfiles, Siguiente perfil y Apagar monitores |
| `src/tray.rs` | Menú dinámico de bandeja e icono programático |
| `src/autostart.rs` | Inicio automático en `HKCU\...\Run` |
| `src/profile.rs` | Persistencia JSON, ajustes, duplicación y exportar/importar |
| `src/ui.rs` | Interfaz `egui` sin barra nativa, editor 2D, Ajustes con pestañas y modal de confirmación |
| `src/main.rs` | CLI, instancia única, liberación de RAM y bucle de eventos de 0% CPU |

## Uso por línea de comandos (CLI)

```powershell
display-deck.exe                  # Abre la interfaz gráfica
display-deck.exe --minimized      # Inicia oculto en la bandeja del sistema
display-deck.exe --list           # Lista los perfiles guardados
display-deck.exe --apply "TV"     # Aplica un perfil por nombre o ID
display-deck.exe --save "Trabajo" # Guarda el layout actual
display-deck.exe --off            # Apaga todos los monitores
```

## Licencia

Distribuido bajo **GNU General Public License v3.0 o posterior** (`GPL-3.0-or-later`). Consulta [LICENSE](../LICENSE).
