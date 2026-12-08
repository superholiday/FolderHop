<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Outil multiplateforme léger de saut rapide de chemin pour dialogues de fichiers et terminaux</strong></p>
  <p>
    Inspiré de Listary · 100 % Rust natif · Binaire portable unique · Aucune consommation GUI en veille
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
    <strong>Français</strong> ·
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

**FolderHop** est un utilitaire natif léger dédié au saut instantané de chemin dans les **boîtes de dialogue de fichiers** et les **terminaux**. Quel que soit le dossier ouvert dans votre gestionnaire de fichiers, vous pouvez **y sauter immédiatement** d'un raccourci ou **synchroniser automatiquement** la boîte de dialogue en y revenant.

## Fonctionnalités principales

### 1. Saut instantané par raccourci (Windows `Ctrl+G` · Linux `Alt+G` par défaut)
- **Dialogues Ouvrir / Enregistrer / Sélectionner un dossier** :
  - Lit automatiquement le répertoire de la fenêtre de gestionnaire de fichiers la plus récemment active et y place la boîte de dialogue.
  - **Préservation du nom de fichier lors de l'enregistrement** : ne supprime pas le nom saisi ou proposé et garde le focus sur le champ du nom de fichier (y compris dans les dialogues GTK3 sous Linux comme Firefox et Chrome).
  - **Windows** : prise en charge native d'`IFileDialog` moderne et de l'arborescence classique `SHBrowseForFolder`.
  - **Linux** : compatible GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, etc.
- **`cd` rapide dans le terminal** :
  - **Windows** : détecte Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) et WSL, puis saisit la commande adaptée (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) via Unicode sans toucher au presse-papiers.
  - **Linux** : détecte MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal, colle en sécurité via le presse-papiers puis restaure son contenu d'origine.

### 2. Synchronisation automatique au retour sur un dialogue (`click_to_switch`)
- Après avoir parcouru des dossiers dans le gestionnaire de fichiers, **revenez simplement sur la boîte de dialogue** : FolderHop la synchronise automatiquement sans voler le focus.
- **Touche d'exception temporaire (`Shift` par défaut)** : maintenez `Shift` (configurable en `Alt` / `Ctrl` / `None`) lors du changement de fenêtre pour ignorer la synchronisation cette fois-là.
- **Protection contre les déclenchements intempestifs** : ne se déclenche pas depuis le bureau ou un terminal et préserve le suivi à travers les fenêtres parentes modales.

### 3. Zone de notification légère, Paramètres graphiques et 20 langues
- **Zéro mémoire graphique en veille** : la fenêtre des paramètres démarre à la demande dans un sous-processus lors d'un double-clic sur l'icône ou via **Paramètres...**, puis libère toutes ses ressources à la fermeture.
  - **Windows 10/11 & Linux** : interface `egui` / `eframe` suivant le thème clair/sombre du système.
  - **Édition dédiée Windows 7 SP1+** : interface Win32 pure avec CRT statique — **aucune dépendance GPU / DX12 / OpenGL / Redistribuable VC++** (~1,9 Mo).
- **Contrôles complets** : enregistrement de raccourci, activation/désactivation de la synchro auto, touche d'exception, validation par Entrée des sélecteurs de dossier GTK sous Linux, démarrage automatique et 20 langues intégrées :
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Support GNOME Wayland prêt à l'emploi et journalisation par défaut
- **Détection automatique de session** : distingue automatiquement `X11` et `Wayland (GNOME)` au démarrage.
- **Déploiement automatique sous GNOME Wayland** : installe automatiquement l'extension `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy et GNOME 45+ ESM), synchronise le raccourci `gsettings` et lance une fois `pkexec` pour configurer `/dev/uinput`.
- **Journalisation de diagnostic par défaut** : écrit automatiquement `folderhop.log` (max. 2 Mio par session) sous Windows et Linux.

---

## Plateformes prises en charge et testées

| Plateforme | Architecture / Session | Gestionnaire de fichiers & Dialogues | Raccourci par défaut | Notes |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorateur (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Manifeste `requireAdministrator` intégré |
| **Windows 7 SP1+** | `x86_64` | Explorateur (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | UI Win32 pure + CRT statique, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Base `glibc 2.28`, résolution hybride `inotify` + titre |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Base `glibc 2.28`, vérifié sur machine réelle |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Compatible GNOME 3.36–44 et 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Vérifié sur machine réelle |

---

## Démarrage rapide

### Windows
1. Lancez `folderhop.exe` (pour Windows 7, utilisez le binaire dans `folderhop-win7-x86_64`).
2. Double-cliquez sur l'icône de notification pour ouvrir les paramètres, ou utilisez **Ctrl+G** dans un dialogue de fichiers ou terminal.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
Sous **GNOME Wayland**, acceptez la fenêtre `pkexec` unique pour `/dev/uinput`, puis **déconnectez-vous et reconnectez-vous une fois** afin que GNOME Shell charge l'extension `folderhop@folderhop.dev`.

---

## Configuration (`config.toml`)

- **Windows** : `config.toml` à côté de `folderhop.exe`
- **Linux** : `~/.config/folderhop/config.toml` (ou `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Raccourci global de saut (Ctrl / Alt / Shift / Win, ex. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # "Alt+G" par défaut sous Linux

# Synchroniser automatiquement le chemin au retour depuis l'Explorateur vers une boîte de dialogue
click_to_switch = true

# Maintenir cette touche lors du changement de fenêtre pour ignorer la synchro auto ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Valider automatiquement par Entrée dans les sélecteurs de dossier GTK Linux (true par défaut ; false pour confirmer manuellement)
folder_picker_auto_enter = true

# Langue de l'interface ("auto" pour suivre le système, ou un code comme "fr", "en", "zh-CN")
language = "auto"
```

---

## Options CLI & Journaux

| Option / Variable | Description |
| :--- | :--- |
| `--settings` | Ouvre directement la fenêtre des paramètres |
| `--debug` / `--verbose` / `-v` | Affiche les journaux détaillés en temps réel sur `stderr` |
| `FOLDERHOP_LOG=1` | Active les journaux sur `stderr` via variable d'environnement |
| `--trigger` | (Linux GNOME Wayland) Déclenche le saut sur le démon actif |
| `--setup-wayland` | (Linux GNOME Wayland) Installe manuellement l'extension et synchronise `gsettings` |

**Emplacement par défaut** : Windows dans `folderhop.log` près de `folderhop.exe` (ou `%TEMP%\folderhop.log`, fins de ligne `\r\n`) ; Linux dans `~/.config/folderhop/folderhop.log`.

---

## Compiler depuis les sources

### 1. Windows 10 / 11 (`egui` / `wgpu`)
```powershell
cargo test
cargo build --release
```

### 2. Windows 7 SP1+ (CRT statique + UI Win32 pure)
```powershell
rustup toolchain install nightly
rustup component add rust-src --toolchain nightly
cargo test --no-default-features --features win32-ui
.\scripts\build-win7.ps1
```

### 3. Compilation native Linux
```bash
./scripts/build-linux.sh
```

### 4. Compilation croisée Docker multi-architecture depuis Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Notes connues par plateforme

- **Dialogues GTK3 de sélection de dossier (`SELECT_FOLDER`)** : par conception de GTK3, appuyer sur `Entrée` dans la barre d'adresse `Ctrl+L` confirme et ferme immédiatement la fenêtre. FolderHop active `folder_picker_auto_enter = true` par défaut ; décochez cette option dans les Paramètres pour vérifier le chemin avant de valider manuellement.
- **Compositeurs Wayland hors GNOME** : le pont Wayland natif cible GNOME Shell ; les autres compositeurs basculent automatiquement en mode XWayland / X11.
