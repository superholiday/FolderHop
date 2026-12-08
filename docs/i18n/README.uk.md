<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Легка кросплатформна утиліта для миттєвого переходу до теки в діалогах файлів і терміналах</strong></p>
  <p>
    Натхненна Listary · Нативний Rust · Один портативний файл · Нульове споживання GUI-пам'яті у фоні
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
    <strong>Українська</strong> ·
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

**FolderHop** — це компактна нативна утиліта для швидкого переходу до потрібного каталогу у **діалогах файлів** і **терміналах**. Яка б тека не була відкрита у файловому менеджері, ви можете **миттєво перейти туди** гарячою клавішею або **автоматично синхронізувати** шлях при поверненні в діалог.

## Основні можливості

### 1. Миттєвий перехід гарячою клавішею (Windows `Ctrl+G` · Linux `Alt+G` типово)
- **Діалоги Відкрити / Зберегти / Вибрати теку**:
  - Автоматично зчитує шлях останнього активного вікна файлового менеджера та переводить діалог до нього.
  - **Збереження імені файлу**: під час переходу в діалозі збереження ім'я файлу не очищується, а фокус залишається в полі імені (включно з GTK3-діалогами Firefox і Chrome у Linux).
  - **Windows**: нативна підтримка `IFileDialog` і класичного дерева `SHBrowseForFolder`.
  - **Linux**: сумісність із GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` тощо.
- **Швидкий `cd` у терміналі**:
  - **Windows**: розпізнає Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) та WSL, вводячи відповідну команду (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) через Unicode без зміни буфера обміну.
  - **Linux**: розпізнає MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal та відновлює буфер обміну після вставки.

### 2. Автосинхронізація при поверненні до діалогу (`click_to_switch`)
- Перегляньте каталоги у файловому менеджері й **просто поверніться до діалогу** — FolderHop автоматично синхронізує шлях, не перехоплюючи фокус.
- **Клавіша обходу (типово `Shift`)**: утримуйте `Shift` (`Alt` / `Ctrl` / `None`) під час перемикання вікон, щоб пропустити синхронізацію один раз.
- **Захист від хибних спрацювань**: не спрацьовує при поверненні з робочого столу або термінала.

### 3. Легкий трей, графічні налаштування та 20 мов
- **Нульові витрати GUI-пам'яті у фоні**: вікно налаштувань запускається окремим підпроцесом лише за подвійним кліком на значку трею або вибором **Налаштування...**.
  - **Windows 10/11 & Linux**: інтерфейс `egui` / `eframe`, що наслідує світлу/темну тему системи.
  - **Окрема збірка для Windows 7 SP1+**: чистий Win32 UI зі статичним CRT — **без залежностей GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 МБ).
- **Повний контроль**: запис клавіші, автосинхронізація, клавіша обходу, автопідтвердження Enter у діалогах вибору теки GTK (Linux), автозапуск і 20 мов інтерфейсу:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Підтримка GNOME Wayland «з коробки» та типове логування
- **Автовизначення сеансу**: автоматично розрізняє `X11` і `Wayland (GNOME)` під час запуску.
- **Автоналаштування GNOME Wayland**: встановлює розширення `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy і GNOME 45+ ESM), синхронізує комбінацію `gsettings` та один раз запитує доступ `/dev/uinput` через `pkexec`.
- **Типовий діагностичний журнал**: Windows і Linux автоматично записують `folderhop.log` (до 2 МіБ на сеанс).

---

## Підтримувані й перевірені платформи

| Платформа | Архітектура / Сеанс | Файловий менеджер і діалоги | Типова клавіша | Примітки |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Провідник (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Вбудований маніфест `requireAdministrator` |
| **Windows 7 SP1+** | `x86_64` | Провідник (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Чистий Win32 UI + статичний CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | База `glibc 2.28`, гібридний пошук `inotify` + заголовок |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | База `glibc 2.28`, перевірено наживо |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Автоадаптація до GNOME 3.36–44 та 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Перевірено наживо |

---

## Швидкий старт

### Windows
1. Запустіть `folderhop.exe` (для Windows 7 використовуйте збірку з `folderhop-win7-x86_64`).
2. Двічі клацніть значок у треї для налаштувань або натисніть **Ctrl+G** у діалозі чи терміналі.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
У **GNOME Wayland** підтвердьте одноразовий запит `pkexec` для `/dev/uinput`, а потім **один раз вийдіть і знову увійдіть у сеанс**, щоб GNOME Shell завантажив `folderhop@folderhop.dev`.

---

## Конфігурація (`config.toml`)

- **Windows**: `config.toml` поруч із `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (або `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Гаряча клавіша переходу (Ctrl / Alt / Shift / Win, напр. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # У Linux типово "Alt+G"

# Автоматично синхронізувати шлях при поверненні з Провідника до діалогу файлу
click_to_switch = true

# Утримуйте цю клавішу під час перемикання, щоб пропустити автосинхронізацію ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Автоматично натискати Enter у діалогах вибору теки GTK у Linux (типово true; false — підтверджувати вручну)
folder_picker_auto_enter = true

# Мова інтерфейсу ("auto" — мова системи, або код як "uk", "en", "zh-CN")
language = "auto"
```

---

## Прапорці CLI та Журнал

| Прапорець / Змінна | Опис |
| :--- | :--- |
| `--settings` | Відкрити вікно налаштувань напряму |
| `--debug` / `--verbose` / `-v` | Виводити докладний журнал у реальному часі в `stderr` |
| `FOLDERHOP_LOG=1` | Увімкнути журнал у `stderr` через змінну середовища |
| `--trigger` | (Linux GNOME Wayland) Запустити перехід у фоновому демоні |
| `--setup-wayland` | (Linux GNOME Wayland) Вручну встановити розширення та синхронізувати `gsettings` |

**Типовий шлях до логу**: Windows — `folderhop.log` поруч із `folderhop.exe` (або `%TEMP%\folderhop.log`, `\r\n`); Linux — `~/.config/folderhop/folderhop.log`.

---

## Збірка з вихідного коду

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (Статичний CRT + Чистий Win32 UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Нативна збірка Linux
```bash
./scripts/build-linux.sh
```

### 4. Крос-збірка Docker для кількох архітектур із Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Відомі особливості платформ

- **Діалоги вибору теки GTK3 (`SELECT_FOLDER`)**: за архітектурою GTK3 натискання `Enter` у рядку адреси `Ctrl+L` одразу підтверджує вибір і закриває діалог. У FolderHop типово ввімкнено `folder_picker_auto_enter = true`; зніміть позначку в Налаштуваннях, якщо хочете спершу перевірити шлях перед ручним Enter.
- **Інші композитори Wayland**: нативний міст підтримує GNOME Shell; інші композитори автоматично працюють через XWayland / X11.
