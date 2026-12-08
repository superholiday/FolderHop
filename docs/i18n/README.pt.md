<div align="center">
  <img src="../../assets/logo.svg" width="80" alt="FolderHop Logo" />
  <h1>FolderHop</h1>
  <p><strong>Utilitário multiplataforma leve para salto rápido de caminho em diálogos e terminais</strong></p>
  <p>
    Inspirado no Listary · Rust nativo puro · Binário portátil único · Zero uso de memória GUI em repouso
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
    <strong>Português</strong> ·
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

**FolderHop** é um utilitário nativo leve focado no salto instantâneo de diretório dentro de **caixas de diálogo de arquivos** e **janelas de terminal**. Qualquer pasta aberta no gerenciador de arquivos pode ser **acessada imediatamente** com um atalho ou **sincronizada automaticamente** ao retornar ao diálogo.

## Principais recursos

### 1. Salto instantâneo por atalho (padrão Windows `Ctrl+G` · Linux `Alt+G`)
- **Diálogos Abrir / Salvar / Selecionar pasta**:
  - Lê automaticamente o diretório da janela do gerenciador de arquivos usada mais recentemente e navega até lá na hora.
  - **Preservação do nome ao salvar**: não apaga o nome digitado ou sugerido e mantém o foco no campo do nome do arquivo (inclusive em diálogos GTK3 no Linux, como Firefox e Chrome).
  - **Windows**: suporte nativo ao `IFileDialog` moderno e à árvore clássica `SHBrowseForFolder`.
  - **Linux**: compatível com GTK2/GTK3/GTK4 (`xdg-desktop-portal-gtk`), Qt, Kylin `peony-qt-filedialog`, UOS `dde-file-dialog` / `dde-select-dialog-x11`, etc.
- **`cd` rápido no terminal**:
  - **Windows**: identifica Windows Terminal, PowerShell / pwsh, CMD, Git Bash (`mintty`) e WSL, enviando o comando adequado (`Set-Location` / `cd /d` / `cd '/c/...'` / `cd '/mnt/c/...'`) via Unicode sem alterar a área de transferência.
  - **Linux**: identifica MATE, UKUI / Kylin, Deepin, GNOME, XFCE4 Terminal, Konsole, Alacritty, Kitty, WezTerm, QTerminal e restaura a área de transferência após colar.

### 2. Sincronização automática ao retornar ao diálogo (`click_to_switch`)
- Após navegar no gerenciador de arquivos, basta **voltar ao diálogo** para sincronizar o caminho automaticamente sem roubar o foco.
- **Modificador de exceção temporária (`Shift` por padrão)**: segure `Shift` (`Alt` / `Ctrl` / `None`) ao alternar janelas para pular a sincronização dessa vez.
- **Proteção contra acionamento acidental**: não dispara ao retornar da área de trabalho ou de um terminal.

### 3. Bandeja leve, Configurações gráficas e 20 idiomas
- **Zero memória de GUI em espera**: a janela de configurações só abre sob demanda em um subprocesso ao clicar duas vezes na bandeja ou em **Configurações...**.
  - **Windows 10/11 & Linux**: interface `egui` / `eframe` seguindo o tema claro/escuro do sistema.
  - **Versão dedicada Windows 7 SP1+**: interface Win32 pura com CRT estático — **sem dependências de GPU / DX12 / OpenGL / VC++ Redistributable** (~1,9 MB).
- **Controles completos**: gravação de atalho, sincronização automática, modificador de exceção, Enter automático em seletores de pasta GTK (Linux), inicialização com o sistema e 20 idiomas:
  - `zh-CN`, `zh-TW`, `en`, `ja`, `ko`, `fr`, `de`, `es`, `pt`, `it`, `ru`, `uk`, `pl`, `nl`, `tr`, `vi`, `th`, `id`, `ar`, `hi`

### 4. Suporte pronto a GNOME Wayland e logs por padrão
- **Detecção automática de sessão**: diferencia `X11` de `Wayland (GNOME)` ao iniciar.
- **Configuração automática no GNOME Wayland**: instala a extensão `folderhop@folderhop.dev` (GNOME 3.36–44 Legacy e GNOME 45+ ESM), sincroniza `gsettings` e solicita permissão única `/dev/uinput` via `pkexec`.
- **Log de diagnóstico padrão**: gera `folderhop.log` (máx. 2 MiB por sessão) no Windows e no Linux.

---

## Plataformas suportadas e verificadas

| Plataforma | Arquitetura / Sessão | Gerenciador de arquivos e Diálogos | Atalho padrão | Notas |
| :--- | :--- | :--- | :---: | :--- |
| **Windows 10 / 11** | `x86_64` | Explorador (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | Manifesto `requireAdministrator` integrado |
| **Windows 7 SP1+** | `x86_64` | Explorador (`CabinetWClass`) / Total Commander (`TTOTAL_CMD`) · `IFileDialog` / `SHBrowseForFolder` | `Ctrl+G` | UI Win32 pura + CRT estático, PE `Subsystem 6.1` |
| **Kylin V10** | `x86_64` / `aarch64` (X11) | UKUI `peony` · `mate-terminal` / GTK / Qt | `Alt+G` | Base `glibc 2.28`, resolução `inotify` + título |
| **UOS V20** | `x86_64` / `aarch64` (X11) | DDE `dde-file-manager` · `dde-file-dialog` / `dde-select-dialog-x11` | `Alt+G` | Base `glibc 2.28`, verificado em hardware real |
| **Ubuntu 20.04 / 22.04 / 24.04+** | `x86_64` (GNOME Wayland / X11) | Nautilus · `xdg-desktop-portal-gtk` · Firefox / Chrome | `Alt+G` | Adaptação automática ao GNOME 3.36–44 e 45+ (ESM) |
| **Xubuntu / XFCE** | `x86_64` (X11) | Thunar · `xfce4-terminal` · `xdg-desktop-portal-gtk` | `Alt+G` | Verificado em hardware real |

---

## Início rápido

### Windows
1. Execute `folderhop.exe` (no Windows 7, use o binário em `folderhop-win7-x86_64`).
2. Clique duas vezes no ícone da bandeja para configurar ou pressione **Ctrl+G** em diálogos e terminais.

### Linux (X11 / GNOME Wayland)
```bash
chmod +x ./folderhop
./folderhop
```
No **GNOME Wayland**, aprove o diálogo único `pkexec` para `/dev/uinput` e **faça logoff e login novamente uma vez** para o GNOME Shell carregar `folderhop@folderhop.dev`.

---

## Configuração (`config.toml`)

- **Windows**: `config.toml` ao lado de `folderhop.exe`
- **Linux**: `~/.config/folderhop/config.toml` (ou `$XDG_CONFIG_HOME/folderhop/config.toml`)

```toml
# Atalho global de salto (Ctrl / Alt / Shift / Win, ex. "Ctrl+G", "Alt+G")
hotkey = "Ctrl+G" # Padrão no Linux é "Alt+G"

# Sincronizar automaticamente o caminho ao voltar do Explorador para o diálogo
click_to_switch = true

# Segure esta tecla ao alternar para pular a sincronização automática ("Shift" / "Alt" / "Ctrl" / "None")
bypass_modifier = "Shift"

# Pressionar Enter automaticamente nos seletores de pasta GTK do Linux (padrão true; false para confirmar manualmente)
folder_picker_auto_enter = true

# Idioma da interface ("auto" segue o sistema, ou código como "pt", "en", "zh-CN")
language = "auto"
```

---

## Opções CLI e Logs

| Opção / Variável | Descrição |
| :--- | :--- |
| `--settings` | Abre a janela de Configurações diretamente |
| `--debug` / `--verbose` / `-v` | Exibe logs detalhados em tempo real em `stderr` |
| `FOLDERHOP_LOG=1` | Ativa logs em `stderr` via variável de ambiente |
| `--trigger` | (Linux GNOME Wayland) Dispara o salto no daemon ativo |
| `--setup-wayland` | (Linux GNOME Wayland) Instala a extensão e sincroniza `gsettings` manualmente |

**Caminho padrão do log**: Windows em `folderhop.log` ao lado de `folderhop.exe` (ou `%TEMP%\folderhop.log`, quebras `\r\n`); Linux em `~/.config/folderhop/folderhop.log`.

---

## Compilar a partir do código-fonte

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

### 3. Compilação nativa Linux
```bash
./scripts/build-linux.sh
```

### 4. Compilação cruzada Docker multiarquitetura no Windows (`glibc 2.28`)
```powershell
.\scripts\build-linux.ps1 -Arch all
.\scripts\build-linux.ps1 -Arch arm64
.\scripts\build-linux.ps1 -Arch amd64 -Fast
```

---

## Notas conhecidas de plataforma

- **Seletores de pasta GTK3 (`SELECT_FOLDER`)**: por design do GTK3, pressionar `Enter` na barra `Ctrl+L` confirma e fecha o diálogo imediatamente. O FolderHop usa `folder_picker_auto_enter = true` por padrão; desmarque essa opção nas Configurações para revisar antes de confirmar manualmente.
- **Compositores Wayland fora do GNOME**: a ponte nativa mira o GNOME Shell; outros compositores voltam automaticamente para XWayland / X11.
