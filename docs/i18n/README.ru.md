<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Лёгкая кроссплатформенная утилита для мгновенного перехода к папке в диалогах файлов и терминалах</strong></p>
  <p>
    Вдохновлена Listary · Нативный Rust · Один портативный файл · Нулевое потребление памяти GUI в фоне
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
    <strong>Русский</strong> ·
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

**FolderHop** — это компактная нативная утилита для мгновенного переключения путей в **диалогах файлов** и **окнах терминала**. В каком бы каталоге вы ни находились в файловом менеджере, вы можете **сразу перейти в него** одной горячей клавишей или **автоматически синхронизировать** путь при возврате в диалог.

## Основные возможности

### 1. Мгновенный переход по горячей клавише (Windows `Ctrl+G` · Linux `Alt+G` по умолчанию)
- **Диалоги «Открыть / Сохранить / Выбрать папку»**:
  - Автоматически считывает каталог последнего активного окна файлового менеджера и сразу переводит диалог в этот путь.
  - **Сохранение имени файла при сохранении**: не стирает введённое или предложенное имя файла и оставляет фокус в поле ввода имени (включая GTK3-диалоги Linux в Firefox и Chrome).
  - **Windows**: нативная поддержка современного `IFileDialog` и классического дерева `SHBrowseForFolder`.
  - **Linux**: поддержка GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` и др.
- **Быстрый `cd` в терминале**:
  - **Windows**: определяет Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) и WSL, отправляя нужную команду (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) через Unicode без использования буфера обмена.
  - **Linux**: определяет MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal и восстанавливает буфер обмена после вставки.

### 2. Автосинхронизация при возврате в диалог (`click_to_switch`)
- Просматривайте папки в файловом менеджере и **просто вернитесь в диалоговое окно** — FolderHop автоматически подставит актуальный путь, не перехватывая фокус.
- **Клавиша временного обхода (`Shift` по умолчанию)**: удерживайте `Shift` (`Alt` / `Ctrl` / `None`) при переключении окон, чтобы пропустить автосинхронизацию на один раз.
- **Защита от ложных срабатываний**: не срабатывает при возврате с рабочего стола или из терминала, сохраняет состояние при переходе через родительские окна модальных диалогов.

### 3. Лёгкий трей, графические настройки и 20 языков
- **Ноль расхода GUI-памяти в простое**: окно настроек запускается отдельным процессом только при двойном клике по значку в трее или выборе **Настройки...**.
  - **Windows 10/11 и Linux**: современный интерфейс `egui` / `eframe`, следующий за светлой/тёмной темой системы.
  - **Специальная сборка для Windows 7 SP1+**: чистый Win32 UI со статическим CRT — **без зависимостей GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 МБ).
- **Полный контроль**: запись горячей клавиши, включение автосинхронизации, выбор клавиши обхода, автонажатие Enter в диалогах выбора папки GTK (Linux), автозапуск и 20 языков интерфейса:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Готовая поддержка GNOME Wayland и логирование по умолчанию
- **Автоопределение сеанса**: при запуске автоматически различает `X11` и `Wayland (GNOME)`.
- **Автонастройка GNOME Wayland**: автоматически устанавливает расширение `folderhop@folderhop.dev` (для GNOME 3.36–44 Legacy и GNOME 45+ ESM), синхронизирует ярлык `gsettings` и один раз запрашивает права на `/dev/uinput` через `pkexec`.
- **Лог диагностики по умолчанию**: Windows и Linux автоматически записывают `folderhop.log` (до 2 МиБ за сеанс).

---

## Поддерживаемые и проверенные платформы

| Платформа | Архитектура / Сеанс | Файловый менеджер и диалоги | Горячая клавиша | Примечания |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Проводник (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Встроенный манифест `requireAdministrator` |
| **Windows 7 SP1+** | `x86_64` | Проводник (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Чистый Win32 UI + статический CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | База `glibc 2.28`, гибридный поиск `inotify` + заголовок |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | База `glibc 2.28`, проверено на реальной системе |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Автоадаптация к GNOME 3.36–44 и 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Проверено на реальной системе |

---

## Быстрый старт

### Windows
1. Запустите `folderhop.exe` (для Windows 7 используйте сборку из `folderhop-win7-x86_64`).
2. Дважды щёлкните по значку в трее для настроек или нажмите **Ctrl+G** в диалоге файлов / терминале.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
В **GNOME Wayland** подтвердите одноразовое окно `pkexec` для `/dev/uinput`, а затем **один раз выйдите из сеанса и войдите снова**, чтобы GNOME Shell загрузил расширение `folderhop@folderhop.dev`.

---

## Конфигурация (`config.toml`)

- **Windows**: `config.toml` рядом с `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (или `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Глобальная горячая клавиша (Ctrl / Alt / Shift / Win, напр. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # В Linux по умолчанию "Alt+G"

# Автоматически синхронизировать путь при возврате из Проводника в диалог файла
click_to_switch = true

# Удерживайте эту клавишу при переключении, чтобы пропустить автосинхронизацию ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Автоматически нажимать Enter в диалогах выбора папки GTK в Linux (по умолчанию true; false — подтверждать вручную)
folder_picker_auto_enter = true

# Язык интерфейса ("auto" — язык системы, или код вроде "ru", "en", "zh-CN")
language = "auto"
```

---

## Аргументы CLI и Логи

| Флаг / Переменная | Описание |
| :--- | :--- |
| `--settings` | Открыть окно настроек напрямую |
| `--debug` / `--verbose` / `-v` | Выводить подробный лог в реальном времени в `stderr` |
| `FOLDERHOP_LOG=1` | Включить вывод лога в `stderr` через переменную окружения |
| `--trigger` | (Linux GNOME Wayland) Вызвать переход у запущенного демона |
| `--setup-wayland` | (Linux GNOME Wayland) Вручную установить расширение и синхронизировать `gsettings` |

**Путь к логу по умолчанию**: Windows — `folderhop.log` рядом с `folderhop.exe` (или `%TEMP%\folderhop.log`, переводы строк `\r\n`); Linux — `~/.config/folderhop/folderhop.log`.

---

## Сборка из исходного кода

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Статический CRT + Чистый Win32 UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Нативная сборка на Linux
```bash
./scripts/build-linux.sh
```

### 4. Мультиархитектурная Docker-сборка из Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Известные особенности платформ

- **Диалоги выбора папки GTK3 (`SELECT_FOLDER`)**: по логике самого GTK3 нажатие `Enter` в адресной строке `Ctrl+L` сразу подтверждает выбор и закрывает диалог. В FolderHop по умолчанию включено `folder_picker_auto_enter = true`; снимите флажок в Настройках, если хотите проверять путь перед ручным подтверждением.
- **Композиторы Wayland кроме GNOME**: нативный мост рассчитан на GNOME Shell; остальные композиторы автоматически работают через XWayland / X11.
