<div align="center">
  <img src="assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Lightweight Cross-Platform Quick Path Jump for File Dialogs &amp; Terminals</strong></p>
  <p>
    Inspired by Listary · Pure Native Rust · Single Portable Binary · Zero Idle GUI Bloat
  </p>
  <p>
    <img src="https://img.shields.io/badge/Rust-2021-orange?logo=rust" alt="Rust 2021" />
    <img src="https://img.shields.io/badge/Windows-7%20SP1%20%7C%2010%20%7C%2011-0078D6?logo=windows" alt="Windows 7 SP1 | 10 | 11" />
    <img src="https://img.shields.io/badge/Linux-X11%20%7C%20GNOME%20Wayland-FCC624?logo=linux&logoColor=black" alt="Linux X11 & GNOME Wayland" />
    <img src="https://img.shields.io/badge/i18n-20%20Languages-2EA44F" alt="20 Languages" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License: GPL-3.0" /></a>
  </p>
  <p>
    <a href="README.md">简体中文</a> ·
    <strong>English</strong> ·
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

**FolderHop** is a lightweight native utility focused on instant path jumping inside **file dialogs** and **terminal windows**. Whatever directory you have open in your file manager, you can **jump straight to it** inside Open/Save/Folder-Picker dialogs or terminals with a single hotkey—or **automatically sync** to it when returning to a dialog.

## Demo

<p align="center">
  <img src="https://github.com/superholiday/FolderHop-promo/releases/latest/download/readme-hotkey-jump-en.gif" width="820" alt="Ctrl+G Instant Jump while preserving filename and focus" />
  <br />
  <sub><strong>Instant Hotkey Jump (<code>Ctrl+G</code> / <code>Alt+G</code>)</strong>: Jumps straight to your active file manager directory while keeping your typed filename &amp; cursor focus intact</sub>
</p>

<p align="center">
  <img src="https://github.com/superholiday/FolderHop-promo/releases/latest/download/readme-auto-sync-en.gif" width="820" alt="Return-to-dialog auto-sync" />
  <br />
  <sub><strong>Return-to-Dialog Auto-Sync (<code>click_to_switch</code>)</strong>: Browse in your file manager and switch back to sync automatically (hold <code>Shift</code> to bypass)</sub>
</p>

<details>
<summary>Full 1080p60 Promo Videos (with Audio) &amp; WebM Assets</summary>

| Video | 1080p60 MP4 (with BGM &amp; SFX) | Highlights |
| :--- | :--- | :--- |
| **Hero Promo** | [folderhop-01-hero-en.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-01-hero-en.mp4) | Deep-folder pain point, `Ctrl+G` jump preserving filename, return auto-sync &amp; terminal jump |
| **Terminal Workflow** | [folderhop-02-terminal-en.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-02-terminal-en.mp4) | Shell-aware `cd` across PowerShell, CMD, Git Bash, WSL &amp; Linux terminals without touching your clipboard |
| **Cross-Platform &amp; Rust Architecture** | [folderhop-03-crossplatform-en.mp4](https://github.com/superholiday/FolderHop-promo/releases/latest/download/folderhop-03-crossplatform-en.mp4) | Dedicated ~1.9 MB Win7 Win32 build, Win10/11, Kylin / UOS / Ubuntu GNOME Wayland &amp; 20-language live UI |

> All bilingual MP4, GIF, and WebM assets are built and hosted via [FolderHop-promo Releases](https://github.com/superholiday/FolderHop-promo/releases/latest).

</details>

## Core Features

### 1. Instant Hotkey Jump (Windows default `Ctrl+G` · Linux default `Alt+G`)
- **Open / Save / Folder-Picker File Dialogs**:
  - Automatically reads the directory of the topmost (most recently used) file manager window and jumps the active dialog straight to that path.
  - **Save dialog filename preservation**: Changing directory never wipes the user's typed or preset filename, keeping keyboard focus inside the filename field (also supported on Linux GTK3 Save dialogs such as Firefox and Chrome).
  - **Windows**: Natively supports both modern `IFileDialog` and legacy `SHBrowseForFolder` tree dialogs.
  - **Linux**: Supports GTK2/GTK3/GTK4 (including `xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, and UOS `dde-file-dialog` / `dde-select-dialog-x11`.
- **Instant Terminal `cd`**:
  - **Windows**: Automatically detects Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`), and WSL, injecting the matching command (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) via Unicode input without touching the clipboard.
  - **Linux**: Automatically detects MATE Terminal, UKUI / Kylin Terminal, Deepin Terminal, GNOME Terminal, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal, and more, pasting safely via clipboard and restoring previous clipboard contents afterward.

### 2. Return-to-Dialog Auto-Sync (`click_to_switch`)
- After browsing or navigating subfolders in your file manager, simply **switch back to a file dialog** and FolderHop automatically syncs the dialog to that file manager's latest directory without stealing focus.
- **Temporary bypass modifier (default `Shift`)**: Hold `Shift` (configurable to `Alt` / `Ctrl` / `None`) when switching to or from the file manager to skip auto-sync for that transition.
- **Anti-accidental-trigger protection**: Returning from the desktop or a terminal does not trigger unwanted jumps, and pending file manager tracking is preserved across modal owner-window focus hops.

### 3. Lightweight Tray, Settings UI & 20 Built-in Languages
- **Zero idle GUI memory**: The settings window launches on demand as a separate subprocess only when you double-click the tray icon or click **Settings...**; closing it frees all rendering resources immediately.
  - **Windows 10/11 & Linux**: Modern `egui` / `eframe` UI following the system light/dark theme.
  - **Dedicated Windows 7 SP1+ build**: Pure native Win32 control UI with static CRT—**zero GPU / DX12 / OpenGL / VC++ Redistributable dependencies** (~1.9 MB binary).
- **Complete controls**: Hotkey recorder & reset, return-to-dialog auto-sync toggle, bypass modifier selector, Linux GTK folder-picker auto-Enter toggle, autostart (elevated Windows Task Scheduler task / Linux `~/.config/autostart/folderhop.desktop`), and live switching across 20 languages:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Out-of-the-Box GNOME Wayland Support & Default Logging
- **Automatic session detection**: Automatically detects `X11` vs `Wayland (GNOME)` at startup—no manual flags required.
- **Zero-hassle GNOME Wayland setup**: On first launch under GNOME Wayland, `./folderhop` automatically installs the matching GNOME Shell bridge extension (`folderhop@folderhop.dev` for both GNOME 3.36–44 Legacy and GNOME 45+ ESM), syncs the custom shortcut via `gsettings`, and prompts once via `pkexec` to configure `/dev/uinput`.
- **Default diagnostic logging**: Both Windows and Linux automatically write `folderhop.log` (capped at 2 MiB per session) so window classes, path resolution, and hotkeys are easy to inspect.

---

## Supported Platforms & Verified Environments

| Platform | Arch / Session | File Manager & Dialog Support | Default Hotkey | Notes |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Embedded `requireAdministrator` manifest for elevated dialogs/terminals |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Dedicated pure Win32 UI + static CRT build, PE `Subsystem 6.1` |
| **Kylin V10 (银河麒麟)** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt dialogs | `Alt+G` | `glibc 2.28` baseline, `inotify` + title hybrid path resolution |
| **UOS V20 (统信)** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` baseline, live-verified |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Auto-adapts to GNOME 3.36–44 & 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Live-verified |

---

## Quick Start

### Windows
1. Run `folderhop.exe` (for Windows 7, use the build from `folderhop-win7-x86_64`).
2. FolderHop runs quietly in the system tray:
   - **Double-click the tray icon** or right-click **Settings...** to open the configuration UI.
   - **Ctrl+G** (or your custom hotkey): Jump immediately inside any file dialog or terminal to the most recently used Explorer directory.
   - **Auto-sync**: Navigate in Explorer and switch back to the file dialog to sync automatically.

### Linux (X11 / GNOME Wayland)
1. Make executable and launch:
   ```bash
   chmod +x ./folderhop
   ./folderhop
   ```
2. **GNOME Wayland first-run note**:
   - FolderHop will show a one-time graphical `pkexec` prompt to authorize `/dev/uinput`.
   - It also auto-installs and enables the `folderhop@folderhop.dev` GNOME Shell extension; **log out and log back in once** after the first install so GNOME Shell loads the extension.

---

## Configuration (`config.toml`)

- **Windows**: `config.toml` next to `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (or `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Global jump hotkey (supports Ctrl / Alt / Shift / Win, e.g. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux default is "Alt+G"

# Automatically sync dialog path when returning from Explorer to a file dialog
click_to_switch = true

# Hold this modifier when switching to Explorer or back to skip auto-sync ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Auto-press Enter in Linux GTK folder-picker dialogs after pasting path (default true; set false to confirm manually)
folder_picker_auto_enter = true

# UI language ("auto" to follow system language, or a code like "en", "zh-CN", "ja")
language = "auto"
```

> Changes can be reloaded from the tray menu or applied immediately by clicking **Save** in the Settings UI.

---

## CLI Flags & Logging

| Flag / Env Var | Description |
| :--- | :--- |
| `--settings` | Launch the Settings window directly (single-instance; brings existing window to front) |
| `--debug` / `--verbose` / `-v` | Mirror detailed diagnostic logs to stderr in real time |
| `FOLDERHOP_LOG=1` | Enable real-time stderr log output via environment variable |
| `--trigger` | (Linux GNOME Wayland) Trigger a jump on the running daemon from a desktop shortcut |
| `--setup-wayland` | (Linux GNOME Wayland) Manually install the extension and sync the `gsettings` shortcut |

**Default log path** (automatically created at startup, capped at 2 MiB per session):
- **Windows**: `folderhop.log` next to `folderhop.exe` (falls back to `%TEMP%\folderhop.log`; uses `\r\n` for Windows 7 Notepad compatibility)
- **Linux**: `~/.config/folderhop/folderhop.log` (or `$XDG_CONFIG_HOME/folderhop/folderhop.log`)

---

## Build From Source

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)

```powershell
cargo test
cargo build --release
```

Output binary: `target\release\folderhop.exe`.

### 2. Windows 7 SP1+ (Static CRT + Pure Win32 UI)

Requires Rust `nightly` with `rust-src` and Python 3 for the PE compatibility audit:

```powershell
# Install nightly & rust-src if not already installed:
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# Optional: run tests with the win32-ui feature
cargo test --no-default-features --features win32-ui

# Build & audit PE headers and import table (Subsystem 6.1)
.\scripts\build-win7.ps1
```

Output binary: `dist\folderhop-win7-x86_64\folderhop.exe`.

### 3. Linux Native Build (Directly on Kylin / UOS / Ubuntu)

```bash
./scripts/build-linux.sh
```

### 4. Linux Multi-Arch Docker Cross-Build from Windows (`glibc 2.28` Baseline)

Built inside `debian:buster-slim` for broad compatibility with Kylin V10, UOS V20 (`x86_64` and `aarch64`), Ubuntu, and Xubuntu:

```powershell
# Full-LTO release build for both x86_64 and aarch64
.\scripts\build-linux.ps1 -Arch all

# Single architecture: amd64 / arm64
.\scripts\build-linux.ps1 -Arch arm64

# Fast no-LTO incremental dev build
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

Output binaries: `dist\folderhop-linux-x86_64\folderhop` and `dist\folderhop-linux-aarch64\folderhop`.

---

## Known Platform Notes

- **Linux GTK3 `SELECT_FOLDER` dialogs**: By GTK3's own design, pressing `Enter` in the `Ctrl+L` location bar of a folder-picker dialog immediately confirms and closes the dialog. FolderHop defaults to `folder_picker_auto_enter = true` (one-step auto-confirm); if you prefer reviewing or completing a subpath before confirming manually, uncheck **Auto-confirm folder picker dialogs (Enter)** in Settings.
- **Non-GNOME Wayland compositors**: Native Wayland bridging currently targets GNOME Shell (e.g. Ubuntu). Other Wayland compositors automatically fall back to XWayland/X11 mode.

---

## License

This project is licensed under the [GNU General Public License v3.0 (GPL-3.0)](LICENSE).
