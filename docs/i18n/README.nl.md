<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Lichtgewicht platformonafhankelijke tool voor razendsnelle padsprongen in bestandsdialogen &amp; terminals</strong></p>
  <p>
    Geïnspireerd door Listary · Puur native Rust · Eén draagbaar bestand · Geen GUI-geheugengebruik in rust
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
    <strong>Nederlands</strong> ·
    <a href="README.tr.md">Türkçe</a> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.th.md">ไทย</a> ·
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** is een lichte native tool gericht op directe padwissels in **bestandsdialogen** en **terminalvensters**. Welke map ook geopend is in uw bestandsbeheerder, u springt er **direct naartoe** met één sneltoets of **synchroniseert automatisch** bij terugkeer naar een dialoogvenster.

## Belangrijkste functies

### 1. Direct springen via sneltoets (Windows standaard `Ctrl+G` · Linux `Alt+G`)
- **Openen- / Opslaan- / Mapselectiedialogen**:
  - Leest automatisch de map van het laatst actieve bestandsbeheervenster en navigeert er direct naartoe.
  - **Bestandsnaam behouden bij Opslaan**: wist ingevoerde of voorgestelde bestandsnamen niet en houdt de focus op het naamveld (ook bij Linux GTK3-opslaandialogen zoals Firefox en Chrome).
  - **Windows**: native ondersteuning voor moderne `IFileDialog` en klassieke `SHBrowseForFolder`-vensters.
  - **Linux**: ondersteunt GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, enz.
- **Snel `cd` in terminals**:
  - **Windows**: herkent Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) en WSL en stuurt het juiste commando (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) via Unicode zonder het klembord aan te raken.
  - **Linux**: herkent MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal en herstelt het klembord na plakken.

### 2. Automatisch synchroniseren bij terugkeer naar dialoog (`click_to_switch`)
- **Keer terug naar een bestandsdialoog** na het bladeren in de bestandsbeheerder en FolderHop neemt het nieuwste pad over zonder focus te stelen.
- **Tijdelijke uitzonderingstoets (standaard `Shift`)**: houd `Shift` (`Alt` / `Ctrl` / `None`) ingedrukt om die ene keer over te slaan.
- **Bescherming tegen onbedoelde activering**: activeert niet bij terugkeer vanaf het bureaublad of een terminal.

### 3. Licht systeemvak, grafische instellingen & 20 talen
- **Nul GUI-geheugen in rust**: het instellingenvenster draait alleen als los subproces wanneer u dubbelklikt op het pictogram of **Instellingen...** kiest.
  - **Windows 10/11 & Linux**: moderne `egui` / `eframe`-interface die het lichte/donkere systeemthema volgt.
  - **Speciale Windows 7 SP1+ build**: pure Win32-UI met statische CRT — **geen GPU / DX12 / OpenGL / VC++ Redistributable nodig** (~1,9 MB).
- **Volledige opties**: sneltoetsopname, auto-synchronisatie, uitzonderingstoets, automatische Enter bij Linux GTK-mapdialogen, automatisch opstarten en 20 talen:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Klaar voor GNOME Wayland & standaard logging
- **Automatische sessiedetectie**: onderscheidt automatisch `X11` en `Wayland (GNOME)`.
- **Automatische GNOME Wayland-installatie**: installeert automatisch `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy en GNOME 45+ ESM), synchroniseert `gsettings` en vraagt eenmalig `/dev/uinput`-toegang via `pkexec`.
- **Standaard diagnoselog**: schrijft automatisch `folderhop.log` (max. 2 MiB per sessie) op Windows en Linux.

---

## Ondersteunde & geteste platforms

| Platform | Architectuur / Sessie | Bestandsbeheer & Dialogen | Standaard sneltoets | Opmerkingen |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Verkenner (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Ingebouwd `requireAdministrator`-manifest |
| **Windows 7 SP1+** | `x86_64` | Verkenner (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Pure Win32-UI + statische CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | `glibc 2.28`-basis, `inotify` + titelresolutie |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28`-basis, live getest |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Past zich aan GNOME 3.36–44 & 45+ (ESM) aan |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Live getest |

---

## Snelstart

### Windows
1. Start `folderhop.exe` (gebruik op Windows 7 de build uit `folderhop-win7-x86_64`).
2. Dubbelklik op het systeemvakpictogram voor Instellingen of gebruik **Ctrl+G** in dialogen of terminals.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Bevestig op **GNOME Wayland** eenmalig het `pkexec`-venster voor `/dev/uinput` en **log eenmaal uit en weer in** zodat GNOME Shell `folderhop@folderhop.dev` laadt.

---

## Configuratie (`config.toml`)

- **Windows**: `config.toml` naast `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (of `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Globale sprongsneltoets (Ctrl / Alt / Shift / Win, bijv. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux standaard is "Alt+G"

# Pad automatisch synchroniseren bij terugkeer van Verkenner naar een bestandsdialoog
click_to_switch = true

# Houd deze toets ingedrukt tijdens het wisselen om automatische synchronisatie over te slaan ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Automatisch op Enter drukken in Linux GTK-mapselectiedialogen (standaard true; false voor handmatig bevestigen)
folder_picker_auto_enter = true

# Interfacetaal ("auto" volgt het systeem, of een code zoals "nl", "en", "zh-CN")
language = "auto"
```

---

## CLI-opties & Logging

| Optie / Omgevingsvariabele | Beschrijving |
| :--- | :--- |
| `--settings` | Opent het instellingenvenster rechtstreeks |
| `--debug` / `--verbose` / `-v` | Toont uitgebreide diagnoselogs live op `stderr` |
| `FOLDERHOP_LOG=1` | Schakelt live `stderr`-logging in via omgevingsvariabele |
| `--trigger` | (Linux GNOME Wayland) Activeert sprong op actieve daemon |
| `--setup-wayland` | (Linux GNOME Wayland) Installeert extensie & synchroniseert `gsettings` handmatig |

**Standaard loglocatie**: Windows in `folderhop.log` naast `folderhop.exe` (of `%TEMP%\folderhop.log`, `\r\n`-regeleinden); Linux in `~/.config/folderhop/folderhop.log`.

---

## Zelf bouwen vanaf broncode

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Statische CRT + Pure Win32-UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Native Linux-build
```bash
./scripts/build-linux.sh
```

### 4. Multi-arch Docker cross-build vanaf Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Bekende platformopmerkingen

- **GTK3-mapselectiedialogen (`SELECT_FOLDER`)**: door het ontwerp van GTK3 bevestigt en sluit `Enter` in de `Ctrl+L`-locatiebalk het venster direct. FolderHop gebruikt standaard `folder_picker_auto_enter = true`; schakel dit uit in Instellingen als u eerst wilt controleren voordat u handmatig op Enter drukt.
- **Niet-GNOME Wayland-compositors**: de native Wayland-bridge richt zich op GNOME Shell; andere compositors vallen automatisch terug op XWayland / X11.
