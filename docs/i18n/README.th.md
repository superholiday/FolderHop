<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>เครื่องมือย้ายพาธด่วนข้ามแพลตฟอร์มสำหรับหน้าต่างเลือกไฟล์และเทอร์มินัล</strong></p>
  <p>
    แรงบันดาลใจจาก Listary · สร้างด้วย Rust แท้ · ไฟล์เดียวพกพาง่าย · ไม่กินแรม GUI เมื่อไม่ได้เปิดตั้งค่า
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
    <strong>ไทย</strong> ·
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <a href="README.ar.md">العربية</a> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** เป็นยูทิลิตีเนทีฟขนาดเล็กที่ออกแบบมาเพื่อย้ายพาธอย่างรวดเร็วใน **หน้าต่างเลือกไฟล์** และ **หน้าต่างเทอร์มินัล** ไม่ว่าคุณจะเปิดโฟลเดอร์ใดอยู่ในตัวจัดการไฟล์ ก็สามารถ **กระโดดไปยังโฟลเดอร์นั้นได้ทันที** ด้วยคีย์ลัดเดียว หรือ **ซิงค์อัตโนมัติ** เมื่อสลับกลับมายังหน้าต่างเลือกไฟล์

## ความสามารถหลัก

### 1. ย้ายพาธด่วนด้วยคีย์ลัด (ค่าเริ่มต้น Windows `Ctrl+G` · Linux `Alt+G`)
- **หน้าต่างเปิด / บันทึก / เลือกโฟลเดอร์**:
  - อ่านพาธจากหน้าต่างตัวจัดการไฟล์ที่ใช้งานล่าสุดโดยอัตโนมัติ แล้วพาหน้าต่างเลือกไฟล์ไปยังโฟลเดอร์นั้นทันที
  - **รักษาชื่อไฟล์เดิมในหน้าต่างบันทึก**: ไม่ลบชื่อไฟล์ที่พิมพ์ไว้หรือค่าเริ่มต้น และคงโฟกัสไว้ที่ช่องชื่อไฟล์ (รองรับหน้าต่างบันทึก GTK3 บน Linux เช่น Firefox/Chrome)
  - **Windows**: รองรับทั้ง `IFileDialog` สมัยใหม่และ `SHBrowseForFolder` รุ่นเก่า
  - **Linux**: รองรับ GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` ฯลฯ
- **`cd` ด่วนในเทอร์มินัล**:
  - **Windows**: ตรวจจับ Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) และ WSL อัตโนมัติ พร้อมส่งคำสั่งที่เหมาะสม (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) ผ่าน Unicode โดยไม่รบกวนคลิปบอร์ด
  - **Linux**: ตรวจจับ MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal วางคำสั่งอย่างปลอดภัยและคืนค่าคลิปบอร์ดเดิม

### 2. ซิงค์พาธอัตโนมัติเมื่อกลับมายังหน้าต่างเลือกไฟล์ (`click_to_switch`)
- หลังจากเปิดโฟลเดอร์ในตัวจัดการไฟล์แล้ว เพียง **สลับกลับมาที่หน้าต่างเลือกไฟล์** ระบบจะซิงค์ไปยังพาธล่าสุดให้อัตโนมัติโดยไม่แย่งโฟกัส
- **ปุ่มข้ามชั่วคราว (ค่าเริ่มต้น `Shift`)**: กด `Shift` ค้างไว้ (เปลี่ยนเป็น `Alt` / `Ctrl` / `None` ได้) ขณะสลับหน้าต่างเพื่อข้ามการซิงค์ในครั้งนั้น
- **ป้องกันการทริกเกอร์ผิดพลาด**: ไม่ทำงานเมื่อสลับกลับมาจากหน้าจอเดสก์ท็อปหรือเทอร์มินัล

### 3. ถาดระบบน้ำหนักเบา หน้าต่างตั้งค่า และรองรับ 20 ภาษา
- **ไม่กินหน่วยความจำ GUI ขณะสแตนด์บาย**: หน้าต่างตั้งค่าจะเปิดเป็นโพรเซสย่อยเมื่อดับเบิลคลิกไอคอนถาดหรือคลิกขวา **การตั้งค่า...** และคืนทรัพยากรทันทีเมื่อปิด
  - **Windows 10/11 & Linux**: UI ด้วย `egui` / `eframe` ตามธีมสว่าง/มืดของระบบ
  - **รุ่นเฉพาะ Windows 7 SP1+**: Win32 UI แท้พร้อม static CRT — **ไม่ต้องพึ่ง GPU / DX12 / OpenGL / VC++ Redistributable** (~1.9 MB)
- **ตั้งค่าครบครัน**: บันทึกคีย์ลัด, เปิด/ปิดซิงค์อัตโนมัติ, ปุ่มข้าม, เปิด/ปิดกด Enter อัตโนมัติสำหรับหน้าต่างเลือกโฟลเดอร์ GTK บน Linux, เปิดพร้อมระบบ และสลับได้ 20 ภาษา:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. รองรับ GNOME Wayland พร้อมใช้งาน & บันทึก Log อัตโนมัติ
- **ตรวจจับเซสชันอัตโนมัติ**: แยกแยะ `X11` และ `Wayland (GNOME)` อัตโนมัติเมื่อเริ่มทำงาน
- **ตั้งค่า GNOME Wayland อัตโนมัติ**: ติดตั้งส่วนขยาย `folderhop@folderhop.dev` (รองรับทั้ง GNOME 3.36–44 Legacy และ GNOME 45+ ESM), ซิงค์คีย์ลัด `gsettings` และขอสิทธิ์ `/dev/uinput` ผ่าน `pkexec` อัตโนมัติครั้งเดียว
- **สร้าง Log เริ่มต้น**: ทั้ง Windows และ Linux จะสร้าง `folderhop.log` (สูงสุด 2 MiB/เซสชัน) อัตโนมัติ

---

## แพลตฟอร์มที่รองรับและผ่านการทดสอบ

| แพลตฟอร์ม | สถาปัตยกรรม / เซสชัน | ตัวจัดการไฟล์และหน้าต่างเลือกไฟล์ | คีย์ลัดเริ่มต้น | หมายเหตุ |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | มี manifest `requireAdministrator` |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Win32 UI แท้ + static CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | ฐาน `glibc 2.28`, ระบุพาธด้วย `inotify` + ชื่อหน้าต่าง |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | ฐาน `glibc 2.28`, ทดสอบจริงแล้ว |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | รองรับ GNOME 3.36–44 และ 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | ทดสอบจริงแล้ว |

---

## เริ่มต้นใช้งาน

### Windows
1. เรียกใช้ `folderhop.exe` (สำหรับ Windows 7 ให้ใช้ไฟล์จาก `folderhop-win7-x86_64`)
2. ดับเบิลคลิกไอคอนในถาดระบบเพื่อตั้งค่า หรือกด **Ctrl+G** ในหน้าต่างเลือกไฟล์/เทอร์มินัล

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
สำหรับ **GNOME Wayland** ในครั้งแรก ให้ยืนยันหน้าต่าง `pkexec` เพื่อตั้งค่า `/dev/uinput` จากนั้น **ออกจากระบบและเข้าสู่ระบบใหม่หนึ่งครั้ง** เพื่อให้ GNOME Shell โหลดส่วนขยาย `folderhop@folderhop.dev`

---

## ไฟล์ตั้งค่า (`config.toml`)

- **Windows**: `config.toml` ข้างไฟล์ `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (หรือ `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# คีย์ลัดสำหรับย้ายพาธด่วน (รองรับ Ctrl / Alt / Shift / Win เช่น "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # ค่าเริ่มต้น Linux คือ "Alt+G"

# ซิงค์พาธอัตโนมัติเมื่อกลับจาก Explorer มายังหน้าต่างเลือกไฟล์
click_to_switch = true

# กดปุ่มนี้ค้างไว้ขณะสลับหน้าต่างเพื่อข้ามการซิงค์อัตโนมัติ ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# กด Enter อัตโนมัติในหน้าต่างเลือกโฟลเดอร์ GTK บน Linux หลังวางพาธ (ค่าเริ่มต้น true; ตั้งเป็น false เพื่อยืนยันเอง)
folder_picker_auto_enter = true

# ภาษาของโปรแกรม ("auto" ตามระบบ หรือระบุรหัสเช่น "th", "en", "zh-CN")
language = "auto"
```

---

## อาร์กิวเมนต์ CLI และ Log

| ตัวเลือก / ตัวแปรสภาพแวดล้อม | คำอธิบาย |
| :--- | :--- |
| `--settings` | เปิดหน้าต่างตั้งค่าโดยตรง |
| `--debug` / `--verbose` / `-v` | แสดง Log วินิจฉัยแบบเรียลไทม์บน `stderr` |
| `FOLDERHOP_LOG=1` | เปิดแสดง Log บน `stderr` ผ่านตัวแปรสภาพแวดล้อม |
| `--trigger` | (Linux GNOME Wayland) สั่งทำงานการย้ายพาธจากคีย์ลัดเดสก์ท็อป |
| `--setup-wayland` | (Linux GNOME Wayland) ติดตั้งส่วนขยายและซิงค์ `gsettings` ด้วยตนเอง |

**ตำแหน่งไฟล์ Log เริ่มต้น**: Windows ที่ `folderhop.log` ข้าง `folderhop.exe` (สำรอง `%TEMP%\folderhop.log`, ใช้ขึ้นบรรทัดใหม่ `\r\n`); Linux ที่ `~/.config/folderhop/folderhop.log`

---

## คอมไพล์จากซอร์สโค้ด

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Static CRT + Win32 UI แท้)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. คอมไพล์บน Linux โดยตรง
```bash
./scripts/build-linux.sh
```

### 4. คอมไพล์ข้ามแพลตฟอร์ม Linux ผ่าน Docker บน Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## หมายเหตุลักษณะการทำงานของแพลตฟอร์ม

- **หน้าต่างเลือกโฟลเดอร์ GTK3 (`SELECT_FOLDER`)**: ตามการทำงานของ GTK3 การกด `Enter` ในช่องพาธ `Ctrl+L` จะยืนยันเลือกโฟลเดอร์และปิดหน้าต่างทันที FolderHop จึงตั้งค่า `folder_picker_auto_enter = true` เป็นค่าเริ่มต้น และสามารถปิดในหน้าต่างตั้งค่าได้หากต้องการตรวจสอบพาธก่อนกด Enter เอง
- **Wayland ที่ไม่ใช่ GNOME**: ปัจจุบันการเชื่อมต่อ Wayland โดยตรงรองรับ GNOME Shell ส่วนคอมโพซิเตอร์อื่นจะสลับไปใช้โหมด XWayland / X11 อัตโนมัติ
