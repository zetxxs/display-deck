<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <strong>Português</strong> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.ja.md">日本語</a> ·
    <a href="README.zh.md">简体中文</a>
  </p>
</div>

---

**DisplayDeck** é um alternador moderno e leve de perfis de monitores para Windows, escrito inteiramente em Rust. Inspirado no *Monitor Profile Switcher*, não exige .NET e entrega um único executável de ~2.5 MB com editor visual 2D, troca automática de saída de áudio, escala DPI por monitor, atalhos globais e bandeja do sistema otimizada.

<table>
  <tr>
    <td align="center" width="50%"><img src="../assets/screenshots/main-dark.png" alt="Dark Mode" width="100%" /></td>
    <td align="center" width="50%"><img src="../assets/screenshots/main-light.png" alt="Light Mode" width="100%" /></td>
  </tr>
</table>

## Consumo e Otimização

<div align="center">
  <img src="../assets/resource-chart.svg" alt="DisplayDeck Resource Footprint" width="100%" />
</div>

- **Executável único**: **2.47 MB** (`2,593,280` bytes), sem .NET ou WebView2.
- **RAM em bandeja (`--minimized`)**: **~37.1 MB** Working Set (com liberação automática de memória).
- **CPU ociosa**: **0%** (orientado a eventos, sem polling).
- **Download**: baixe `display-deck.exe` diretamente em [GitHub Releases](https://github.com/zetxxs/display-deck/releases/latest) (portátil, sem compactação).

## Recursos

<div align="center">
  <img src="../assets/workflow-cards.svg" alt="DisplayDeck Workflows" width="100%" />
</div>

- **Perfis completos (Win32 CCD API)**: salva e restaura resolução, taxa de atualização (Hz), orientação, escala DPI (`100%`–`250%`), posição relativa, monitor principal e telas ativas/desativadas.
- **Editor visual 2D interativo**: arraste monitores com encaixe magnético, veja monitores desativados no painel e dê duplo clique para reativar.
- **Áudio automático por perfil**: altera o dispositivo de reprodução padrão do Windows ao aplicar um perfil.
- **Atalhos globais centralizados**: gerencie atalhos para perfis, *Próximo perfil* e *Desligar monitores* em **Configurações -> Atalhos**.
- **Modos rápidos e Identificar**: **Somente principal**, **Estender**, **Duplicar**, **Identificar** (OSD nativo) e reversão de segurança em 15 segundos.
- **Temas e CLI**: modo Escuro/Claro, 12 cores + seletor `#RRGGBB`, exportar/importar `.json` e automação via CLI (`--apply`, `--save`, `--off`, `--minimized`).

## Licença

Distribuído sob **GNU General Public License v3.0 ou posterior** (`GPL-3.0-or-later`). Veja [LICENSE](../LICENSE).
