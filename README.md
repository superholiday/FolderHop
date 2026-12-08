<div align="center">
  <img src="assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>轻量级跨平台文件对话框与终端路径极速跳转工具</strong></p>
  <p>
    灵感源自 Listary · 纯 Rust 原生构建 · 单文件免安装 · 零后台常驻渲染开销
  </p>
  <p>
    <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/Windows-7%20SP1%20%7C%2010%20%7C%2011-0078D6?logo=windows" alt="Windows 7 SP1 | 10 | 11" />
    <img src="https://img.shields.io/badge/Linux-X11%20%7C%20GNOME%20Wayland-FCC624?logo=linux&logoColor=black" alt="Linux X11 & GNOME Wayland" />
    <img src="https://img.shields.io/badge/i18n-20%20Languages-2EA44F" alt="20 Languages" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License: GPL-3.0" /></a>
  </p>
  <p>
    <strong>简体中文</strong> ·
    <a href="README.en.md">English</a> ·
    <a href="docs/i18n/README.zh-TW.md">繁體中文</a> ·
    <a href="docs/i18n/README.ja.md">日本語</a> ·
    <a href="docs/i18n/README.ko.md">한국어</a> ·
    <a href="docs/i18n/README.fr.md">Français</a> ·
    <a href="docs/i18n/README.de.md">Deutsch</a> ·
    <a href="docs/i18n/README.es.md">Español</a> ·
    <a href="docs/i18n/README.pt.md">Português</a> ·
    <a href="docs/i18n/README.it.md">Italiano</a><br/>
    <a href="docs/i18n/README.ru.md">Русский</a> ·
    <a href="docs/i18n/README.uk.md">Українська</a> ·
    <a href="docs/i18n/README.pl.md">Polski</a> ·
    <a href="docs/i18n/README.nl.md">Nederlands</a> ·
    <a href="docs/i18n/README.tr.md">Türkçe</a> ·
    <a href="docs/i18n/README.vi.md">Tiếng Việt</a> ·
    <a href="docs/i18n/README.th.md">ไทย</a> ·
    <a href="docs/i18n/README.id.md">Bahasa Indonesia</a> ·
    <a href="docs/i18n/README.ar.md">العربية</a> ·
    <a href="docs/i18n/README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop（文件夹快跳）** 是一款专注于「**文件对话框**」与「**终端窗口**」路径跳转的小巧原生工具：你在文件管理器中打开了哪个目录，在保存/打开弹窗或终端里就能**一键直达**，或者切回对话框时**自动同步**过去。

## 效果演示

<p align="center">
  <img src="https://github.com/superholiday/FolderHop-promo/releases/latest/download/readme-hotkey-jump-zh.gif" width="820" alt="Ctrl+G 一键跳转并保留原文件名与焦点" />
  <br />
  <sub><strong>快捷键一键直达（<code>Ctrl+G</code> / <code>Alt+G</code>）</strong>：瞬间跳转到最近访问的文件管理器目录，完整保留已输入文件名与焦点</sub>
</p>

<p align="center">
  <img src="https://github.com/superholiday/FolderHop-promo/releases/latest/download/readme-auto-sync-zh.gif" width="820" alt="切回对话框自动同步路径" />
  <br />
  <sub><strong>切回对话框自动同步（<code>click_to_switch</code>）</strong>：在文件管理器浏览目录后切回对话框自动同步（按住 <code>Shift</code> 可临时豁免）</sub>
</p>

<details>
<summary>完整宣传片下载与高清媒体（1080p60 MP4 含音效 &amp; WebM）</summary>

| 专题 | 1080p60 MP4（含背景配乐与交互音效） | 说明 |
| :--- | :--- | :--- |
| **主宣传片《一秒直达》** | [folderhop-01-hero-zh.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-01-hero-zh.mp4) | 痛点对比、`Ctrl+G` 保留文件名直达、切回自动同步与终端快跳全景演示 |
| **开发者终端专场** | [folderhop-02-terminal-zh.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-02-terminal-zh.mp4) | PowerShell / CMD / Git Bash / WSL / Linux Terminal 多 Shell 自动适配与零剪贴板污染 |
| **跨平台与 Rust 架构篇** | [folderhop-03-crossplatform-zh.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-03-crossplatform-zh.mp4) | Win7 1.9 MB 纯 Win32 版、Win10/11、银河麒麟 / 统信 UOS / Ubuntu GNOME Wayland、20 国语言实时切换 |

> 所有版本（中/英双语 MP4、GIF、WebM）由 [FolderHop-promo](https://github.com/superholiday/FolderHop-promo/releases/latest) 自动化流水线统一构建与托管。

</details>

## 核心功能

### 1. 快捷键极速跳转（Windows 默认 `Ctrl+G` · Linux 默认 `Alt+G`）
- **文件打开 / 保存 / 选择文件夹对话框**：
  - 自动读取当前 Z 序最靠前（最近使用）的文件管理器窗口所在目录，立即把对话框跳转到该路径。
  - **保存对话框保留原文件名**：跳转目录时不会清空用户已输入或预设的文件名，并保持光标/焦点留在文件名输入区（Linux Firefox/Chrome 等 GTK3 保存框同样支持）。
  - **Windows**：原生支持现代 `IFileDialog` 与老式 `SHBrowseForFolder` 树形目录弹窗。
  - **Linux**：支持 GTK2/GTK3/GTK4（含 `xdg-desktop-portal-gtk`）、Qt、银河麒麟 `peony-qt-filedialog`、统信 UOS `dde-file-dialog` / `dde-select-dialog-x11` 等。
- **终端快速 `cd`**：
  - **Windows**：自动识别 Windows Terminal、PowerShell / pwsh、CMD、Git Bash（`mintty`）、WSL，并下发对应切换命令（`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`），全程通过 Unicode 键入，不污染剪贴板。
  - **Linux**：自动识别 MATE Terminal、UKUI / Kylin Terminal、Deepin Terminal、GNOME Terminal、XFCE4 Terminal、Konsole、Alacritty、Kitty、WezTerm、QTerminal 等终端，通过剪贴板安全粘贴并自动恢复原剪贴板内容。

### 2. 切回对话框自动同步路径（`click_to_switch`）
- 先在文件管理器里浏览、切换目录，再**切回文件对话框**时，FolderHop 会自动将对话框同步到该文件管理器窗口的最新路径（不抢夺文件管理器自身焦点）。
- **临时豁免键（默认 `Shift`）**：切去文件管理器或切回对话框时按住 `Shift`（可改为 `Alt` / `Ctrl` / `None`），可临时跳过本次自动同步。
- **防误触设计**：切到桌面空白处或终端窗口后切回对话框不会误触发；支持跨模态弹窗父窗口的焦点切换保留。

### 3. 轻量化系统托盘、图形设置与 20 国语言
- **零常驻 GUI 内存**：仅在双击托盘图标或右键点击「**设置...**」时按需启动设置子进程，关闭即完全释放渲染资源。
  - **Windows 10/11 & Linux**：现代 `egui` / `eframe` 界面，自动跟随系统浅色/深色主题。
  - **Windows 7 专用版**：纯原生 Win32 控件界面，静态链接 CRT，**零 GPU / DX12 / OpenGL / VC++ 运行库依赖**（可执行文件约 1.9 MB）。
- **设置项齐全**：支持快捷键录制与重置、切回自动同步开关、豁免修饰键选择、Linux GTK 选择文件夹自动回车开关、开机自启（Windows 管理员计划任务 / Linux `~/.config/autostart/folderhop.desktop`）以及 20 国语言实时预览切换：
  - `zh-CN`、`zh-TW`、`en`、`ja`、`ko`、`fr`、`de`、`es`、`pt`、`it`、`ru`、`uk`、`pl`、`nl`、`tr`、`vi`、`th`、`id`、`ar`、`hi`

### 4. 开箱即用的 Linux GNOME Wayland 支持与默认日志
- **会话自动识别**：启动时自动识别 `X11` 与 `Wayland (GNOME)`，无需手动切换模式。
- **GNOME Wayland 全自动部署**：首次在 Ubuntu 等 GNOME Wayland 桌面运行 `./folderhop` 时，自动安装对应版本（GNOME 3.36–44 Legacy / GNOME 45+ ESM）的桥接扩展 `folderhop@folderhop.dev`，自动同步 GNOME 全局自定义快捷键（`gsettings`），并在缺少 `/dev/uinput` 权限时自动弹出一次 `pkexec` 图形授权窗口完成配置。
- **默认生成诊断日志**：Windows 与 Linux 均默认生成 `folderhop.log`（单次运行上限 2 MiB），便于第一时间定位窗口类、路径识别或快捷键问题。

---

## 支持平台与实测环境

| 平台 | 架构 / 会话 | 文件管理器与对话框支持 | 默认热键 | 备注 |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | 资源管理器（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 内嵌 `requireAdministrator`，兼容提权弹窗/终端 |
| **Windows 7 SP1+** | `x86_64` | 资源管理器（`CabinetWClass`） / Total Commander (`TTOTAL_CMD`)· `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 专用纯 Win32 UI + 静态 CRT 构建，PE `Subsystem 6.1` |
| **银河麒麟 Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt 对话框 | `Alt+G` | `glibc 2.28` 构建基线，支持 `inotify` + 标题混合定位 |
| **统信 UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` 构建基线，实测验证 |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | 自动适配 GNOME 3.36–44 与 45+（ESM） |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | 实测验证 |

---

## 快速使用

### Windows
1. 直接运行 `folderhop.exe`（Windows 7 请使用 `folderhop-win7-x86_64` 下的构建产物）。
2. 程序会在系统托盘常驻：
   - **双击托盘图标**或右键「**设置...**」打开图形配置面板。
   - **Ctrl+G**（或自定义热键）：在文件对话框 / 终端窗口中一键跳转到最近访问的文件夹。
   - **切回同步**：在资源管理器中切好目录后直接切回文件对话框即可自动跳转。

### Linux（X11 / GNOME Wayland）
1. 赋予可执行权限并运行：
   ```bash
   chmod +x ./folderhop
   ./folderhop
   ```
2. **GNOME Wayland 首次运行提示**：
   - 程序会自动弹窗请求一次系统管理员授权（`pkexec`）以配置 `/dev/uinput` 虚拟键盘规则。
   - 同时会自动安装并启用 GNOME Shell 扩展 `folderhop@folderhop.dev`；**首次安装扩展后需注销桌面并重新登录一次**使其被 GNOME Shell 加载，之后即可后台自动唤醒使用。

---

## 配置文件 (`config.toml`)

- **Windows 路径**：与 `folderhop.exe` 同目录的 `config.toml`
- **Linux 路径**：`~/.config/folderhop/config.toml`（若设置了 `XDG_CONFIG_HOME` 则位于 `$XDG_CONFIG_HOME/folderhop/config.toml`）

```toml
# 触发快速跳转的快捷键（支持 Ctrl / Alt / Shift / Win 组合，如 "Ctrl+G"、"Alt+G"）
hotkey = "Ctrl+G" # Linux 默认值为 "Alt+G"

# 从资源管理器切回文件对话框时，是否自动同步到资源管理器最后所在路径
click_to_switch = true

# 切去资源管理器或切回对话框时按住此修饰键可临时跳过自动同步（支持 "Shift" / "Alt" / "Ctrl" / "None"）
bypass_modifier = "Shift"

# Linux GTK 选择文件夹对话框填入路径后是否自动回车确认（默认 true；关闭则仅填路径，需手动按回车确认）
folder_picker_auto_enter = true

# 界面语言（"auto" 跟随系统，或指定语言代码如 "zh-CN" / "en" / "ja" 等）
language = "auto"
```

> 修改后可通过托盘菜单或重启立即生效；在图形设置窗口点「保存」会自动热重载配置。

---

## 命令行参数与日志

| 参数 / 环境变量 | 说明 |
| :--- | :--- |
| `--settings` | 直接启动图形设置窗口（单实例，已打开则置前） |
| `--debug` / `--verbose` / `-v` | 在控制台同步实时打印详细诊断日志 |
| `FOLDERHOP_LOG=1` | 环境变量方式开启控制台同步日志输出 |
| `--trigger` | （Linux GNOME Wayland）由桌面快捷键触发已运行守护进程的跳转逻辑 |
| `--setup-wayland` | （Linux GNOME Wayland）手动执行一次扩展安装与 `gsettings` 快捷键同步 |

**默认日志位置**（启动即自动生成，单次上限 2 MiB）：
- **Windows**：与 `folderhop.exe` 同目录的 `folderhop.log`（若目录只读则回退至 `%TEMP%\folderhop.log`，采用 `\r\n` 换行以兼容 Win7 记事本）
- **Linux**：`~/.config/folderhop/folderhop.log`（或 `$XDG_CONFIG_HOME/folderhop/folderhop.log`）

---

## 从源码构建

### 1. Windows 10 / 11（`egui` / `wgpu` UI）

```powershell
cargo test
cargo build --release
```

产物位于 `target\release\folderhop.exe`。

### 2. Windows 7 SP1+（静态 CRT + 纯原生 Win32 UI）

构建环境需要 Rust `nightly` 工具链与 `rust-src` 组件，以及用于 PE 兼容审计的 Python 3：

```powershell
# 如尚未安装 nightly 与 rust-src：
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# 可选：测试 win32-ui 特性
cargo test --no-default-features --features win32-ui

# 一键构建并自动审计 PE 头与导入表（Subsystem 6.1）
.\scripts\build-win7.ps1
```

产物输出在 `dist\folderhop-win7-x86_64\folderhop.exe`。

### 3. Linux 本机构建（直接在 Kylin / UOS / Ubuntu 中运行）

```bash
./scripts/build-linux.sh
```

### 4. Windows 下通过 Docker 交叉构建 Linux 多架构版本（`glibc 2.28` 基线）

基于 `debian:buster-slim`，输出可直接运行于 Kylin V10 / UOS V20（x86_64 与飞腾/鲲鹏 ARM64）及主流发行版：

```powershell
# 全量 LTO 正式发布构建（同时输出 x86_64 与 aarch64）
.\scripts\build-linux.ps1 -Arch all

# 仅构建单个架构：amd64 / arm64
.\scripts\build-linux.ps1 -Arch arm64

# 快速增量调试构建（关闭 LTO，仅建议开发调试使用）
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

产物输出在 `dist\folderhop-linux-x86_64\folderhop` 与 `dist\folderhop-linux-aarch64\folderhop`。

---

## 已知平台特性说明

- **Linux GTK3「选择文件夹（`SELECT_FOLDER`）」对话框行为**：根据 GTK3 原生实现，在这类选目录弹窗中通过 `Ctrl+L` 地址栏按回车会直接确认选中该目录并关闭对话框。FolderHop 默认配置为自动回车一步选定（`folder_picker_auto_enter = true`）；若希望先核对或继续补全子路径再手动回车，可在设置界面取消勾选「**选择文件夹对话框自动回车确认**」。
- **非 GNOME Wayland 桌面环境**：目前 Wayland 原生桥接支持 GNOME Shell（Ubuntu 等）；其他 Wayland 合成器会自动回退运行于 XWayland / X11 模式。

---

## 开源协议

本项目基于 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 开源协议发布。
