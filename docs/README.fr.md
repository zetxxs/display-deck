<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.pt.md">Português</a> ·
    <strong>Français</strong> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh.md">简体中文</a>
  </p>
</div>

---

**DisplayDeck** est un gestionnaire de profils multi-écrans natif et léger pour Windows, écrit en Rust. Inspiré de *Monitor Profile Switcher*, il ne nécessite ni .NET ni WebView dans un binaire unique d'environ 2,5 Mo avec éditeur visuel 2D, bascule audio par profil, mise à l'échelle DPI, raccourcis globaux et icône de zone de notification à 0 % CPU au repos.

<table>
  <tr>
    <td align="center" width="50%"><img src="../assets/screenshots/main-dark.png" alt="Dark Mode" width="100%" /></td>
    <td align="center" width="50%"><img src="../assets/screenshots/main-light.png" alt="Light Mode" width="100%" /></td>
  </tr>
</table>

## Performances et consommation

<div align="center">
  <img src="../assets/resource-chart.svg" alt="DisplayDeck Resource Footprint" width="100%" />
</div>

- **Binaire autonome** : **2,47 Mo** (`2 593 280` octets), sans .NET ni WebView2.
- **RAM en zone de notification (`--minimized`)** : **~37,1 Mo** Working Set (libération mémoire automatique).
- **CPU au repos** : **0 %** (boucle événementielle, sans scrutation).
- **Téléchargement** : `display-deck.exe` sur [GitHub Releases](https://github.com/zetxxs/display-deck/releases/latest) (exécutable direct, sans archive).

## Fonctionnalités

<div align="center">
  <img src="../assets/workflow-cards.svg" alt="DisplayDeck Workflows" width="100%" />
</div>

- **Profils complets (Win32 CCD API)** : résolution, fréquence (Hz), rotation, mise à l'échelle DPI (`100%`–`250%`), disposition, écran principal et activation/désactivation par écran.
- **Éditeur visuel 2D** : déplacez vos écrans avec magnétisme des bords et réactivez les écrans désactivés par double-clic.
- **Sortie audio par profil** : change automatiquement le périphérique audio par défaut sous Windows.
- **Raccourcis globaux centralisés** : configurez les raccourcis des profils, *Profil suivant* et *Éteindre les écrans* dans les paramètres.
- **Modes rapides & Identification** : **Écran principal uniquement**, **Étendre**, **Dupliquer**, **Identifier** (OSD natif) et confirmation de sécurité de 15 secondes.
- **Thèmes, Export/Import & CLI** : thème Sombre/Clair, 12 couleurs + sélecteur `#RRGGBB`, sauvegarde `.json` et CLI (`--apply`, `--save`, `--off`, `--minimized`).

## Licence

Distribué sous licence **GNU General Public License v3.0 ou ultérieure** (`GPL-3.0-or-later`). Voir [LICENSE](../LICENSE).
