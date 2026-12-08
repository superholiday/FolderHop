<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>ファイルダイアログ＆ターミナル向け軽量クロスプラットフォーム高速パスジャンプツール</strong></p>
  <p>
    Listary に着想を得た純 Rust ネイティブ実装 · 単一バイナリ · アイドル時 GUI 負荷ゼロ
  </p>
  <p>
    <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/Windows-7%20SP1%20%7C%2010%20%7C%2011-0078D6?logo=windows" alt="Windows 7 SP1 | 10 | 11" />
    <img src="https://img.shields.io/badge/Linux-X11%20%7C%20GNOME%20Wayland-FCC624?logo=linux&logoColor=black" alt="Linux X11 & GNOME Wayland" />
    <img src="https://img.shields.io/badge/i18n-20%20Languages-2EA44F" alt="20 Languages" />
  </p>
  <p>
    <a href="../../README.md">简体中文</a> ·
    <a href="../../README.en.md">English</a> ·
    <a href="README.zh-TW.md">繁體中文</a> ·
    <strong>日本語</strong> ·
    <a href="README.ko.md">한국어</a> ·
    <a href="README.fr.md">Français</a> ·
    <a href="README.de.md">Deutsch</a> ·
    <a href="README.es.md">Español</a> ·
    <a href="README.pt.md">Português</a> ·
    <a href="README.it.md">Italiano</a><br/>
    <a href="README.ru.md">Русский</a> ·
    <a href="README.uk.md">Українська</a> ·
    <a href="README.pl.md">Polski</a> ·
    <a href="README.nl.md">Nederlands</a> ·
    <a href="README.tr.md">Türkçe</a> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.th.md">ไทย</a> ·
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** は、**ファイルダイアログ**と**ターミナルウィンドウ**でのパス移動に特化した軽量ネイティブユーティリティです。ファイルマネージャーで開いているディレクトリへ、ホットキー一発で**即座にジャンプ**したり、ダイアログへ戻った際に**自動同期**したりできます。

## 主な機能

### 1. ホットキーで高速ジャンプ（Windows 既定 `Ctrl+G` · Linux 既定 `Alt+G`）
- **開く / 保存 / フォルダ選択ダイアログ**：
  - 最前面（直近に使用した）のファイルマネージャーウィンドウのディレクトリを取得し、ダイアログを即座にそのパスへ移動します。
  - **保存ダイアログのファイル名保持**：ディレクトリを移動しても入力済み・既定のファイル名は消去せず、ファイル名入力欄にフォーカスを維持します（Linux の Firefox / Chrome などの GTK3 保存ダイアログにも対応）。
  - **Windows**：最新の `IFileDialog` と従来の `SHBrowseForFolder` ツリーダイアログの両方をネイティブサポート。
  - **Linux**：GTK2/GTK3/GTK4（`xdg-desktop-portal-gtk` 含む）、Qt、Kylin `peony-qt-filedialog`、UOS `dde-file-dialog` / `dde-select-dialog-x11` などに対応。
- **ターミナルでの高速 `cd`**：
  - **Windows**：Windows Terminal、PowerShell / pwsh、CMD、Git Bash（`mintty`）、WSL を自動判別し、対応コマンド（`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`）をクリップボードを使わず Unicode 入力で送信します。
  - **Linux**：MATE Terminal、UKUI / Kylin Terminal、Deepin Terminal、GNOME Terminal、XFCE4 Terminal、Konsole、Alacritty、Kitty、WezTerm、QTerminal などを自動判別し、クリップボード経由で安全に貼り付けた後、元のクリップボード内容を復元します。

### 2. ダイアログ復帰時の自動パス同期（`click_to_switch`）
- ファイルマネージャーでディレクトリ移動を行った後、**ファイルダイアログへ戻る**と、そのファイルマネージャーウィンドウの最新パスへ自動同期します（ファイルマネージャー側のフォーカスは奪いません）。
- **一時スキップ修飾キー（既定 `Shift`）**：切り替え時に `Shift`（`Alt` / `Ctrl` / `None` に変更可能）を押し続けると、その回のみ自動同期をスキップします。
- **誤動作防止**：デスクトップやターミナルから戻った場合は発火せず、モーダルダイアログの親ウィンドウを経由するフォーカス遷移でも状態を保持します。

### 3. 軽量トレイ・設定 UI・20 言語対応
- **常駐 GUI メモリゼロ**：トレイアイコンのダブルクリックまたは右クリック「**設定...**」の時のみ別プロセスで設定画面を起動し、閉じるとレンダリングリソースを完全に解放します。
  - **Windows 10/11 & Linux**：システムのライト／ダークテーマに追従する `egui` / `eframe` UI。
  - **Windows 7 専用ビルド**：純 Win32 コントロール UI + 静的 CRT リンク。**GPU / DX12 / OpenGL / VC++ 再頒布可能パッケージ不要**（約 1.9 MB）。
- **豊富な設定項目**：ホットキー記録＆リセット、復帰時自動同期、スキップ修飾キー、Linux GTK フォルダ選択ダイアログの自動 Enter 確定、自動起動（Windows 管理者タスクスケジューラ / Linux `~/.config/autostart/folderhop.desktop`）、20 言語のリアルタイム切り替えに対応：
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. 手間いらずの GNOME Wayland 対応＆既定ログ出力
- **セッション自動判別**：起動時に `X11` と `Wayland (GNOME)` を自動判定し、オプション不要で動作します。
- **GNOME Wayland 自動セットアップ**：GNOME Wayland 環境で初回起動すると、バージョンに応じた GNOME Shell 拡張機能（`folderhop@folderhop.dev`：GNOME 3.36–44 Legacy および GNOME 45+ ESM 両対応）の自動配置、`gsettings` カスタムショートカット同期、`/dev/uinput` 権限付与用 `pkexec` ダイアログ表示を自動実行します。
- **既定診断ログ出力**：Windows・Linux ともに既定で `folderhop.log`（1 セッション上限 2 MiB）を出力します。

---

## 対応プラットフォームと動作確認済み環境

| プラットフォーム | アーキテクチャ / セッション | ファイルマネージャー・ダイアログ対応 | 既定ホットキー | 備考 |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | エクスプローラー（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | `requireAdministrator` マニフェスト内蔵 |
| **Windows 7 SP1+** | `x86_64` | エクスプローラー（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 純 Win32 UI + 静的 CRT ビルド、PE `Subsystem 6.1` |
| **銀河麒麟 Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt ダイアログ | `Alt+G` | `glibc 2.28` 基準、`inotify` + タイトル併用解決 |
| **統信 UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` 基準、実機検証済み |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | GNOME 3.36–44 および 45+ (ESM) 自動対応 |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | 実機検証済み |

---

## クイックスタート

### Windows
1. `folderhop.exe` を実行します（Windows 7 では `folderhop-win7-x86_64` のビルドを使用してください）。
2. システムトレイに常駐します：
   - **トレイアイコンをダブルクリック**または右クリックメニューの「**設定...**」から設定画面を開きます。
   - **Ctrl+G**（または設定したキー）：ファイルダイアログやターミナルから最近使ったエクスプローラーのパスへ即座に移動します。
   - **自動同期**：エクスプローラーでフォルダを開いた後、ファイルダイアログへ切り替えるだけで自動反映されます。

### Linux（X11 / GNOME Wayland）
1. 実行権限を付与して起動します：
   ```bash
   chmod +x ./folderhop
   ./folderhop
   ```
2. **GNOME Wayland 初回起動時の注意**：
   - `/dev/uinput` 仮想キーボード設定のため、`pkexec` の管理者認証ダイアログが 1 回だけ表示されます。
   - GNOME Shell 拡張機能 `folderhop@folderhop.dev` も自動配置・有効化されます。**初回導入後は一度ログアウトして再ログイン**すると拡張が読み込まれます。

---

## 設定ファイル (`config.toml`)

- **Windows**：`folderhop.exe` と同じフォルダの `config.toml`
- **Linux**：`~/.config/folderhop/config.toml`（`XDG_CONFIG_HOME` 設定時は `$XDG_CONFIG_HOME/folderhop/config.toml`）

```toml
# ジャンプ用ショートカットキー（Ctrl / Alt / Shift / Win の組み合わせに対応、例: "Ctrl+G", "Alt+G"）
hotkey = "Ctrl+G" # Linux の既定値は "Alt+G"

# エクスプローラーからファイルダイアログへ戻った際、最後のパスへ自動同期するか
click_to_switch = true

# エクスプローラー移動時または復帰時にこの修飾キーを押すと自動同期をスキップ（"Shift" / "Alt" / "Ctrl" / "None"）
bypass_modifier = "Shift"

# Linux GTK のフォルダ選択ダイアログにパス入力後、自動で Enter 確定するか（既定 true、false で手動確認）
folder_picker_auto_enter = true

# 表示言語（"auto" はシステム言語に追従、または "ja" / "en" / "zh-CN" 等を指定）
language = "auto"
```

> トレイメニューからの再読み込み、または設定画面の「保存」で即座に反映されます。

---

## コマンドラインオプション＆ログ

| オプション / 環境変数 | 説明 |
| :--- | :--- |
| `--settings` | 設定画面を直接起動（単一インスタンス；既存ウィンドウを前面表示） |
| `--debug` / `--verbose` / `-v` | 標準エラー出力にも詳細診断ログをリアルタイム出力 |
| `FOLDERHOP_LOG=1` | 環境変数で標準エラー出力ログを有効化 |
| `--trigger` | (Linux GNOME Wayland) デスクトップショートカットから常駐デーモンへジャンプを通知 |
| `--setup-wayland` | (Linux GNOME Wayland) 拡張機能の配置と `gsettings` ショートカット同期を手動実行 |

**既定のログ保存先**（起動時に自動生成、1 セッション最大 2 MiB）：
- **Windows**：`folderhop.exe` と同ディレクトリの `folderhop.log`（書き込み不可時は `%TEMP%\folderhop.log`；Win7 メモ帳互換の `\r\n` 改行）
- **Linux**：`~/.config/folderhop/folderhop.log`（または `$XDG_CONFIG_HOME/folderhop/folderhop.log`）

---

## ソースからのビルド

### 1. Windows 10 / 11（`egui` / `wgpu` UI）

```powershell
cargo test
cargo build --release
```

出力：`target\release\folderhop.exe`

### 2. Windows 7 SP1+（静的 CRT + 純ネイティブ Win32 UI）

Rust `nightly` + `rust-src` コンポーネント、および PE 監査用の Python 3 が必要です：

```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# 任意：win32-ui 機能のユニットテスト
cargo test --no-default-features --features win32-ui

# ビルド＆PE ヘッダ / インポート表の自動監査（Subsystem 6.1）
.\scripts\build-win7.ps1
```

出力：`dist\folderhop-win7-x86_64\folderhop.exe`

### 3. Linux ネイティブビルド（Kylin / UOS / Ubuntu 上で直接実行）

```bash
./scripts/build-linux.sh
```

### 4. Windows から Docker で Linux マルチアーキテクチャビルド（`glibc 2.28` 基準）

`debian:buster-slim` ベースで、Kylin V10 / UOS V20（`x86_64` / `aarch64`）および各種 Linux ディストリビューションで動作します：

```powershell
# フル LTO リリースビルド（x86_64 と aarch64 の両方を生成）
.\scripts\build-linux.ps1 -Arch all

# 単一アーキテクチャ指定：amd64 / arm64
.\scripts\build-linux.ps1 -Arch arm64

# 高速インクリメンタル開発ビルド（LTO オフ）
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

出力：`dist\folderhop-linux-x86_64\folderhop` および `dist\folderhop-linux-aarch64\folderhop`

---

## 既知のプラットフォーム仕様について

- **Linux GTK3「フォルダを選択（`SELECT_FOLDER`）」ダイアログの挙動**：GTK3 自体の仕様として、`Ctrl+L` のパス入力欄で `Enter` を押すとそのフォルダを即座に確定してダイアログを閉じます。FolderHop では既定で自動確定（`folder_picker_auto_enter = true`）を有効にしていますが、パスを確認してから手動で Enter を押したい場合は設定画面の「**フォルダ選択ダイアログで自動 Enter 確定**」のチェックを外してください。
- **GNOME 以外の Wayland コンポジタ**：現在 Wayland ネイティブ連携は GNOME Shell（Ubuntu 等）を対象としており、その他のコンポジタでは自動的に XWayland / X11 モードへフォールバックします。
