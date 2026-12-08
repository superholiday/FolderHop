<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Herramienta multiplataforma ligera de salto rápido de rutas para diálogos y terminales</strong></p>
  <p>
    Inspirado en Listary · Rust nativo puro · Binario único portable · Cero consumo gráfico en reposo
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
    <strong>Español</strong> ·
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

**FolderHop** es una utilidad nativa ligera enfocada en saltar rápidamente de ruta dentro de **diálogos de archivo** y **ventanas de terminal**. Sea cual sea la carpeta que tengas abierta en tu gestor de archivos, puedes **ir directo a ella** con un atajo o **sincronizar automáticamente** al volver al diálogo.

## Funciones principales

### 1. Salto rápido con atajo (Windows `Ctrl+G` · Linux `Alt+G` por defecto)
- **Diálogos de Abrir / Guardar / Seleccionar carpeta**:
  - Lee automáticamente el directorio de la ventana del gestor de archivos usada más recientemente y salta allí al instante.
  - **Conservación del nombre al guardar**: conserva el nombre escrito o predeterminado y mantiene el foco en el campo de nombre (también en diálogos GTK3 de Linux como Firefox y Chrome).
  - **Windows**: soporte nativo para `IFileDialog` moderno y el árbol clásico `SHBrowseForFolder`.
  - **Linux**: compatible con GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, etc.
- **`cd` rápido en terminales**:
  - **Windows**: detecta Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) y WSL, enviando el comando adecuado (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) mediante Unicode sin tocar el portapapeles.
  - **Linux**: detecta MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal y restaura el portapapeles tras pegar.

### 2. Sincronización automática al volver al diálogo (`click_to_switch`)
- Tras navegar en el gestor de archivos, simplemente **vuelve al diálogo** para sincronizarlo automáticamente sin robar foco.
- **Modificador de omisión temporal (`Shift` por defecto)**: mantén pulsado `Shift` (`Alt` / `Ctrl` / `None`) al cambiar de ventana para omitir esa sincronización.
- **Protección contra disparos accidentales**: no se activa al volver del escritorio o de una terminal y conserva el estado a través de ventanas padre modales.

### 3. Bandeja ligera, Configuración gráfica y 20 idiomas
- **Cero RAM gráfica en reposo**: la ventana de configuración se abre bajo demanda en un subproceso al hacer doble clic en la bandeja o elegir **Configuración...**.
  - **Windows 10/11 & Linux**: interfaz `egui` / `eframe` adaptada al tema claro/oscuro del sistema.
  - **Compilación dedicada Windows 7 SP1+**: interfaz Win32 pura con CRT estático — **sin dependencias de GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 MB).
- **Control completo**: grabador de atajos, sincronización automática, modificador de omisión, confirmación automática con Enter en selectores de carpeta GTK (Linux), inicio automático y 20 idiomas integrados:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Soporte GNOME Wayland listo para usar y registros por defecto
- **Detección automática de sesión**: distingue entre `X11` y `Wayland (GNOME)` al iniciar.
- **Despliegue automático en GNOME Wayland**: instala automáticamente la extensión `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy y GNOME 45+ ESM), sincroniza `gsettings` y solicita una sola vez permisos `/dev/uinput` mediante `pkexec`.
- **Registro de diagnóstico por defecto**: escribe `folderhop.log` (máximo 2 MiB por sesión) en Windows y Linux.

---

## Plataformas compatibles y verificadas

| Plataforma | Arquitectura / Sesión | Gestor de archivos y Diálogos | Atajo por defecto | Notas |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorador (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Manifiesto `requireAdministrator` integrado |
| **Windows 7 SP1+** | `x86_64` | Explorador (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | UI Win32 pura + CRT estático, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Base `glibc 2.28`, resolución híbrida `inotify` + título |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Base `glibc 2.28`, verificado en hardware real |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Adaptación automática a GNOME 3.36–44 y 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Verificado en hardware real |

---

## Inicio rápido

### Windows
1. Ejecuta `folderhop.exe` (para Windows 7 usa la compilación de `folderhop-win7-x86_64`).
2. Haz doble clic en el icono de la bandeja para configurar o pulsa **Ctrl+G** en cualquier diálogo o terminal.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
En **GNOME Wayland**, aprueba el diálogo único `pkexec` para `/dev/uinput` y **cierra sesión y vuelve a iniciarla una vez** para que GNOME Shell cargue `folderhop@folderhop.dev`.

---

## Configuración (`config.toml`)

- **Windows**: `config.toml` junto a `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (o `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Atajo global de salto (Ctrl / Alt / Shift / Win, ej. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # En Linux el valor predeterminado es "Alt+G"

# Sincronizar automáticamente la ruta al volver del Explorador al diálogo de archivo
click_to_switch = true

# Mantén esta tecla al cambiar de ventana para omitir la sincronización ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Pulsar Enter automáticamente en selectores de carpeta GTK de Linux (true por defecto; false para confirmar manualmente)
folder_picker_auto_enter = true

# Idioma de interfaz ("auto" para seguir al sistema o un código como "es", "en", "zh-CN")
language = "auto"
```

---

## Opciones CLI y Registros

| Opción / Variable | Descripción |
| :--- | :--- |
| `--settings` | Abre directamente la ventana de Configuración |
| `--debug` / `--verbose` / `-v` | Muestra registros detallados en tiempo real en `stderr` |
| `FOLDERHOP_LOG=1` | Activa la salida a `stderr` mediante variable de entorno |
| `--trigger` | (Linux GNOME Wayland) Dispara el salto en el demonio activo |
| `--setup-wayland` | (Linux GNOME Wayland) Instala manualmente la extensión y sincroniza `gsettings` |

**Ubicación de registro por defecto**: Windows en `folderhop.log` junto a `folderhop.exe` (o `%TEMP%\folderhop.log`, saltos `\r\n`); Linux en `~/.config/folderhop/folderhop.log`.

---

## Compilar desde el código fuente

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT estático + UI Win32 pura)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Compilación nativa en Linux
```bash
./scripts/build-linux.sh
```

### 4. Compilación cruzada Docker multiarquitectura desde Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Notas conocidas de plataforma

- **Selectores de carpeta GTK3 (`SELECT_FOLDER`)**: por diseño de GTK3, pulsar `Enter` en la barra de ruta `Ctrl+L` confirma y cierra el diálogo de inmediato. FolderHop usa `folder_picker_auto_enter = true` por defecto; desmarca **Confirmar selectores de carpeta con Enter** en Configuración si prefieres confirmar manualmente.
- **Compositores Wayland fuera de GNOME**: el puente nativo apunta a GNOME Shell; otros compositores usan automáticamente XWayland / X11.
