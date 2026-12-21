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

**DisplayDeck** es un gestor moderno, nativo y ultraligero de perfiles de monitores para Windows, escrito 100% en Rust. Inspirado en *Monitor Profile Switcher*, prescinde de .NET Framework en un único ejecutable de ~2.5 MB con editor visual 2D interactivo, cambio automático de salida de audio, escala DPI por pantalla, atajos globales y consumo mínimo en bandeja.

<div align="center">
  <img src="../assets/screenshots/main-dark.png" alt="Interfaz principal de DisplayDeck" width="88%" />
</div>

## Características

- **Perfiles completos (Win32 CCD API)**: guarda y restaura resolución, frecuencia (Hz), orientación (`0°`/`90°`/`180°`/`270°`), escala DPI (`100%`–`250%`), posición relativa, monitor principal y pantallas activas/desactivadas.
- **Editor visual 2D interactivo**: arrastra pantallas con ajuste magnético, visualiza las pantallas desactivadas dentro del escenario y haz doble clic para reactivarlas.
- **Audio automático por perfil**: cambia el dispositivo de reproducción predeterminado de Windows al aplicar un perfil.
- **Atajos globales centralizados**: configura atajos para cada perfil, *Siguiente perfil* y *Apagar monitores* desde **Ajustes -> Atajos**.
- **Modos rápidos e Identificar**: **Solo principal**, **Extender**, **Duplicar**, **Identificar** (OSD nativo) y confirmación automática de seguridad de 15 segundos.
- **Bandeja del sistema optimizada**: 0% de CPU en reposo, liberación de RAM al minimizar, cambio rápido al siguiente perfil y acción configurable al cerrar (`X`).
- **Hot-Plug e Instancia única**: detecta cambios de monitores (`WM_DISPLAYCHANGE`) y enfoca la ventana existente si vuelves a abrir la app.
- **Temas y respaldo**: modo Oscuro/Claro, 12 colores de acento + selector `#RRGGBB`, exportar/importar `.json` y CLI integrada.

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
