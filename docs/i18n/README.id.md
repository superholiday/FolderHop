<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Alat Lompat Jalur Cepat Lintas Platform untuk Dialog File &amp; Terminal</strong></p>
  <p>
    Terinspirasi oleh Listary · Rust Native Murni · Biner Tunggal Portabel · Tanpa Beban Memori GUI Saat Diam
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
    <a href="README.nl.md">Nederlands</a> ·
    <a href="README.tr.md">Türkçe</a> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.th.md">ไทย</a> ·
    <strong>Bahasa Indonesia</strong> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** adalah utilitas native ringan yang berfokus pada perpindahan jalur instan di dalam **dialog file** dan **jendela terminal**. Direktori apa pun yang sedang Anda buka di pengelola file dapat langsung **dituju dengan satu pintasan** atau **disinkronkan otomatis** saat kembali ke dialog.

## Fitur Utama

### 1. Lompat Instan dengan Pintasan (Default Windows `Ctrl+G` · Linux `Alt+G`)
- **Dialog Buka / Simpan / Pemilih Folder**:
  - Otomatis membaca direktori jendela pengelola file yang terakhir aktif dan langsung memindahkan dialog ke jalur tersebut.
  - **Menjaga nama file saat Menyimpan**: Tidak menghapus nama file yang sudah diketik atau bawaan, serta menjaga fokus tetap di kolom nama file (termasuk dialog Simpan GTK3 Linux pada Firefox dan Chrome).
  - **Windows**: Mendukung `IFileDialog` modern dan dialog pohon `SHBrowseForFolder` klasik.
  - **Linux**: Mendukung GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, dll.
- **`cd` Cepat di Terminal**:
  - **Windows**: Mendeteksi Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`), dan WSL, lalu mengirim perintah (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) lewat input Unicode tanpa mengotori clipboard.
  - **Linux**: Mendeteksi MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal, menempelkan dengan aman lewat clipboard lalu memulihkan isi clipboard sebelumnya.

### 2. Sinkronisasi Otomatis Saat Kembali ke Dialog (`click_to_switch`)
- Setelah menavigasi folder di pengelola file, cukup **kembali ke dialog file** dan FolderHop akan menyinkronkan dialog ke jalur terbaru tanpa mencuri fokus jendela.
- **Tombol lewati sementara (default `Shift`)**: Tahan `Shift` (bisa diubah ke `Alt` / `Ctrl` / `None`) saat berpindah jendela untuk melewati sinkronisasi otomatis sekali itu.
- **Perlindungan pemicu tidak disengaja**: Tidak terpicu saat kembali dari desktop atau terminal.

### 3. Baki Sistem Ringan, UI Pengaturan & 20 Bahasa
- **Nol memori GUI saat siaga**: Jendela pengaturan hanya diluncurkan sebagai subproses saat ikon baki diklik ganda atau memilih **Pengaturan...**.
  - **Windows 10/11 & Linux**: UI `egui` / `eframe` yang mengikuti tema Terang/Gelap sistem.
  - **Build khusus Windows 7 SP1+**: UI kontrol Win32 murni dengan CRT statis — **tanpa dependensi GPU / DX12 / OpenGL / VC++ Redistributable** (~1.9 MB).
- **Kontrol lengkap**: Rekam pintasan, sakelar sinkronisasi otomatis, pemilih tombol lewati, sakelar Enter otomatis pemilih folder GTK Linux, mulai otomatis saat login, serta 20 bahasa bawaan:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Dukungan GNOME Wayland Siap Pakai & Log Default
- **Deteksi sesi otomatis**: Membedakan `X11` dan `Wayland (GNOME)` saat mulai.
- **Penyiapan otomatis GNOME Wayland**: Otomatis memasang ekstensi `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy dan GNOME 45+ ESM), menyinkronkan pintasan `gsettings`, dan meminta izin `/dev/uinput` sekali lewat dialog `pkexec`.
- **Log diagnostik default**: Windows dan Linux otomatis menulis `folderhop.log` (maksimal 2 MiB per sesi).

---

## Platform yang Didukung & Teruji

| Platform | Arsitektur / Sesi | Pengelola File & Dialog | Pintasan Default | Catatan |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Manifes `requireAdministrator` tersemat |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Win32 UI murni + CRT statis, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Basis `glibc 2.28`, resolusi jalur `inotify` + judul |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Basis `glibc 2.28`, teruji langsung |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Menyesuaikan GNOME 3.36–44 & 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Teruji langsung |

---

## Mulai Cepat

### Windows
1. Jalankan `folderhop.exe` (untuk Windows 7 gunakan build di `folderhop-win7-x86_64`).
2. Klik ganda ikon baki untuk membuka Pengaturan, atau tekan **Ctrl+G** di dialog file / terminal.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Pada **GNOME Wayland**, setujui dialog `pkexec` sekali untuk `/dev/uinput` lalu **keluar dan masuk kembali sekali** agar GNOME Shell memuat ekstensi `folderhop@folderhop.dev`.

---

## Konfigurasi (`config.toml`)

- **Windows**: `config.toml` di sebelah `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (atau `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Pintasan lompat global (mendukung Ctrl / Alt / Shift / Win, mis. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Default Linux adalah "Alt+G"

# Sinkronkan jalur otomatis saat kembali dari Explorer ke dialog file
click_to_switch = true

# Tahan tombol ini saat berpindah untuk melewati sinkronisasi otomatis ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Tekan Enter otomatis di dialog pemilih folder GTK Linux (default true; false untuk konfirmasi manual)
folder_picker_auto_enter = true

# Bahasa antarmuka ("auto" mengikuti sistem atau kode seperti "id", "en", "zh-CN")
language = "auto"
```

---

## Opsi CLI & Logging

| Opsi / Variabel Lingkungan | Keterangan |
| :--- | :--- |
| `--settings` | Buka jendela Pengaturan secara langsung |
| `--debug` / `--verbose` / `-v` | Tampilkan log diagnostik real-time ke `stderr` |
| `FOLDERHOP_LOG=1` | Aktifkan output log ke `stderr` melalui variabel lingkungan |
| `--trigger` | (Linux GNOME Wayland) Picu lompatan dari pintasan desktop |
| `--setup-wayland` | (Linux GNOME Wayland) Pasang ekstensi & sinkronkan `gsettings` secara manual |

**Lokasi log default**: Windows pada `folderhop.log` di sebelah `folderhop.exe` (cadangan `%TEMP%\folderhop.log`, baris baru `\r\n`); Linux pada `~/.config/folderhop/folderhop.log`.

---

## Kompilasi dari Sumber

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT Statis + Win32 UI Murni)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Build Asli Linux
```bash
./scripts/build-linux.sh
```

### 4. Cross-Build Docker Multi-Arsitektur Linux dari Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Catatan Platform yang Diketahui

- **Dialog Pemilih Folder GTK3 (`SELECT_FOLDER`)**: Sesuai desain GTK3, menekan `Enter` pada bilah lokasi `Ctrl+L` langsung mengonfirmasi dan menutup dialog. FolderHop memakai `folder_picker_auto_enter = true` secara default; hapus centang opsi tersebut di Pengaturan jika ingin meninjau jalur sebelum menekan Enter manual.
- **Wayland Non-GNOME**: Jembatan Wayland asli saat ini menargetkan GNOME Shell; kompositor lain otomatis beralih ke mode XWayland / X11.
