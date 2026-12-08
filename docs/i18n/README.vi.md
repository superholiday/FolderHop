<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Công cụ chuyển nhanh đường dẫn cho hộp thoại tệp &amp; terminal đa nền tảng gọn nhẹ</strong></p>
  <p>
    Lấy cảm hứng từ Listary · Viết bằng Rust thuần · Một tệp duy nhất · Không tốn RAM đồ họa khi chạy nền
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
    <strong>Tiếng Việt</strong> ·
    <a href="README.th.md">ไทย</a> ·
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** là tiện ích gọn nhẹ chuyên dùng để chuyển nhanh đường dẫn trong **hộp thoại tệp** và **cửa sổ terminal**. Bất kể bạn đang mở thư mục nào trong trình quản lý tệp, bạn có thể **nhảy thẳng đến đó** chỉ bằng một phím tắt hoặc **tự động đồng bộ** khi quay lại hộp thoại.

## Tính năng nổi bật

### 1. Nhảy nhanh bằng phím tắt (Mặc định Windows `Ctrl+G` · Linux `Alt+G`)
- **Hộp thoại Mở / Lưu / Chọn thư mục**:
  - Tự động đọc thư mục của cửa sổ quản lý tệp gần nhất theo thứ tự Z và chuyển hộp thoại đến đúng đường dẫn đó.
  - **Giữ nguyên tên tệp khi Lưu**: Chuyển thư mục không làm mất tên tệp đã nhập/mặc định và giữ con trỏ tại ô tên tệp (hỗ trợ cả hộp thoại Lưu GTK3 trên Linux như Firefox, Chrome).
  - **Windows**: Hỗ trợ gốc cả `IFileDialog` hiện đại và `SHBrowseForFolder` cổ điển.
  - **Linux**: Hỗ trợ GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, v.v.
- **`cd` nhanh trong Terminal**:
  - **Windows**: Tự nhận diện Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`), WSL và gửi lệnh tương ứng (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) bằng Unicode mà không làm bẩn clipboard.
  - **Linux**: Tự nhận diện MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal, dán an toàn qua clipboard rồi khôi phục clipboard cũ.

### 2. Tự động đồng bộ khi quay lại hộp thoại (`click_to_switch`)
- Sau khi duyệt thư mục trong trình quản lý tệp, chỉ cần **chuyển lại về hộp thoại tệp**, FolderHop sẽ tự động đồng bộ đường dẫn mới nhất mà không chiếm tiêu điểm cửa sổ.
- **Phím bỏ qua tạm thời (mặc định `Shift`)**: Giữ `Shift` (tùy chỉnh thành `Alt` / `Ctrl` / `None`) khi chuyển cửa sổ để bỏ qua tự đồng bộ lần đó.
- **Chống kích hoạt nhầm**: Không kích hoạt khi quay lại từ màn hình nền hoặc terminal; giữ nguyên trạng thái qua cửa sổ cha của hộp thoại modal.

### 3. Khay hệ thống gọn nhẹ, Cài đặt đồ họa & 20 ngôn ngữ
- **Không tốn RAM giao diện khi chạy nền**: Tiến trình cài đặt chỉ khởi chạy khi nhấp đúp biểu tượng khay hoặc chọn **Cài đặt...**, đóng là giải phóng toàn bộ tài nguyên.
  - **Windows 10/11 & Linux**: Giao diện `egui` / `eframe` theo chủ đề Sáng/Tối hệ thống.
  - **Bản riêng cho Windows 7 SP1+**: Giao diện Win32 thuần, liên kết tĩnh CRT — **không cần GPU / DX12 / OpenGL / VC++ Redistributable** (~1.9 MB).
- **Đầy đủ tùy chọn**: Ghi phím tắt, bật/tắt tự đồng bộ, chọn phím bỏ qua, bật/tắt tự động Enter cho hộp thoại chọn thư mục GTK trên Linux, tự khởi động cùng hệ thống và chuyển đổi trực tiếp 20 ngôn ngữ:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Hỗ trợ sẵn GNOME Wayland & Ghi nhật ký mặc định
- **Tự động phát hiện phiên**: Tự phân biệt `X11` và `Wayland (GNOME)` khi khởi động.
- **Triển khai tự động trên GNOME Wayland**: Tự động cài tiện ích mở rộng `folderhop@folderhop.dev` (hỗ trợ cả GNOME 3.36–44 Legacy và GNOME 45+ ESM), đồng bộ phím tắt `gsettings`, và mở hộp thoại `pkexec` một lần để cấp quyền `/dev/uinput`.
- **Ghi log mặc định**: Cả Windows và Linux mặc định ghi `folderhop.log` (tối đa 2 MiB/phiên).

---

## Nền tảng hỗ trợ & Môi trường đã kiểm thử

| Nền tảng | Kiến trúc / Phiên | Trình quản lý tệp & Hộp thoại | Phím tắt mặc định | Ghi chú |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Tích hợp manifest `requireAdministrator` |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Win32 UI thuần + CRT tĩnh, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Nền tảng `glibc 2.28`, `inotify` + tiêu đề |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Nền tảng `glibc 2.28`, đã kiểm thử thực tế |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Tự thích ứng GNOME 3.36–44 & 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Đã kiểm thử thực tế |

---

## Bắt đầu nhanh

### Windows
1. Chạy `folderhop.exe` (Windows 7 dùng bản trong `folderhop-win7-x86_64`).
2. Nhấp đúp biểu tượng khay hoặc chuột phải **Cài đặt...** để cấu hình; dùng **Ctrl+G** hoặc chuyển giữa Explorer và hộp thoại tệp.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Trên **GNOME Wayland**, lần đầu chạy hãy xác nhận hộp thoại `pkexec` cho `/dev/uinput`, sau đó **đăng xuất và đăng nhập lại một lần** để GNOME Shell nạp tiện ích `folderhop@folderhop.dev`.

---

## Tệp cấu hình (`config.toml`)

- **Windows**: `config.toml` cạnh `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (hoặc `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Phím tắt chuyển nhanh (hỗ trợ Ctrl / Alt / Shift / Win, ví dụ "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Mặc định trên Linux là "Alt+G"

# Tự động đồng bộ đường dẫn khi quay lại hộp thoại tệp từ Explorer
click_to_switch = true

# Giữ phím này khi chuyển cửa sổ để bỏ qua tự đồng bộ ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Tự động nhấn Enter trong hộp thoại chọn thư mục GTK trên Linux (mặc định true; false để tự xác nhận)
folder_picker_auto_enter = true

# Ngôn ngữ giao diện ("auto" theo hệ thống hoặc mã như "vi", "en", "zh-CN")
language = "auto"
```

---

## Tham số CLI & Nhật ký

| Tham số / Biến môi trường | Mô tả |
| :--- | :--- |
| `--settings` | Mở trực tiếp cửa sổ Cài đặt |
| `--debug` / `--verbose` / `-v` | In chi tiết log ra `stderr` theo thời gian thực |
| `FOLDERHOP_LOG=1` | Bật xuất log ra `stderr` qua biến môi trường |
| `--trigger` | (Linux GNOME Wayland) Kích hoạt nhảy đường dẫn từ phím tắt hệ thống |
| `--setup-wayland` | (Linux GNOME Wayland) Cài đặt thủ công extension và đồng bộ `gsettings` |

**Đường dẫn log mặc định**: Windows tại `folderhop.log` cạnh `folderhop.exe` (hoặc `%TEMP%\folderhop.log`, xuống dòng `\r\n`); Linux tại `~/.config/folderhop/folderhop.log`.

---

## Tự biên dịch từ mã nguồn

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT tĩnh + Win32 UI thuần)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Linux bản địa
```bash
./scripts/build-linux.sh
```

### 4. Biên dịch chéo Docker đa kiến trúc trên Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Lưu ý nền tảng đã biết

- **Hộp thoại chọn thư mục GTK3 (`SELECT_FOLDER`)**: Theo thiết kế của GTK3, nhấn `Enter` tại thanh địa chỉ `Ctrl+L` sẽ xác nhận và đóng hộp thoại ngay lập tức. FolderHop mặc định bật `folder_picker_auto_enter = true`; bỏ chọn tùy chọn này trong Cài đặt nếu bạn muốn kiểm tra lại đường dẫn trước khi tự nhấn Enter.
- **Wayland ngoài GNOME**: Cầu nối Wayland gốc hiện hỗ trợ GNOME Shell; các compositor khác tự động lùi về chế độ XWayland / X11.
