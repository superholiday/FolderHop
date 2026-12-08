<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>फ़ाइल डायलॉग और टर्मिनल के लिए हल्का क्रॉस-प्लेटफ़ॉर्म तेज़ पथ जंप टूल</strong></p>
  <p>
    Listary से प्रेरित · शुद्ध नेटिव Rust · सिंगल पोर्टेबल बाइनरी · निष्क्रिय अवस्था में शून्य GUI मेमोरी उपयोग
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
    <a href="README.ar.md">العربية</a> ·
    <strong>हिन्दी</strong>
  </p>
</div>

---

**FolderHop** एक हल्का नेटिव टूल है जो **फ़ाइल डायलॉग** और **टर्मिनल विंडो** में तुरंत पथ बदलने के लिए बनाया गया है। आपके फ़ाइल मैनेजर में जो भी फ़ोल्डर खुला है, आप एक शॉर्टकट से **सीधे वहाँ पहुँच सकते हैं** या डायलॉग पर लौटने पर पथ **स्वतः सिंक** कर सकते हैं।

## मुख्य विशेषताएँ

### 1. शॉर्टकट से तुरंत जंप (Windows डिफ़ॉल्ट `Ctrl+G` · Linux डिफ़ॉल्ट `Alt+G`)
- **ओपन / सेव / फ़ोल्डर चयन डायलॉग**:
  - सबसे हाल ही में सक्रिय फ़ाइल मैनेजर विंडो की निर्देशिका को स्वतः पढ़ता है और डायलॉग को तुरंत वहाँ ले जाता है।
  - **सेव करते समय फ़ाइल नाम सुरक्षित**: टाइप किया गया या डिफ़ॉल्ट फ़ाइल नाम नहीं मिटता और फ़ोकस फ़ाइल नाम फ़ील्ड में बना रहता है (Firefox और Chrome जैसे Linux GTK3 सेव डायलॉग सहित)।
  - **Windows**: आधुनिक `IFileDialog` और पुराने `SHBrowseForFolder` दोनों का नेटिव समर्थन।
  - **Linux**: GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11` आदि के साथ संगत।
- **टर्मिनल में तेज़ `cd`**:
  - **Windows**: Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) और WSL को स्वतः पहचानता है और क्लिपबोर्ड छुए बिना Unicode इनपुट द्वारा सही कमांड (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) भेजता है।
  - **Linux**: MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal को पहचानकर पेस्ट के बाद क्लिपबोर्ड पुनर्स्थापित करता है।

### 2. डायलॉग पर लौटने पर स्वतः सिंक (`click_to_switch`)
- फ़ाइल मैनेजर में फ़ोल्डर बदलने के बाद बस **फ़ाइल डायलॉग पर वापस आएं** — FolderHop फ़ोकस छीने बिना नवीनतम पथ सिंक कर देगा।
- **अस्थायी बायपास कुंजी (डिफ़ॉल्ट `Shift`)**: उस बार स्वतः सिंक छोड़ने के लिए विंडो बदलते समय `Shift` (`Alt` / `Ctrl` / `None`) दबाए रखें।
- **गलत ट्रिगर से सुरक्षा**: डेस्कटॉप या टर्मिनल से लौटने पर सक्रिय नहीं होता।

### 3. हल्का सिस्टम ट्रे, ग्राफ़िकल सेटिंग्स और 20 भाषाएँ
- **निष्क्रिय अवस्था में शून्य GUI मेमोरी**: ट्रे आइकन पर डबल-क्लिक करने या **सेटिंग्स...** चुनने पर ही अलग उप-प्रक्रिया में खुलता है।
  - **Windows 10/11 और Linux**: सिस्टम लाइट/डार्क थीम का अनुसरण करने वाला `egui` / `eframe` UI।
  - **विशेष Windows 7 SP1+ बिल्ड**: स्टैटिक CRT के साथ शुद्ध Win32 UI — **GPU / DX12 / OpenGL / VC++ Redistributable की कोई आवश्यकता नहीं** (~1.9 MB)।
- **पूर्ण नियंत्रण**: शॉर्टकट रिकॉर्डिंग, स्वतः सिंक, बायपास कुंजी, Linux GTK फ़ोल्डर चयन स्वतः Enter, ऑटोस्टार्ट और 20 भाषाएँ:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. आउट-ऑफ़-द-बॉक्स GNOME Wayland समर्थन और डिफ़ॉल्ट लॉग
- **स्वचालित सत्र पहचान**: स्टार्टअप पर `X11` और `Wayland (GNOME)` की स्वतः पहचान करता है।
- **स्वचालित GNOME Wayland सेटअप**: `folderhop@folderhop.dev` एक्सटेंशन (GNOME 3.36–44 Legacy और GNOME 45+ ESM) स्वतः इंस्टॉल करता है, `gsettings` शॉर्टकट सिंक करता है और `/dev/uinput` के लिए एक बार `pkexec` अनुमति माँगता है।
- **डिफ़ॉल्ट डायग्नोस्टिक लॉग**: Windows और Linux दोनों पर स्वतः `folderhop.log` (अधिकतम 2 MiB प्रति सत्र) लिखता है।

---

## समर्थित और परीक्षित प्लेटफ़ॉर्म

| प्लेटफ़ॉर्म | आर्किटेक्चर / सत्र | फ़ाइल मैनेजर और डायलॉग | डिफ़ॉल्ट शॉर्टकट | टिप्पणियाँ |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | एम्बेडेड `requireAdministrator` मैनिफ़ेस्ट |
| **Windows 7 SP1+** | `x86_64` | Explorer (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | शुद्ध Win32 UI + स्टैटिक CRT, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | `glibc 2.28` आधार, `inotify` + शीर्षक समाधान |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | `glibc 2.28` आधार, लाइव सत्यापित |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | GNOME 3.36–44 और 45+ (ESM) के लिए स्वतः अनुकूलन |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | लाइव सत्यापित |

---

## त्वरित आरंभ

### Windows
1. `folderhop.exe` चलाएँ (Windows 7 के लिए `folderhop-win7-x86_64` बिल्ड उपयोग करें)।
2. सेटिंग्स के लिए ट्रे आइकन पर डबल-क्लिक करें या डायलॉग/टर्मिनल में **Ctrl+G** दबाएँ।

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
**GNOME Wayland** पर `/dev/uinput` के लिए एक बार का `pkexec` डायलॉग स्वीकृत करें और एक्सटेंशन लोड करने के लिए **एक बार लॉग आउट करके पुनः लॉग इन करें**।

---

## कॉन्फ़िगरेशन (`config.toml`)

- **Windows**: `folderhop.exe` के पास `config.toml`
- **Linux**: `~/.config/folderhop/config.toml` (या `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# ग्लोबल जंप शॉर्टकट (Ctrl / Alt / Shift / Win, जैसे "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Linux पर डिफ़ॉल्ट "Alt+G" है

# Explorer से फ़ाइल डायलॉग पर लौटने पर पथ स्वतः सिंक करें
click_to_switch = true

# ऑटो-सिंक छोड़ने के लिए स्विच करते समय यह कुंजी दबाए रखें ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Linux GTK फ़ोल्डर चयन डायलॉग में पथ डालने के बाद स्वतः Enter दबाएं (डिफ़ॉल्ट true; मैन्युअल पुष्टि हेतु false रखें)
folder_picker_auto_enter = true

# इंटरफ़ेस भाषा ("auto" सिस्टम के अनुसार, या कोड जैसे "hi", "en", "zh-CN")
language = "auto"
```

---

## CLI विकल्प और लॉग

| विकल्प / पर्यावरण चर | विवरण |
| :--- | :--- |
| `--settings` | सीधे सेटिंग्स विंडो खोलें |
| `--debug` / `--verbose` / `-v` | `stderr` पर रीयल-टाइम विस्तृत डायग्नोस्टिक लॉग दिखाएँ |
| `FOLDERHOP_LOG=1` | पर्यावरण चर से `stderr` लॉगिंग सक्षम करें |
| `--trigger` | (Linux GNOME Wayland) चल रहे डेमॉन में जंप ट्रिगर करें |
| `--setup-wayland` | (Linux GNOME Wayland) मैन्युअल रूप से एक्सटेंशन और `gsettings` सिंक करें |

**डिफ़ॉल्ट लॉग स्थान**: Windows में `folderhop.exe` के पास `folderhop.log` (या `%TEMP%\folderhop.log`, `\r\n` लाइन एंडिंग); Linux में `~/.config/folderhop/folderhop.log`।

---

## स्रोत से बिल्ड करें

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (स्टैटिक CRT + शुद्ध Win32 UI)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. नेटिव Linux बिल्ड
```bash
./scripts/build-linux.sh
```

### 4. Windows से मल्टी-आर्क Docker क्रॉस-बिल्ड (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## ज्ञात प्लेटफ़ॉर्म टिप्पणियाँ

- **GTK3 फ़ोल्डर चयन डायलॉग (`SELECT_FOLDER`)**: GTK3 के डिज़ाइन के अनुसार `Ctrl+L` पता पट्टी में `Enter` दबाने पर चयन तुरंत पुष्ट होकर डायलॉग बंद हो जाता है। FolderHop डिफ़ॉल्ट रूप से `folder_picker_auto_enter = true` उपयोग करता है; मैन्युअल रूप से Enter दबाने के लिए सेटिंग्स में यह विकल्प अनचेक करें।
- **गैर-GNOME Wayland कंपोज़िटर**: नेटिव Wayland ब्रिज GNOME Shell के लिए है; अन्य कंपोज़िटर स्वतः XWayland / X11 मोड में चलते हैं।
