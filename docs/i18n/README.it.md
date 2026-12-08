<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Strumento multipiattaforma leggero per il salto rapido di percorso in finestre di dialogo e terminali</strong></p>
  <p>
    Ispirato a Listary · Rust nativo puro · Singolo eseguibile portatile · Zero consumo grafico a riposo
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
    <strong>Italiano</strong><br/>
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

**FolderHop** è un'utility nativa leggera pensata per cambiare percorso istantaneamente nelle **finestre di dialogo file** e nei **terminali**. Qualunque cartella sia aperta nel gestore file, puoi **raggiungerla subito** con una scorciatoia o **sincronizzarla automaticamente** tornando al dialogo.

## Funzionalità principali

### 1. Salto istantaneo da scorciatoia (predefinito Windows `Ctrl+G` · Linux `Alt+G`)
- **Finestre Apri / Salva / Seleziona cartella**:
  - Legge automaticamente la directory della finestra del gestore file usata più di recente e vi sposta il dialogo all'istante.
  - **Conservazione del nome file al salvataggio**: non cancella il nome digitato o precompilato e mantiene il focus nel campo nome (supportato anche su GTK3 Linux come Firefox e Chrome).
  - **Windows**: supporto nativo per `IFileDialog` moderno e per il selettore classico `SHBrowseForFolder`.
  - **Linux**: compatibile con GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, ecc.
- **`cd` rapido nel terminale**:
  - **Windows**: rileva Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) e WSL, inviando il comando corretto (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) tramite Unicode senza toccare gli appunti.
  - **Linux**: rileva MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal e ripristina gli appunti dopo l'incolla.

### 2. Sincronizzazione automatica al ritorno al dialogo (`click_to_switch`)
- Dopo aver navigato nel gestore file, **torna semplicemente alla finestra di dialogo** e FolderHop sincronizzerà il percorso senza rubare il focus.
- **Modificatore di esclusione temporanea (`Shift` predefinito)**: tieni premuto `Shift` (`Alt` / `Ctrl` / `None`) per saltare la sincronizzazione in quel passaggio.
- **Protezione da attivazioni involontarie**: non scatta tornando dal desktop o da un terminale.

### 3. Area di notifica leggera, Impostazioni grafiche e 20 lingue
- **Zero memoria GUI a riposo**: la finestra Impostazioni viene avviata su richiesta in un sottoprocesso al doppio clic sull'icona o scegliendo **Impostazioni...**.
  - **Windows 10/11 & Linux**: interfaccia `egui` / `eframe` che segue il tema chiaro/scuro di sistema.
  - **Build dedicata Windows 7 SP1+**: interfaccia Win32 pura con CRT statico — **zero dipendenze GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 MB).
- **Controlli completi**: registrazione scorciatoia, sincronizzazione automatica, tasto di esclusione, Invio automatico nei selettori cartella GTK (Linux), avvio automatico e 20 lingue integrate:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Supporto GNOME Wayland pronto all'uso e log predefiniti
- **Rilevamento automatico sessione**: distingue `X11` e `Wayland (GNOME)` all'avvio.
- **Configurazione automatica GNOME Wayland**: installa automaticamente l'estensione `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy e GNOME 45+ ESM), sincronizza `gsettings` e chiede una sola volta i permessi `/dev/uinput` tramite `pkexec`.
- **Log diagnostico predefinito**: scrive `folderhop.log` (max 2 MiB per sessione) su Windows e Linux.

---

## Piattaforme supportate e verificate

| Piattaforma | Architettura / Sessione | Gestore file & Finestre | Scorciatoia predefinita | Note |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Esplora file (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Manifesto `requireAdministrator` incorporato |
| **Windows 7 SP1+** | `x86_64` | Esplora file (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | UI Win32 pura + CRT statico, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Base `glibc 2.28`, risoluzione `inotify` + titolo |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Base `glibc 2.28`, verificato dal vivo |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Adattamento automatico GNOME 3.36–44 e 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Verificato dal vivo |

---

## Avvio rapido

### Windows
1. Avvia `folderhop.exe` (su Windows 7 usa la build in `folderhop-win7-x86_64`).
2. Doppio clic sull'icona nella barra per le Impostazioni o premi **Ctrl+G** nei dialoghi e terminali.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Su **GNOME Wayland**, approva la finestra `pkexec` una tantum per `/dev/uinput` e poi **esegui logout e nuovo login una volta** per caricare `folderhop@folderhop.dev` in GNOME Shell.

---

## Configurazione (`config.toml`)

- **Windows**: `config.toml` accanto a `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (o `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Scorciatoia globale di salto (Ctrl / Alt / Shift / Win, es. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Predefinito su Linux: "Alt+G"

# Sincronizza automaticamente il percorso al ritorno da Esplora file alla finestra di dialogo
click_to_switch = true

# Tieni premuto questo tasto durante il cambio finestra per saltare la sincronizzazione ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Premere Invio automaticamente nei selettori di cartella GTK su Linux (predefinito true; false per conferma manuale)
folder_picker_auto_enter = true

# Lingua dell'interfaccia ("auto" segue il sistema, oppure un codice come "it", "en", "zh-CN")
language = "auto"
```

---

## Flag CLI & Log

| Flag / Variabile | Descrizione |
| :--- | :--- |
| `--settings` | Apre direttamente la finestra Impostazioni |
| `--debug` / `--verbose` / `-v` | Stampa i log diagnostici in tempo reale su `stderr` |
| `FOLDERHOP_LOG=1` | Abilita i log su `stderr` tramite variabile d'ambiente |
| `--trigger` | (Linux GNOME Wayland) Attiva il salto sul demone in esecuzione |
| `--setup-wayland` | (Linux GNOME Wayland) Installa manualmente l'estensione e sincronizza `gsettings` |

**Percorso log predefinito**: Windows in `folderhop.log` vicino a `folderhop.exe` (o `%TEMP%\folderhop.log`, a capo `\r\n`); Linux in `~/.config/folderhop/folderhop.log`.

---

## Compilazione da sorgente

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT statico + UI Win32 pura)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Build nativa Linux
```bash
./scripts/build-linux.sh
```

### 4. Cross-build Docker multi-architettura da Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Note note sulla piattaforma

- **Selettori di cartella GTK3 (`SELECT_FOLDER`)**: per comportamento nativo di GTK3, premere `Invio` nella barra `Ctrl+L` conferma e chiude subito la finestra. FolderHop imposta `folder_picker_auto_enter = true` di default; deseleziona l'opzione nelle Impostazioni se preferisci confermare manualmente.
- **Compositori Wayland non GNOME**: il bridge Wayland nativo supporta GNOME Shell; altri compositori passano automaticamente alla modalità XWayland / X11.
