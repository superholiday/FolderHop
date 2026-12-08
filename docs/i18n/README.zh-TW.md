<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>輕量級跨平台檔案對話框與終端機路徑極速跳轉工具</strong></p>
  <p>
    靈感源自 Listary · 純 Rust 原生建置 · 單檔免安裝 · 零後台常駐渲染開銷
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
    <strong>繁體中文</strong> ·
    <a href="README.ja.md">日本語</a> ·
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

**FolderHop（資料夾快跳）** 是一款專注於「**檔案對話框**」與「**終端機視窗**」路徑跳轉的小巧原生工具：你在檔案管理員中打開了哪個目錄，在儲存/開啟視窗或終端機裡就能**一鍵直達**，或於切回對話框時**自動同步**過去。

## 核心功能

### 1. 快捷鍵極速跳轉（Windows 預設 `Ctrl+G` · Linux 預設 `Alt+G`）
- **檔案開啟 / 儲存 / 選擇資料夾對話框**：
  - 自動讀取目前 Z 序最靠前（最近使用）的檔案管理員視窗所在目錄，立即將對話框切換至該路徑。
  - **儲存對話框保留原檔名**：跳轉目錄時不會清空使用者已輸入或預設的檔名，並保持游標與焦點停留在檔名輸入欄位（Linux Firefox / Chrome 等 GTK3 儲存對話框同樣支援）。
  - **Windows**：原生支援現代 `IFileDialog` 與傳統 `SHBrowseForFolder` 樹狀目錄視窗。
  - **Linux**：支援 GTK2/GTK3/GTK4（含 `xdg-desktop-portal-gtk`）、Qt、銀河麒麟 `peony-qt-filedialog`、統信 UOS `dde-file-dialog` / `dde-select-dialog-x11` 等。
- **終端機快速 `cd`**：
  - **Windows**：自動辨識 Windows Terminal、PowerShell / pwsh、CMD、Git Bash（`mintty`）、WSL，並送出對應切換指令（`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`），全程採用 Unicode 鍵入，不污染剪貼簿。
  - **Linux**：自動辨識 MATE Terminal、UKUI / Kylin Terminal、Deepin Terminal、GNOME Terminal、XFCE4 Terminal、Konsole、Alacritty、Kitty、WezTerm、QTerminal 等終端機，透過剪貼簿安全貼上並自動還原原本的剪貼簿內容。

### 2. 切回對話框自動同步路徑（`click_to_switch`）
- 在檔案管理員瀏覽或切換子資料夾後，直接**切回檔案對話框**時，FolderHop 會自動將對話框同步至該檔案管理員視窗的最新路徑（不搶奪檔案管理員自身焦點）。
- **暫時略過修飾鍵（預設 `Shift`）**：切換前往或返回時按住 `Shift`（可改為 `Alt` / `Ctrl` / `None`），可暫時略過本次自動同步。
- **防誤觸設計**：從桌面或終端機切回對話框不會誤觸發；支援跨強制回應視窗父視窗切換時保留追蹤狀態。

### 3. 輕量化系統匣、圖形設定與 20 國語言
- **零常駐 GUI 記憶體**：僅在雙擊系統匣圖示或右鍵點選「**設定...**」時按需啟動設定子行程，關閉後立即完全釋放渲染資源。
  - **Windows 10/11 & Linux**：現代 `egui` / `eframe` 介面，自動跟隨系統淺色/深色主題。
  - **Windows 7 專用版**：純原生 Win32 控制項介面，靜態連結 CRT，**零 GPU / DX12 / OpenGL / VC++ 執行階段相依性**（執行檔約 1.9 MB）。
- **完整設定功能**：支援快捷鍵錄製與重設、切回自動同步開關、略過修飾鍵選擇、Linux GTK 選擇資料夾自動按 Enter 開關、開機自啟（Windows 管理員排程工作 / Linux `~/.config/autostart/folderhop.desktop`）與 20 國語言即時預覽切換：
  - `zh-CN`、`zh-TW`、`en`、`ja`、`ko`、`fr`、`de`、`es`、`pt`、`it`、`ru`、`uk`、`pl`、`nl`、`tr`、`vi`、`th`、`id`、`ar`、`hi`

### 4. 開箱即用的 Linux GNOME Wayland 支援與預設日誌
- **自動辨識工作階段**：啟動時自動偵測 `X11` 與 `Wayland (GNOME)`，無需手動指定參數。
- **GNOME Wayland 全自動部署**：首次在 Ubuntu 等 GNOME Wayland 桌面執行 `./folderhop` 時，自動安裝對應版本（GNOME 3.36–44 Legacy / GNOME 45+ ESM）的橋接擴充套件 `folderhop@folderhop.dev`，自動同步 GNOME 自訂全域快捷鍵（`gsettings`），並在缺少 `/dev/uinput` 權限時自動彈出一次 `pkexec` 圖形授權視窗完成設定。
- **預設產生診斷日誌**：Windows 與 Linux 皆預設輸出 `folderhop.log`（單次上限 2 MiB），便於隨時排查視窗類別、路徑辨識或快捷鍵狀態。

---

## 支援平台與實測環境

| 平台 | 架構 / 工作階段 | 檔案管理員與對話框支援 | 預設熱鍵 | 備註 |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | 檔案總管（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 內嵌 `requireAdministrator`，相容提權視窗/終端機 |
| **Windows 7 SP1+** | `x86_64` | 檔案總管（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 專用純 Win32 UI + 靜態 CRT 建置，PE `Subsystem 6.1` |
| **銀河麒麟 Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt 對話框 | `Alt+G` | `glibc 2.28` 建置基線，支援 `inotify` + 標題混合定位 |
| **統信 UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` 建置基線，實機驗證 |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | 自動適配 GNOME 3.36–44 與 45+（ESM） |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | 實機驗證 |

---

## 快速開始

### Windows
1. 直接執行 `folderhop.exe`（Windows 7 請使用 `folderhop-win7-x86_64` 下的建置產物）。
2. 程式會常駐於系統匣：
   - **雙擊系統匣圖示**或右鍵點選「**設定...**」開啟圖形設定面板。
   - **Ctrl+G**（或自訂熱鍵）：在檔案對話框 / 終端機視窗一鍵跳轉至最近瀏覽的資料夾。
   - **切回同步**：在檔案總管切好目錄後直接切回檔案對話框即可自動同步。

### Linux（X11 / GNOME Wayland）
1. 賦予執行權限並啟動：
   ```bash
   chmod +x ./folderhop
   ./folderhop
   ```
2. **GNOME Wayland 首次啟動提醒**：
   - 程式會自動彈窗請求一次系統管理員授權（`pkexec`）以設定 `/dev/uinput` 虛擬鍵盤權限。
   - 同時會自動安裝並啟用 GNOME Shell 擴充套件 `folderhop@folderhop.dev`；**首次安裝後請登出桌面並重新登入一次**讓 GNOME Shell 載入擴充套件，之後即可於背景自動使用。

---

## 設定檔 (`config.toml`)

- **Windows 路徑**：與 `folderhop.exe` 同目錄的 `config.toml`
- **Linux 路徑**：`~/.config/folderhop/config.toml`（若設定了 `XDG_CONFIG_HOME` 則位於 `$XDG_CONFIG_HOME/folderhop/config.toml`）

```toml
# 觸發快速跳轉的快捷鍵（支援 Ctrl / Alt / Shift / Win 組合，如 "Ctrl+G"、"Alt+G"）
hotkey = "Ctrl+G" # Linux 預設值為 "Alt+G"

# 從檔案總管切回檔案對話框時，是否自動同步至檔案總管最後所在路徑
click_to_switch = true

# 切往檔案總管或切回對話框時按住此修飾鍵可暫時略過自動同步（支援 "Shift" / "Alt" / "Ctrl" / "None"）
bypass_modifier = "Shift"

# Linux GTK 選擇資料夾對話方塊填入路徑後是否自動按 Enter 確認（預設 true；關閉則僅填路徑，需手動按 Enter 確認）
folder_picker_auto_enter = true

# 介面語言（"auto" 跟隨系統，或指定語言代碼如 "zh-TW" / "en" / "ja" 等）
language = "auto"
```

> 修改後可透過系統匣選單重新載入或重啟生效；在圖形設定視窗點擊「儲存」會自動熱重載設定。

---

## 命令列參數與日誌

| 參數 / 環境變數 | 說明 |
| :--- | :--- |
| `--settings` | 直接啟動圖形設定視窗（單實例，已開啟則置前） |
| `--debug` / `--verbose` / `-v` | 在終端機同步即時輸出詳細診斷日誌 |
| `FOLDERHOP_LOG=1` | 透過環境變數開啟終端機同步日誌輸出 |
| `--trigger` | （Linux GNOME Wayland）由桌面快捷鍵觸發已執行守護程序的跳轉動作 |
| `--setup-wayland` | （Linux GNOME Wayland）手動執行一次擴充套件安裝與 `gsettings` 快捷鍵同步 |

**預設日誌位置**（啟動即自動建立，單次上限 2 MiB）：
- **Windows**：與 `folderhop.exe` 同目錄的 `folderhop.log`（若目錄唯讀則改寫入 `%TEMP%\folderhop.log`，採用 `\r\n` 換行相容 Win7 記事本）
- **Linux**：`~/.config/folderhop/folderhop.log`（或 `$XDG_CONFIG_HOME/folderhop/folderhop.log`）

---

## 從原始碼建置

### 1. Windows 10 / 11（`egui` / `wgpu` UI）

```powershell
cargo test
cargo build --release
```

產物位於 `target\release\folderhop.exe`。

### 2. Windows 7 SP1+（靜態 CRT + 純原生 Win32 UI）

需安裝 Rust `nightly` 工具鏈與 `rust-src` 元件，以及用於 PE 相容性稽核的 Python 3：

```powershell
# 若尚未安裝 nightly 與 rust-src：
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# 選用：測試 win32-ui 特性
cargo test --no-default-features --features win32-ui

# 一鍵建置並自動稽核 PE 標頭與匯入表（Subsystem 6.1）
.\scripts\build-win7.ps1
```

產物輸出於 `dist\folderhop-win7-x86_64\folderhop.exe`。

### 3. Linux 本機建置（於 Kylin / UOS / Ubuntu 直接執行）

```bash
./scripts/build-linux.sh
```

### 4. Windows 下透過 Docker 交叉建置 Linux 多架構版本（`glibc 2.28` 基線）

基於 `debian:buster-slim`，可直接執行於 Kylin V10 / UOS V20（x86_64 與 ARM64）及主流發行版：

```powershell
# 全量 LTO 正式發佈建置（同時輸出 x86_64 與 aarch64）
.\scripts\build-linux.ps1 -Arch all

# 僅建置單一架構：amd64 / arm64
.\scripts\build-linux.ps1 -Arch arm64

# 快速增量除錯建置（關閉 LTO，僅建議開發除錯使用）
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

產物輸出於 `dist\folderhop-linux-x86_64\folderhop` 與 `dist\folderhop-linux-aarch64\folderhop`。

---

## 已知平台特性說明

- **Linux GTK3「選擇資料夾（`SELECT_FOLDER`）」對話方塊行為**：依 GTK3 原生設計，在此類選目錄視窗的 `Ctrl+L` 位址列按下 Enter 會直接確認選取並關閉對話框。FolderHop 預設為自動按 Enter 一步選定（`folder_picker_auto_enter = true`）；若希望先確認或繼續輸入子路徑再手動按 Enter，可在設定介面取消勾選「**選擇資料夾對話方塊自動按 Enter 確認**」。
- **非 GNOME Wayland 桌面環境**：目前 Wayland 原生橋接支援 GNOME Shell（Ubuntu 等）；其他 Wayland 合成器會自動回退至 XWayland / X11 模式執行。
