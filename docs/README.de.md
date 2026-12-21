<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.fr.md">Français</a> ·
    <strong>Deutsch</strong> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh.md">简体中文</a>
  </p>
</div>

---

**DisplayDeck** ist ein moderner, nativer Multi-Monitor-Profilmanager für Windows, vollständig in Rust entwickelt. Inspiriert von *Monitor Profile Switcher*, kommt er ohne .NET-Abhängigkeiten als ~2,5 MB große Einzeldatei mit interaktivem 2D-Editor, profilabhängigem Audio-Wechsel, DPI-Skalierung, globalen Hotkeys und ressourcenschonendem Tray-Modus.

<div align="center">
  <img src="../assets/screenshots/main-dark.png" alt="DisplayDeck Oberfläche" width="88%" />
</div>

## Leistung & Ressourcenverbrauch

- **Einzelne `.exe`-Datei**: **2,47 MB** (`2.593.280` Bytes), ohne .NET oder WebView2.
- **RAM im Tray (`--minimized`)**: **~37,1 MB** Working Set (automatische Speicherbereinigung).
- **CPU im Leerlauf**: **0 %** (ereignisgesteuert, kein Polling).
- **Download**: `DisplayDeck-windows-x64.zip` unter [GitHub Releases](https://github.com/zetxxs/display-deck/releases/latest).

## Funktionen

- **Vollständige Anzeigeprofile (Win32 CCD API)**: Auflösung, Bildwiederholrate (Hz), Drehung, DPI-Skalierung (`100%`–`250%`), Position, Hauptanzeige und Aktivieren/Deaktivieren einzelner Monitore.
- **Interaktiver 2D-Editor**: Monitore per Drag & Drop mit Kanten-Einrasten anordnen und deaktivierte Bildschirme per Doppelklick wieder aktivieren.
- **Audio-Ausgabe pro Profil**: Wechselt beim Laden eines Profils automatisch das Standard-Audiogerät.
- **Zentrale globale Hotkeys**: Shortcuts für Profile, *Nächstes Profil* und *Monitore ausschalten* direkt in den Einstellungen.
- **Schnellmodi & Identifizieren**: **Nur Hauptbildschirm**, **Erweitern**, **Duplizieren**, **Identifizieren** (natives OSD) und 15-Sekunden-Sicherheitsrücksetzung.
- **Design & CLI**: Dunkel-/Hell-Modus, 12 Akzentfarben + `#RRGGBB`-Picker, `.json`-Export/Import und CLI (`--apply`, `--save`, `--off`, `--minimized`).

## Lizenz

Lizenziert unter **GNU General Public License v3.0 oder neuer** (`GPL-3.0-or-later`). Siehe [LICENSE](../LICENSE).
