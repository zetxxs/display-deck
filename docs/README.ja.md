<div align="center">
  <img src="../assets/banner.svg" alt="DisplayDeck Banner" width="100%" />

  <p>
    <a href="../README.md">English</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <strong>日本語</strong> ·
    <a href="README.zh.md">简体中文</a>
  </p>
</div>

---

**DisplayDeck** は、Rust 製・ネイティブ動作の軽量マルチモニタープロファイル切替ツール（Windows 10/11 対応）です。.NET 不要の約 2.5 MB 単一実行ファイルで、2D ビジュアル配置エディタ、プロファイル別のオーディオ出力切替、DPI スケーリング、グローバルホットキー、省リソースなタスクトレイ常駐を備えています。

<table>
  <tr>
    <td align="center" width="50%"><img src="../assets/screenshots/main-dark.png" alt="Dark Mode" width="100%" /></td>
    <td align="center" width="50%"><img src="../assets/screenshots/main-light.png" alt="Light Mode" width="100%" /></td>
  </tr>
</table>

## パフォーマンスとリソース消費

<div align="center">
  <img src="../assets/resource-chart.svg" alt="DisplayDeck Resource Footprint" width="100%" />
</div>

- **単一実行ファイル**: **2.47 MB** (`2,593,280` バイト)、.NET・WebView2 不要。
- **トレイ常駐時メモリ (`--minimized`)**: **約 37.1 MB** Working Set（最小化時に自動トリム）。
- **待機時 CPU**: **0%**（イベント駆動、ポーリングなし）。
- **ダウンロード**: [GitHub Releases](https://github.com/zetxxs/display-deck/releases/latest) から `DisplayDeck-windows-x64.zip` を取得。

## 主な機能

<div align="center">
  <img src="../assets/workflow-cards.svg" alt="DisplayDeck Workflows" width="100%" />
</div>

- **完全なディスプレイプロファイル (Win32 CCD API)**: 解像度、リフレッシュレート (Hz)、回転、DPI スケール (`100%`–`250%`)、相対座標、メインモニター、個別モニターのオン/オフを保存・復元。
- **インタラクティブ 2D エディタ**: マグネット吸着付きドラッグ配置、無効化されたモニターの視覚表示、ダブルクリックでの再有効化。
- **プロファイル連動オーディオ切替**: プロファイル適用時に Windows の既定の再生デバイスを自動切替。
- **ホットキーの一元管理**: 各プロファイル、*次のプロファイル*、*モニター電源オフ* のグローバルショートカットを設定画面で管理。
- **クイック切替 & 識別 OSD**: **メインのみ**、**拡張**、**複製**、**識別**、15 秒の安全確認タイマー。
- **テーマ・バックアップ・CLI**: ダーク/ライトテーマ、12 色のアクセント + カスタム `#RRGGBB`、`.json` インポート/エクスポート、CLI (`--apply`, `--save`, `--off`, `--minimized`)。

## ライセンス

**GNU General Public License v3.0 or later** (`GPL-3.0-or-later`) の下で公開されています。詳細は [LICENSE](../LICENSE) をご覧ください。
