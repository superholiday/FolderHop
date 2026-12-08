<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>أداة خفيفة متعددة المنصات للانتقال السريع إلى المسارات في مربعات حوار الملفات والطرفيات</strong></p>
  <p>
    مستوحاة من Listary · مبنية بلغة Rust الأصلية · ملف تنفيذي واحد محمول · استهلاك صفري لذاكرة الواجهة في الخمول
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
    <a href="README.id.md">Bahasa Indonesia</a> ·
    <strong>العربية</strong> ·
    <a href="README.hi.md">हिन्दी</a>
  </p>
</div>

---

**FolderHop** هي أداة أصلية خفيفة مخصصة للانتقال الفوري إلى المسارات داخل **مربعات حوار الملفات** و**نوافذ الطرفية**. أي مجلد تفتحه في مدير الملفات يمكنك **القفز إليه فوراً** باختصار واحد أو **مزامنته تلقائياً** عند العودة إلى مربع الحوار.

## الميزات الرئيسية

### 1. الانتقال الفوري باختصار لوحة المفاتيح (افتراضي ويندوز `Ctrl+G` · لينكس `Alt+G`)
- **مربعات حوار الفتح / الحفظ / اختيار المجلد**:
  - يقرأ تلقائياً مسار نافذة مدير الملفات الأحدث استخداماً وينقل مربع الحوار إليها فوراً.
  - **الحفاظ على اسم الملف عند الحفظ**: لا يمسح الاسم المكتوب أو المقترح ويبقي التركيز في حقل الاسم (بما في ذلك نوافذ GTK3 على لينكس مثل Firefox وChrome).
  - **Windows**: دعم أصلي لكل من `IFileDialog` الحديث ونافذة الشجرة التقليدية `SHBrowseForFolder`.
  - **Linux**: يدعم GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`) وQt وKylin `peony-qt-filedialog` وUOS `dde-file-dialog` / `dde-select-dialog-x11`.
- **`cd` سريع في الطرفية**:
  - **Windows**: يتعرف تلقائياً على Windows Terminal وPowerShell / pwsh وCMD وGit Bash (`mintty`) وWSL، ويرسل الأمر المناسب (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) عبر Unicode دون لمس الحافظة.
  - **Linux**: يتعرف على MATE وUKUI / Kylin وDeepin وGNOME وXFCE4 Terminal وKonsole وAlacritty وKitty وWezTerm وQTerminal، ويلصق بأمان عبر الحافظة ثم يستعيد محتواها السابق.

### 2. المزامنة التلقائية عند العودة إلى مربع الحوار (`click_to_switch`)
- بعد التصفح في مدير الملفات، **عد فقط إلى مربع حوار الملفات** ليقوم FolderHop بمزامنة المسار تلقائياً دون سلب التركيز.
- **مفتاح التجاوز المؤقت (`Shift` افتراضياً)**: اضغط مع الاستمرار على `Shift` (قابل للتغيير إلى `Alt` / `Ctrl` / `None`) لتخطي المزامنة في تلك المرة.
- **حماية من التشغيل غير المقصود**: لا يعمل عند العودة من سطح المكتب أو الطرفية.

### 3. أيقونة شريط مهام خفيفة، واجهة إعدادات و20 لغة
- **استهلاك صفري لذاكرة الواجهة في الخمول**: تُطلق نافذة الإعدادات كعملية فرعية عند الحاجة فقط (بالنقر المزدوج على الأيقونة أو اختيار **الإعدادات...**).
  - **Windows 10/11 وLinux**: واجهة `egui` / `eframe` تتبع السمة الفاتحة/الداكنة للنظام.
  - **إصدار مخصص لنظام Windows 7 SP1+**: واجهة Win32 أصلية خالصة مع CRT ثابت — **دون أي اعتماد على GPU أو DX12 أو OpenGL أو VC++ Redistributable** (~1.9 ميجابايت).
- **تحكم كامل**: تسجيل الاختصار، تشغيل/إيقاف المزامنة التلقائية، مفتاح التجاوز، تأكيد Enter التلقائي لمربعات اختيار المجلد في GTK (لينكس)، البدء التلقائي، و20 لغة مدمجة:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. دعم جاهز لـ GNOME Wayland وسجلات تشخيص افتراضية
- **اكتشاف تلقائي للجلسة**: يميز تلقائياً بين `X11` و`Wayland (GNOME)` عند التشغيل.
- **تهيئة تلقائية على GNOME Wayland**: يثبت تلقائياً إضافة `folderhop@folderhop.dev` (لـ GNOME 3.36–44 Legacy وGNOME 45+ ESM)، ويزامن اختصار `gsettings`، ويطلب صلاحية `/dev/uinput` مرة واحدة عبر `pkexec`.
- **سجل تشخيصي افتراضي**: يكتب تلقائياً `folderhop.log` (بحد أقصى 2 ميجابايت لكل جلسة) على Windows وLinux.

---

## المنصات المدعومة والمختبرة

| المنصة | المعمارية / الجلسة | مدير الملفات ومربعات الحوار | الاختصار الافتراضي | ملاحظات |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | المستكشف (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | بيان `requireAdministrator` مدمج |
| **Windows 7 SP1+** | `x86_64` | المستكشف (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | واجهة Win32 خالصة + CRT ثابت، PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | أساس `glibc 2.28`، حل المسار عبر `inotify` والعنوان |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | أساس `glibc 2.28`، تم التحقق عملياً |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | يتكيف تلقائياً مع GNOME 3.36–44 و45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | تم التحقق عملياً |

---

## البدء السريع

### Windows
1. شغّل `folderhop.exe` (لنظام Windows 7 استخدم البناء في `folderhop-win7-x86_64`).
2. انقر نقراً مزدوجاً على أيقونة شريط النظام للإعدادات أو استخدم **Ctrl+G** داخل مربعات الحوار والطرفيات.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
على **GNOME Wayland** وافق على نافذة `pkexec` لمرة واحدة لـ `/dev/uinput` ثم **سجّل الخروج وأعد تسجيل الدخول مرة واحدة** ليتم تحميل `folderhop@folderhop.dev`.

---

## ملف الإعدادات (`config.toml`)

- **Windows**: `config.toml` بجانب `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (أو `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# اختصار القفز العام (Ctrl / Alt / Shift / Win، مثل "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # الافتراضي على لينكس هو "Alt+G"

# مزامنة المسار تلقائياً عند العودة من المستكشف إلى مربع حوار الملفات
click_to_switch = true

# اضغط مع الاستمرار على هذا المفتاح أثناء التبديل لتخطي المزامنة التلقائية ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# الضغط تلقائياً على Enter في مربعات اختيار مجلد GTK على لينكس (الافتراضي true؛ ضع false للتأكيد يدوياً)
folder_picker_auto_enter = true

# لغة الواجهة ("auto" لاتباع النظام أو رمز مثل "ar", "en", "zh-CN")
language = "auto"
```

---

## خيارات سطر الأوامر والسجلات

| الخيار / المتغير | الوصف |
| :--- | :--- |
| `--settings` | فتح نافذة الإعدادات مباشرة |
| `--debug` / `--verbose` / `-v` | طباعة السجلات التفصيلية مباشرة إلى `stderr` |
| `FOLDERHOP_LOG=1` | تفعيل إخراج السجل إلى `stderr` عبر متغير البيئة |
| `--trigger` | (Linux GNOME Wayland) تشغيل القفز في الخدمة النشطة |
| `--setup-wayland` | (Linux GNOME Wayland) تثبيت الإضافة ومزامنة `gsettings` يدوياً |

**مسار السجل الافتراضي**: Windows في `folderhop.log` بجانب `folderhop.exe` (أو `%TEMP%\folderhop.log` بأسطر `\r\n`)؛ Linux في `~/.config/folderhop/folderhop.log`.

---

## البناء من المصدر

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT ثابت + واجهة Win32 أصلية)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. البناء المحلي على Linux
```bash
./scripts/build-linux.sh
```

### 4. البناء المتقاطع عبر Docker من Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## ملاحظات معروفة حول المنصات

- **مربعات اختيار المجلد GTK3 (`SELECT_FOLDER`)**: وفق تصميم GTK3، يؤدي الضغط على `Enter` في شريط المسار `Ctrl+L` إلى تأكيد الاختيار وإغلاق مربع الحوار فوراً. يفعّل FolderHop خيار `folder_picker_auto_enter = true` افتراضياً؛ يمكنك إلغاء تحديده في الإعدادات للمراجعة قبل الضغط على Enter يدوياً.
- **بيئات Wayland غير GNOME**: يستهدف الجسر الأصلي GNOME Shell؛ بينما تعود البيئات الأخرى تلقائياً إلى وضع XWayland / X11.
