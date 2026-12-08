<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Leichtgewichtiges plattformübergreifendes Tool für schnelle Pfadsprünge in Dateidialogen &amp; Terminals</strong></p>
  <p>
    Inspiriert von Listary · Reines natives Rust · Einzelne portable Datei · Null GUI-Speicherbedarf im Leerlauf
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
    <strong>Deutsch</strong> ·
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

**FolderHop** ist ein schlankes natives Dienstprogramm für blitzschnelle Pfadwechsel in **Dateidialogen** und **Terminalfenstern**. Welches Verzeichnis auch immer in Ihrem Dateimanager geöffnet ist – Sie können per Hotkey **sofort dorthin springen** oder beim Zurückwechseln in einen Dialog **automatisch synchronisieren**.

## Hauptfunktionen

### 1. Blitzschneller Hotkey-Sprung (Windows Standard `Ctrl+G` · Linux Standard `Alt+G`)
- **Öffnen- / Speichern- / Ordnerauswahldialoge**:
  - Liest automatisch das Verzeichnis des zuletzt aktiven Dateimanager-Fensters aus und wechselt den Dialog sofort dorthin.
  - **Dateinamenerhalt beim Speichern**: Bereits eingegebene oder vorgeschlagene Dateinamen bleiben erhalten und der Fokus bleibt im Dateinamenfeld (auch in GTK3-Speicherdialogen unter Linux, z. B. Firefox & Chrome).
  - **Windows**: Native Unterstützung für moderne `IFileDialog`- und klassische `SHBrowseForFolder`-Dialoge.
  - **Linux**: Unterstützt GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` usw.
- **Schnelles `cd` im Terminal**:
  - **Windows**: Erkennt Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) sowie WSL und sendet den passenden Befehl (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) per Unicode-Eingabe ohne Zwischenablage.
  - **Linux**: Erkennt MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal und stellt nach dem Einfügen den vorherigen Inhalt der Zwischenablage wieder her.

### 2. Auto-Abgleich bei Rückkehr zum Dialog (`click_to_switch`)
- Nach der Navigation im Dateimanager genügt es, **zurück zum Dateidialog zu wechseln**, damit FolderHop den Pfad automatisch übernimmt – ohne dem Dateimanager den Fokus zu stehlen.
- **Temporäre Ausnahmetaste (Standard `Shift`)**: Halten Sie `Shift` (änderbar in `Alt` / `Ctrl` / `None`) gedrückt, um die Synchronisierung einmalig zu überspringen.
- **Fehlauslösungsschutz**: Kein Sprung bei Rückkehr vom Desktop oder Terminal; Status bleibt über modale Besitzerfenster hinweg erhalten.

### 3. Schlankes Tray-Icon, Einstellungs-UI & 20 Sprachen
- **Kein GUI-Speicherbedarf im Hintergrund**: Das Einstellungsfenster startet erst bei Doppelklick auf das Tray-Icon oder über **Einstellungen...** als eigener Subprozess.
  - **Windows 10/11 & Linux**: Moderne `egui` / `eframe`-Oberfläche passend zum Hell-/Dunkelmodus des Systems.
  - **Eigener Build für Windows 7 SP1+**: Reine Win32-Steuerelemente mit statischem CRT — **ohne GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 MB).
- **Vollständige Steuerung**: Hotkey-Aufnahme & -Reset, Auto-Abgleich, Ausnahmetaste, automatisches Enter bei GTK-Ordnerdialogen (Linux), Autostart und Echtzeit-Wechsel zwischen 20 Sprachen:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Sofort einsatzbereite GNOME-Wayland-Unterstützung & Standard-Logging
- **Automatische Sitzungserkennung**: Unterscheidet beim Start selbstständig zwischen `X11` und `Wayland (GNOME)`.
- **Automatische GNOME-Wayland-Einrichtung**: Installiert beim ersten Start automatisch die passende GNOME-Shell-Erweiterung (`folderhop@folderhop.dev` für GNOME 3.36–44 Legacy sowie GNOME 45+ ESM), synchronisiert das `gsettings`-Tastenkürzel und fordert einmalig per `pkexec` Rechte für `/dev/uinput` an.
- **Standard-Diagnoselog**: Windows und Linux schreiben standardmäßig `folderhop.log` (max. 2 MiB pro Sitzung).

---

## Unterstützte Plattformen & Getestete Umgebungen

| Plattform | Architektur / Sitzung | Dateimanager & Dialoge | Standard-Hotkey | Hinweise |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Eingebettetes `requireAdministrator`-Manifest |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Reine Win32-UI + statisches CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | `glibc 2.28`-Basis, Hybridauflösung via `inotify` + Titel |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28`-Basis, live getestet |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Automatisch für GNOME 3.36–44 & 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Live getestet |

---

## Schnellstart

### Windows
1. Starten Sie `folderhop.exe` (unter Windows 7 den Build aus `folderhop-win7-x86_64` verwenden).
2. Doppelklick auf das Tray-Icon öffnet die Einstellungen; mit **Ctrl+G** springen Sie in Dateidialogen oder Terminals sofort zum Explorer-Pfad.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Unter **GNOME Wayland** bestätigen Sie einmalig den `pkexec`-Dialog für `/dev/uinput` und **melden sich danach einmal ab und wieder an**, damit GNOME Shell die Erweiterung `folderhop@folderhop.dev` lädt.

---

## Konfiguration (`config.toml`)

- **Windows**: `config.toml` neben `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (bzw. `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Globales Sprung-Tastenkürzel (Ctrl / Alt / Shift / Win, z. B. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux-Standard ist "Alt+G"

# Pfad automatisch übernehmen, wenn man vom Explorer zum Dateidialog zurückkehrt
click_to_switch = true

# Taste gedrückt halten, um Auto-Sync zu überspringen ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# In Linux-GTK-Ordnerdialogen nach dem Einfügen automatisch Enter drücken (Standard true; false für manuelle Bestätigung)
folder_picker_auto_enter = true

# Oberflächensprache ("auto" für Systemsprache oder Code wie "de", "en", "zh-CN")
language = "auto"
```

---

## CLI-Parameter & Logging

| Parameter / Variable | Beschreibung |
| :--- | :--- |
| `--settings` | Einstellungsfenster direkt öffnen |
| `--debug` / `--verbose` / `-v` | Diagnose-Logs zusätzlich live auf `stderr` ausgeben |
| `FOLDERHOP_LOG=1` | Live-`stderr`-Ausgabe per Umgebungsvariable aktivieren |
| `--trigger` | (Linux GNOME Wayland) Sprung im laufenden Daemon auslösen |
| `--setup-wayland` | (Linux GNOME Wayland) Erweiterung und `gsettings`-Kürzel manuell einrichten |

**Standard-Logpfad**: Windows unter `folderhop.log` neben `folderhop.exe` (oder `%TEMP%\folderhop.log`, `\r\n`-Zeilenenden); Linux unter `~/.config/folderhop/folderhop.log`.

---

## Aus dem Quellcode bauen

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Statisches CRT + Reine Win32-UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Nativer Linux-Build
```bash
./scripts/build-linux.sh
```

### 4. Multi-Arch-Docker-Cross-Build unter Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Bekannte Plattformhinweise

- **GTK3-Ordnerauswahldialoge (`SELECT_FOLDER`)**: Konstruktionsbedingt bestätigt und schließt ein `Enter` in der `Ctrl+L`-Adressleiste den Dialog sofort. FolderHop aktiviert standardmäßig `folder_picker_auto_enter = true`; deaktivieren Sie **Ordnerauswahldialoge automatisch mit Enter bestätigen** in den Einstellungen, wenn Sie vorher manuell prüfen möchten.
- **Andere Wayland-Compositoren**: Die native Wayland-Brücke unterstützt GNOME Shell; andere Compositoren fallen automatisch auf XWayland / X11 zurück.
