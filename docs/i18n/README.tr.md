<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Dosya iletişim kutuları ve terminaller için hafif, çok platformlu hızlı yol geçiş aracı</strong></p>
  <p>
    Listary ilhamlı · Saf yerel Rust · Tek taşınabilir ikili dosya · Boşta sıfır GUI bellek kullanımı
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
    <strong>Türkçe</strong> ·
    <a href="README.vi.md">Tiếng Việt</a> ·
    <a href="README.th.md">ไทย</a> ·
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop**, **dosya iletişim kutuları** ve **terminal pencerelerinde** anında klasör geçişine odaklanan hafif bir yerel yardımcı programdır. Dosya yöneticinizde hangi dizin açıksa, tek bir kısayolla **oraya doğrudan atlayabilir** veya iletişim kutusuna döndüğünüzde **otomatik eşitleyebilirsiniz**.

## Temel Özellikler

### 1. Kısayolla Anında Geçiş (Windows varsayılanı `Ctrl+G` · Linux varsayılanı `Alt+G`)
- **Aç / Kaydet / Klasör Seç iletişim kutuları**:
  - En son etkin olan dosya yöneticisi penceresinin dizinini otomatik okur ve iletişim kutusunu anında oraya taşır.
  - **Kaydet iletişim kutusunda dosya adını koruma**: girilmiş veya varsayılan dosya adını silmez ve odağı dosya adı kutusunda tutar (Firefox ve Chrome gibi Linux GTK3 kaydetme kutuları dahil).
  - **Windows**: modern `IFileDialog` ve klasik `SHBrowseForFolder` ağaç penceresini yerel olarak destekler.
  - **Linux**: GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` vb. ile uyumludur.
- **Terminalde hızlı `cd`**:
  - **Windows**: Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) ve WSL'yi algılar; panoya dokunmadan Unicode girişiyle uygun komutu (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) gönderir.
  - **Linux**: MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal'i algılar ve yapıştırma sonrası panoyu geri yükler.

### 2. İletişim Kutusuna Dönünce Otomatik Eşitleme (`click_to_switch`)
- Dosya yöneticisinde gezindikten sonra **dosya iletişim kutusuna dönmeniz yeterlidir**; FolderHop odağı çalmadan yolu otomatik eşitler.
- **Geçici atlama tuşu (varsayılan `Shift`)**: o geçişte otomatik eşitlemeyi atlamak için pencere değiştirirken `Shift` (`Alt` / `Ctrl` / `None`) tuşunu basılı tutun.
- **Yanlış tetikleme koruması**: masaüstü veya terminalden dönüldüğünde tetiklenmez.

### 3. Hafif Sistem Tepsisi, Grafik Ayarlar ve 20 Dil
- **Boşta sıfır GUI belleği**: ayarlar penceresi yalnızca tepsi simgesine çift tıklandığında veya **Ayarlar...** seçildiğinde alt işlem olarak açılır.
  - **Windows 10/11 & Linux**: sistem açık/koyu temasını izleyen `egui` / `eframe` arayüzü.
  - **Özel Windows 7 SP1+ derlemesi**: statik CRT ile saf Win32 UI — **GPU / DX12 / OpenGL / VC++ Redistributable gerektirmez** (~1,9 MB).
- **Tam kontrol**: kısayol kaydetme, otomatik eşitleme, atlama tuşu, Linux GTK klasör seçicide otomatik Enter, başlangıçta çalıştırma ve 20 dil desteği:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Kutudan Çıktığı Gibi GNOME Wayland Desteği ve Varsayılan Günlük
- **Otomatik oturum algılama**: açılışta `X11` ve `Wayland (GNOME)` ayrımını otomatik yapar.
- **Otomatik GNOME Wayland kurulumu**: `folderhop@folderhop.dev` eklentisini (GNOME 3.36–44 Legacy ve GNOME 45+ ESM) otomatik kurar, `gsettings` kısayolunu eşitler ve `/dev/uinput` izni için bir kez `pkexec` penceresi açar.
- **Varsayılan tanılama günlüğü**: Windows ve Linux'ta otomatik olarak `folderhop.log` (oturum başına en fazla 2 MiB) oluşturur.

---

## Desteklenen ve Doğrulanan Platformlar

| Platform | Mimari / Oturum | Dosya Yöneticisi ve İletişim Kutuları | Varsayılan Kısayol | Notlar |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Gezgin (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Gömülü `requireAdministrator` bildirimi |
| **Windows 7 SP1+** | `x86_64` | Gezgin (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Saf Win32 UI + statik CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | `glibc 2.28` tabanı, `inotify` + başlık çözümleme |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` tabanı, canlı doğrulandı |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | GNOME 3.36–44 ve 45+ (ESM) uyumlu |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Canlı doğrulandı |

---

## Hızlı Başlangıç

### Windows
1. `folderhop.exe` dosyasını çalıştırın (Windows 7 için `folderhop-win7-x86_64` derlemesini kullanın).
2. Ayarlar için tepsi simgesine çift tıklayın veya iletişim kutularında/terminallerde **Ctrl+G** kullanın.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
**GNOME Wayland**'de `/dev/uinput` için tek seferlik `pkexec` penceresini onaylayın ve `folderhop@folderhop.dev` eklentisinin yüklenmesi için **bir kez oturumu kapatıp tekrar açın**.

---

## Yapılandırma (`config.toml`)

- **Windows**: `folderhop.exe` yanındaki `config.toml`
- **Linux**: `~/.config/folderhop/config.toml` (veya `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Genel geçiş kısayolu (Ctrl / Alt / Shift / Win, örn. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux varsayılanı "Alt+G"

# Gezgin'den dosya iletişim kutusuna dönünce yolu otomatik eşitle
click_to_switch = true

# Otomatik eşitlemeyi atlamak için geçiş sırasında bu tuşu basılı tutun ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Linux GTK klasör seçme iletişim kutularında yapıştırma sonrası otomatik Enter'a bas (varsayılan true; elle onay için false)
folder_picker_auto_enter = true

# Arayüz dili ("auto" sistem dilini izler, veya "tr", "en", "zh-CN" gibi bir kod)
language = "auto"
```

---

## CLI Seçenekleri ve Günlükler

| Seçenek / Ortam Değişkeni | Açıklama |
| :--- | :--- |
| `--settings` | Ayarlar penceresini doğrudan açar |
| `--debug` / `--verbose` / `-v` | Ayrıntılı günlükleri gerçek zamanlı `stderr` çıktısına yazar |
| `FOLDERHOP_LOG=1` | Ortam değişkeni ile `stderr` günlüğünü etkinleştirir |
| `--trigger` | (Linux GNOME Wayland) Çalışan arka plan servisinde geçişi tetikler |
| `--setup-wayland` | (Linux GNOME Wayland) Eklentiyi kurar ve `gsettings` kısayolunu elle eşitler |

**Varsayılan günlük konumu**: Windows'ta `folderhop.exe` yanındaki `folderhop.log` (veya `%TEMP%\folderhop.log`, `\r\n` satır sonu); Linux'ta `~/.config/folderhop/folderhop.log`.

---

## Kaynaktan Derleme

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Statik CRT + Saf Win32 UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Yerel Linux Derlemesi
```bash
./scripts/build-linux.sh
```

### 4. Windows'tan Çok Mimarili Docker Çapraz Derleme (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Bilinen Platform Notları

- **GTK3 Klasör Seçme İletişim Kutuları (`SELECT_FOLDER`)**: GTK3 tasarımı gereği `Ctrl+L` adres çubuğunda `Enter` tuşuna basmak seçimi hemen onaylayıp pencereyi kapatır. FolderHop varsayılan olarak `folder_picker_auto_enter = true` kullanır; yolu kontrol edip elle Enter basmak isterseniz Ayarlar'dan işareti kaldırabilirsiniz.
- **GNOME Dışı Wayland Ortamları**: Yerel Wayland köprüsü GNOME Shell içindir; diğer ortamlar otomatik olarak XWayland / X11 moduna geçer.
