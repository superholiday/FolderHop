<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Lekkie wieloplatformowe narzędzie do błyskawicznych skoków do folderów w oknach dialogowych i terminalach</strong></p>
  <p>
    Inspirowane Listary · Czysty natywny Rust · Pojedynczy plik przenośny · Zero zużycia pamięci GUI w spoczynku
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
    <strong>Polski</strong> ·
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

**FolderHop** to lekkie natywne narzędzie skupione na natychmiastowym przełączaniu ścieżek w **oknach dialogowych plików** i **terminalach**. Niezależnie od tego, jaki katalog masz otwarty w menedżerze plików, możesz **przejść do niego jednym skrótem** lub **automatycznie zsynchronizować** ścieżkę po powrocie do okna dialogowego.

## Główne funkcje

### 1. Natychmiastowy skok skrótem (domyślnie Windows `Ctrl+G` · Linux `Alt+G`)
- **Okna Otwórz / Zapisz / Wybierz folder**:
  - Automatycznie odczytuje katalog ostatnio aktywnego okna menedżera plików i przenosi tam okno dialogowe.
  - **Zachowanie nazwy pliku przy zapisie**: nie usuwa wpisanej ani domyślnej nazwy pliku i utrzymuje fokus w polu nazwy (również w oknach GTK3 na Linuksie, np. Firefox i Chrome).
  - **Windows**: natywna obsługa nowoczesnego `IFileDialog` oraz klasycznego drzewa `SHBrowseForFolder`.
  - **Linux**: zgodność z GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` itd.
- **Szybkie `cd` w terminalu**:
  - **Windows**: wykrywa Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) i WSL, wysyłając odpowiednie polecenie (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) przez Unicode bez dotykania schowka.
  - **Linux**: wykrywa MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal i przywraca schowek po wklejeniu.

### 2. Auto-synchronizacja po powrocie do okna dialogowego (`click_to_switch`)
- Po przejściu do folderu w menedżerze plików **wróć po prostu do okna dialogowego**, a FolderHop zsynchronizuje ścieżkę bez odbierania fokusu.
- **Tymczasowy klawisz pomijania (domyślnie `Shift`)**: przytrzymaj `Shift` (`Alt` / `Ctrl` / `None`), aby pominąć synchronizację w danym przełączeniu.
- **Ochrona przed przypadkowym wywołaniem**: nie reaguje przy powrocie z pulpitu lub terminala.

### 3. Lekka ikona w zasobniku, Ustawienia graficzne i 20 języków
- **Zero pamięci GUI w spoczynku**: okno Ustawień uruchamia się jako osobny proces dopiero po dwukrotnym kliknięciu ikony w zasobniku lub wybraniu **Ustawienia...**.
  - **Windows 10/11 i Linux**: interfejs `egui` / `eframe` dopasowany do jasnego/ciemnego motywu systemu.
  - **Dedykowana wersja Windows 7 SP1+**: czyste kontrolki Win32 ze statycznym CRT — **brak zależności GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 MB).
- **Pełna konfiguracja**: nagrywanie skrótu, auto-synchronizacja, klawisz pomijania, automatyczne Enter w oknach wyboru folderu GTK (Linux), autostart i 20 języków:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Gotowa obsługa GNOME Wayland i domyślne logowanie
- **Automatyczne wykrywanie sesji**: rozróżnia `X11` i `Wayland (GNOME)` przy starcie.
- **Automatyczna konfiguracja GNOME Wayland**: instaluje rozszerzenie `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy i GNOME 45+ ESM), synchronizuje skrót `gsettings` i jednorazowo prosi o dostęp `/dev/uinput` przez `pkexec`.
- **Domyślny log diagnostyczny**: zapisuje `folderhop.log` (maks. 2 MiB na sesję) w systemach Windows i Linux.

---

## Obsługiwane i przetestowane platformy

| Platforma | Architektura / Sesja | Menedżer plików i Okna | Domyślny skrót | Uwagi |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Eksplorator (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Wbudowany manifest `requireAdministrator` |
| **Windows 7 SP1+** | `x86_64` | Eksplorator (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Czysty Win32 UI + statyczny CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Baza `glibc 2.28`, hybrydowe rozwiązywanie `inotify` + tytuł |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Baza `glibc 2.28`, zweryfikowane na żywo |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Auto-dopasowanie do GNOME 3.36–44 i 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Zweryfikowane na żywo |

---

## Szybki start

### Windows
1. Uruchom `folderhop.exe` (dla Windows 7 użyj kompilacji z `folderhop-win7-x86_64`).
2. Kliknij dwukrotnie ikonę w zasobniku, aby otworzyć Ustawienia, lub użyj **Ctrl+G** w oknie dialogowym lub terminalu.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
W **GNOME Wayland** zaakceptuj jednorazowe okno `pkexec` dla `/dev/uinput`, a następnie **wyloguj się i zaloguj ponownie raz**, aby GNOME Shell załadował `folderhop@folderhop.dev`.

---

## Konfiguracja (`config.toml`)

- **Windows**: `config.toml` obok `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (lub `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Globalny skrót skoku (Ctrl / Alt / Shift / Win, np. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Domyślnie na Linuksie: "Alt+G"

# Automatycznie synchronizuj ścieżkę po powrocie z Eksploratora do okna dialogowego
click_to_switch = true

# Przytrzymaj ten klawisz podczas przełączania, aby pominąć synchronizację ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Automatycznie naciskać Enter w oknach wyboru folderu GTK w Linuksie (domyślnie true; false = potwierdzaj ręcznie)
folder_picker_auto_enter = true

# Język interfejsu ("auto" = język systemu, lub kod np. "pl", "en", "zh-CN")
language = "auto"
```

---

## Opcje CLI i Logi

| Opcja / Zmienna | Opis |
| :--- | :--- |
| `--settings` | Otwiera okno Ustawień bezpośrednio |
| `--debug` / `--verbose` / `-v` | Wypisuje szczegółowe logi na bieżąco na `stderr` |
| `FOLDERHOP_LOG=1` | Włącza logowanie na `stderr` przez zmienną środowiskową |
| `--trigger` | (Linux GNOME Wayland) Wyzwala skok w działającym demonie |
| `--setup-wayland` | (Linux GNOME Wayland) Ręcznie instaluje rozszerzenie i synchronizuje `gsettings` |

**Domyślna ścieżka logu**: Windows — `folderhop.log` obok `folderhop.exe` (lub `%TEMP%\folderhop.log`, `\r\n`); Linux — `~/.config/folderhop/folderhop.log`.

---

## Kompilacja ze źródeł

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Statyczny CRT + Czysty Win32 UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Natywna kompilacja Linux
```bash
./scripts/build-linux.sh
```

### 4. Wieloarchitekturowy cross-build Docker z Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Znane cechy platform

- **Okna wyboru folderu GTK3 (`SELECT_FOLDER`)**: zgodnie z projektem GTK3 naciśnięcie `Enter` w pasku adresu `Ctrl+L` natychmiast potwierdza i zamyka okno. FolderHop ma domyślnie `folder_picker_auto_enter = true`; odznacz tę opcję w Ustawieniach, aby potwierdzać ręcznie po sprawdzeniu ścieżki.
- **Kompozytory Wayland inne niż GNOME**: natywny mostek obsługuje GNOME Shell; pozostałe środowiska automatycznie przełączają się na XWayland / X11.
