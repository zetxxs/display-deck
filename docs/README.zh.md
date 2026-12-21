<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.ja.md">日本語</a> ·
    <strong>简体中文</strong>
  </p>
</div>

---

**DisplayDeck** 是一款使用纯 Rust 编写的轻量级 Windows 多显示器配置切换工具。无需 .NET 或 WebView 运行时，单个约 2.5 MB 的原生可执行文件即可提供交互式 2D 拓扑编辑器、按配置自动切换音频输出、单屏 DPI 缩放、全局快捷键以及零空闲 CPU 占用的系统托盘驻留。

<table>
  <tr>
    <td align="center" width="50%"><img src="../assets/screenshots/main-dark.png" alt="Dark Mode" width="100%" /></td>
    <td align="center" width="50%"><img src="../assets/screenshots/main-light.png" alt="Light Mode" width="100%" /></td>
  </tr>
</table>

## 性能与资源占用

<div align="center">
  <img src="../assets/resource-chart.svg" alt="DisplayDeck Resource Footprint" width="100%" />
</div>

- **单文件体积**：**2.47 MB**（`2,593,280` 字节），无需 .NET 或 WebView2。
- **托盘驻留内存 (`--minimized`)**：**约 37.1 MB** Working Set（最小化时自动释放内存）。
- **空闲 CPU 占用**：**0%**（事件驱动阻塞监听，无轮询、无后台渲染）。
- **下载**：前往 [GitHub Releases](https://github.com/zetxxs/display-deck/releases/latest) 直接获取 `display-deck.exe`（单文件绿色版，无需解压）。

## 核心功能

<div align="center">
  <img src="../assets/workflow-cards.svg" alt="DisplayDeck Workflows" width="100%" />
</div>

- **完整显示配置 (Win32 CCD API)**：保存并恢复分辨率、刷新率 (Hz)、旋转方向、DPI 缩放 (`100%`–`250%`)、相对位置、主显示器以及单屏启用/禁用状态。
- **交互式 2D 拓扑编辑器**：支持边缘磁吸拖动排列，界面内直接显示已禁用的显示器，双击即可重新启用。
- **按配置自动切换音频**：应用显示配置时同步切换 Windows 默认播放设备（如桌面音箱 / HDMI 电视）。
- **集中式全局快捷键**：在 **设置 -> 快捷键** 中统一配置各配置方案、*下一个配置* 以及 *关闭显示器* 的全局热键。
- **快捷模式与识别 OSD**：支持 **仅主屏**、**扩展**、**复制**、**识别显示器** 以及 15 秒安全回退确认。
- **外观、备份与 CLI**：深色/浅色主题、12 种主题色 + `#RRGGBB` 自定义取色器、`.json` 导入/导出与命令行自动化 (`--apply`, `--save`, `--off`, `--minimized`)。

## 开源协议

基于 **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`) 开源。详见 [LICENSE](../LICENSE)。
