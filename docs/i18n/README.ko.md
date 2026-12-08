<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>파일 대화 상자 및 터미널을 위한 경량 크로스 플랫폼 빠른 경로 이동 도구</strong></p>
  <p>
    Listary 영감 · 순수 Rust 네이티브 빌드 · 단일 무설치 실행 파일 · 유휴 GUI 메모리 점유 제로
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
    <strong>한국어</strong> ·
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

**FolderHop**은 **파일 대화 상자**와 **터미널 창**에서 경로를 빠르게 전환하는 데 특화된 가벼운 네이티브 유틸리티입니다. 파일 탐색기에서 열어 둔 폴더로 단축키 한 번에 **즉시 이동**하거나, 대화 상자로 돌아올 때 **자동 동기화**할 수 있습니다.

## 주요 기능

### 1. 단축키 즉시 이동 (Windows 기본 `Ctrl+G` · Linux 기본 `Alt+G`)
- **파일 열기 / 저장 / 폴더 선택 대화 상자**:
  - 가장 최근에 활성화(Z-순서 최상위)된 파일 관리자 창의 경로를 읽어 대화 상자를 즉시 해당 위치로 전환합니다.
  - **저장 대화 상자 파일 이름 보존**: 폴더를 이동해도 기존에 입력된 파일 이름을 유지하며 파일 이름 입력란에 포커스를 유지합니다(Linux Firefox/Chrome 등의 GTK3 저장 창 포함).
  - **Windows**: 최신 `IFileDialog`와 기존 `SHBrowseForFolder` 트리 대화 상자를 모두 기본 지원합니다.
  - **Linux**: GTK2/GTK3/GTK4(`xdg-desktop-portal-gtk` 포함), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` 등을 지원합니다.
- **터미널 빠른 `cd`**:
  - **Windows**: Windows Terminal, PowerShell / pwsh, CMD, Git Bash(`mintty`), WSL을 자동 감지해 알맞은 명령(`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`)을 클립보드 변경 없이 Unicode 입력으로 전송합니다.
  - **Linux**: MATE Terminal, UKUI / Kylin Terminal, Deepin Terminal, GNOME Terminal, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal 등을 감지하여 안전하게 붙여넣고 기존 클립보드 내용을 복원합니다.

### 2. 대화 상자 복귀 시 자동 경로 동기화 (`click_to_switch`)
- 파일 탐색기에서 폴더를 탐색한 뒤 **파일 대화 상자로 돌아오면** 해당 탐색기 창의 최신 경로로 자동 동기화합니다(탐색기 포커스를 빼앗지 않음).
- **임시 예외 보조 키 (기본 `Shift`)**: 전환 시 `Shift`(`Alt` / `Ctrl` / `None` 변경 가능)를 누르고 있으면 해당 전환만 자동 동기화를 건너뜁니다.
- **오작동 방지**: 바탕 화면이나 터미널에서 복귀할 때는 동작하지 않으며, 모달 대화 상자의 부모 창을 거치는 포커스 이동도 안전하게 처리합니다.

### 3. 경량 트레이 · 설정 UI · 20개 언어 지원
- **유휴 GUI 메모리 제로**: 트레이 아이콘을 더블 클릭하거나 **설정...**을 열 때만 별도 프로세스로 실행되며, 창을 닫으면 렌더링 리소스가 즉시 해제됩니다.
  - **Windows 10/11 & Linux**: 시스템 라이트/다크 테마를 따르는 `egui` / `eframe` UI.
  - **Windows 7 전용 빌드**: 순수 Win32 컨트롤 UI + 정적 CRT 링크로 **GPU / DX12 / OpenGL / VC++ 재배포 패키지 불필요**(약 1.9 MB).
- **완벽한 설정 제어**: 단축키 녹화/초기화, 자동 동기화 토글, 예외 보조 키 선택, Linux GTK 폴더 선택 자동 Enter 확정 토글, 시작 프로그램 등록(Windows 관리자 예약 작업 / Linux `~/.config/autostart/folderhop.desktop`) 및 20개 언어 실시간 미리보기 지원:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. 즉시 사용 가능한 GNOME Wayland 지원 및 기본 로그
- **세션 자동 감지**: 시작 시 `X11`과 `Wayland (GNOME)`을 자동 판별합니다.
- **GNOME Wayland 자동 구성**: GNOME Wayland 환경에서 처음 실행하면 버전에 맞는 GNOME Shell 확장(`folderhop@folderhop.dev`: GNOME 3.36–44 Legacy 및 GNOME 45+ ESM)을 자동 설치하고, `gsettings` 전역 단축키 동기화 및 `/dev/uinput` 권한용 `pkexec` 인증 창을 1회 자동 실행합니다.
- **기본 진단 로그**: Windows와 Linux 모두 기본으로 `folderhop.log`(세션당 최대 2 MiB)를 생성합니다.

---

## 지원 플랫폼 및 검증 환경

| 플랫폼 | 아키텍처 / 세션 | 파일 관리자 및 대화 상자 지원 | 기본 단축키 | 비고 |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | 탐색기(`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | `requireAdministrator` 매니페스트 내장 |
| **Windows 7 SP1+** | `x86_64` | 탐색기(`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | 순수 Win32 UI + 정적 CRT 빌드, PE `Subsystem 6.1` |
| **Kylin V10 (기린)** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt 대화 상자 | `Alt+G` | `glibc 2.28` 기준, `inotify` + 제목 하이브리드 해석 |
| **UOS V20 (통신)** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` 기준, 실기 검증 완료 |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | GNOME 3.36–44 및 45+ (ESM) 자동 대응 |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | 실기 검증 완료 |

---

## 빠른 시작

### Windows
1. `folderhop.exe`를 실행합니다(Windows 7에서는 `folderhop-win7-x86_64` 빌드를 사용하세요).
2. 시스템 트레이에 상주합니다:
   - **트레이 아이콘 더블 클릭** 또는 우클릭 **설정...**으로 설정 창을 엽니다.
   - **Ctrl+G**(또는 지정한 단축키): 파일 대화 상자/터미널에서 최근 탐색기 경로로 즉시 이동합니다.
   - **자동 동기화**: 탐색기에서 폴더를 이동한 뒤 대화 상자로 돌아오면 자동 반영됩니다.

### Linux (X11 / GNOME Wayland)
1. 실행 권한 부여 후 시작:
   ```bash
   chmod +x ./folderhop
   ./folderhop
   ```
2. **GNOME Wayland 첫 실행 안내**:
   - `/dev/uinput` 가상 키보드 설정을 위한 `pkexec` 관리자 인증 창이 1회 표시됩니다.
   - GNOME Shell 확장 `folderhop@folderhop.dev`도 자동 설치·활성화됩니다. **첫 설치 후에는 로그아웃 후 다시 로그인**해야 확장이 로드됩니다.

---

## 설정 파일 (`config.toml`)

- **Windows**: `folderhop.exe`와 같은 폴더의 `config.toml`
- **Linux**: `~/.config/folderhop/config.toml` (`XDG_CONFIG_HOME` 설정 시 `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# 빠른 이동 전역 단축키 (Ctrl / Alt / Shift / Win 조합 지원, 예: "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux 기본값은 "Alt+G"

# 파일 탐색기에서 파일 대화 상자로 돌아올 때 마지막 경로를 자동 동기화할지 여부
click_to_switch = true

# 탐색기 전환 또는 복귀 시 이 보조 키를 누르면 자동 동기화를 건너뜁니다 ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Linux GTK 폴더 선택 대화 상자에 경로 입력 후 자동으로 Enter 확정 여부(기본값 true, false면 수동 확인)
folder_picker_auto_enter = true

# UI 언어 ("auto"는 시스템 언어 따름, 또는 "ko" / "en" / "zh-CN" 등 지정)
language = "auto"
```

> 트레이 메뉴에서 다시 불러오거나 설정 창에서 **저장**을 누르면 즉시 반영됩니다.

---

## CLI 옵션 및 로그

| 옵션 / 환경 변수 | 설명 |
| :--- | :--- |
| `--settings` | 설정 창 직접 실행(단일 인스턴스; 이미 열려 있으면 앞으로 가져오기) |
| `--debug` / `--verbose` / `-v` | stderr로 상세 진단 로그를 실시간 출력 |
| `FOLDERHOP_LOG=1` | 환경 변수로 실시간 stderr 로그 활성화 |
| `--trigger` | (Linux GNOME Wayland) 바탕 화면 단축키에서 실행 중인 데몬으로 점프 트리거 |
| `--setup-wayland` | (Linux GNOME Wayland) 확장 설치 및 `gsettings` 단축키 동기화 수동 실행 |

**기본 로그 위치** (시작 시 자동 생성, 세션당 최대 2 MiB):
- **Windows**: `folderhop.exe`와 같은 폴더의 `folderhop.log` (읽기 전용 폴더인 경우 `%TEMP%\folderhop.log`, Win7 메모장 호환 `\r\n` 줄바꿈)
- **Linux**: `~/.config/folderhop/folderhop.log` (또는 `$XDG_CONFIG_HOME/folderhop/folderhop.log`)

---

## 소스에서 빌드하기

### 1. Windows 10 / 11 (`egui` / `wgpu` UI)

```powershell
cargo test
cargo build --release
```

결과물: `target\release\folderhop.exe`

### 2. Windows 7 SP1+ (정적 CRT + 순수 Win32 UI)

Rust `nightly` + `rust-src` 구성 요소와 PE 감사에 필요한 Python 3가 필요합니다:

```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly

# 선택 사항: win32-ui 기능 테스트
cargo test --no-default-features --features win32-ui

# 빌드 및 PE 헤더/임포트 테이블 자동 감사 (Subsystem 6.1)
.\scripts\build-win7.ps1
```

결과물: `dist\folderhop-win7-x86_64\folderhop.exe`

### 3. Linux 네이티브 빌드 (Kylin / UOS / Ubuntu에서 직접 실행)

```bash
./scripts/build-linux.sh
```

### 4. Windows에서 Docker로 Linux 멀티 아키텍처 크로스 빌드 (`glibc 2.28` 기준)

```powershell
# 전체 LTO 릴리스 빌드 (x86_64 및 aarch64 동시 생성)
.\scripts\build-linux.ps1 -Arch all

# 단일 아키텍처만 빌드: amd64 / arm64
.\scripts\build-linux.ps1 -Arch arm64

# 빠른 증분 개발 빌드 (LTO 끔)
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

결과물: `dist\folderhop-linux-x86_64\folderhop` 및 `dist\folderhop-linux-aarch64\folderhop`

---

## 알려진 플랫폼 동작 참고 사항

- **Linux GTK3 폴더 선택(`SELECT_FOLDER`) 대화 상자**: GTK3 자체 동작상 `Ctrl+L` 주소 입력줄에서 `Enter`를 누르면 즉시 해당 폴더를 선택하고 창을 닫습니다. FolderHop은 기본적으로 자동 확정(`folder_picker_auto_enter = true`)을 사용하며, 경로 확인 후 직접 Enter를 누르고 싶다면 설정에서 **폴더 선택 대화 상자 자동 Enter 확인** 옵션을 해제하세요.
- **비 GNOME Wayland 컴포지터**: 현재 네이티브 Wayland 브리지는 GNOME Shell(Ubuntu 등)을 지원하며, 그 외 Wayland 환경에서는 자동으로 XWayland / X11 모드로 폴백됩니다.
