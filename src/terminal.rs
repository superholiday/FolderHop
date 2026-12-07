use std::collections::HashMap;
use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, IsWindow};

use crate::config::HotkeySpec;
use crate::winutil::{
    get_class_name, get_process_exe_name, get_root_window, get_window_text, send_enter,
    send_unicode_text, wait_and_release_modifiers,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellKind {
    PowerShell,
    Cmd,
    GitBash,
    Wsl,
}

/// Returns true if `hwnd` (or its root window) is a supported terminal window.
pub fn is_terminal_window(hwnd: HWND) -> bool {
    let root = get_root_window(hwnd);
    if root.0.is_null() || !unsafe { IsWindow(root).as_bool() } {
        return false;
    }
    matches!(
        get_class_name(root).as_str(),
        "CASCADIA_HOSTING_WINDOW_CLASS" | "ConsoleWindowClass" | "mintty"
    )
}

/// Detects the active shell inside a supported terminal window.
pub fn detect_shell(hwnd: HWND) -> ShellKind {
    let root = get_root_window(hwnd);
    let class_name = get_class_name(root);
    let exe_name = get_process_exe_name(root).unwrap_or_default();
    let title = get_window_text(root);
    let child_shells = if class_name == "CASCADIA_HOSTING_WINDOW_CLASS" {
        collect_descendant_exes(root)
    } else {
        Vec::new()
    };

    detect_shell_from_hints(&class_name, &exe_name, &title, &child_shells)
}

/// Pure shell detection logic from window class, process exe, window title, and child processes.
pub fn detect_shell_from_hints(
    class_name: &str,
    exe_name: &str,
    title: &str,
    child_shells: &[String],
) -> ShellKind {
    let exe = exe_name.to_ascii_lowercase();
    let lower_title = title.to_lowercase();

    if class_name == "mintty" || exe == "mintty.exe" {
        return ShellKind::GitBash;
    }

    if class_name == "ConsoleWindowClass" {
        if let Some(kind) = classify_exe(&exe) {
            return kind;
        }
    }

    // Inspect window/tab title first (accurate for Windows Terminal tabs).
    if lower_title.contains("powershell")
        || lower_title.contains("pwsh")
        || lower_title.starts_with("ps ")
    {
        return ShellKind::PowerShell;
    }
    if is_localized_cmd_title(&lower_title) {
        return ShellKind::Cmd;
    }
    if lower_title.contains("mingw")
        || lower_title.contains("git bash")
        || lower_title.contains("msys")
    {
        return ShellKind::GitBash;
    }
    if lower_title.contains("wsl")
        || lower_title.contains("ubuntu")
        || lower_title.contains("debian")
        || lower_title.contains("kali")
        || lower_title.contains("alpine")
        || lower_title.contains("opensuse")
        || lower_title.contains("arch")
    {
        return ShellKind::Wsl;
    }

    // Titles like `user@host: ~` or `/c/Users/...` indicate Unix shells (Git Bash or WSL).
    let looks_unix_title = title.starts_with('/')
        || title.starts_with('~')
        || (title.contains('@') && title.contains(':'));
    if looks_unix_title {
        let has_bash = child_shells.iter().any(|s| s == "bash.exe" || s == "sh.exe");
        let has_wsl = child_shells.iter().any(|s| s == "wsl.exe");
        if has_bash && !has_wsl {
            return ShellKind::GitBash;
        }
        return ShellKind::Wsl;
    }

    // Fall back to child shell process inspection (helpful when WT tab title is custom).
    let mut found = None;
    for child in child_shells {
        if let Some(kind) = classify_exe(child) {
            if found.is_none() {
                found = Some(kind);
            } else if found != Some(kind) {
                // Multiple different shells running under Windows Terminal; default safely.
                found = None;
                break;
            }
        }
    }
    found.unwrap_or(ShellKind::PowerShell)
}

fn is_localized_cmd_title(lower_title: &str) -> bool {
    const CMD_TITLES: &[&str] = &[
        "command prompt",
        "cmd.exe",
        "命令提示符",
        "命令提示字元",
        "コマンド プロンプト",
        "명령 프롬프트",
        "invite de commandes",
        "eingabeaufforderung",
        "símbolo del sistema",
        "prompt de comando",
        "linha de comandos",
        "prompt dei comandi",
        "командная строка",
        "командний рядок",
        "wiersz polecenia",
        "opdrachtprompt",
        "komut istemi",
        "dấu nhắc lệnh",
        "พร้อมรับคำสั่ง",
        "prompt perintah",
        "موجه الأوامر",
        "कमांड प्रॉम्प्ट",
    ];
    lower_title == "cmd" || CMD_TITLES.iter().any(|t| lower_title.contains(t))
}

fn classify_exe(exe_lower: &str) -> Option<ShellKind> {
    match exe_lower {
        "pwsh.exe" | "powershell.exe" => Some(ShellKind::PowerShell),
        "cmd.exe" => Some(ShellKind::Cmd),
        "wsl.exe" | "ubuntu.exe" | "ubuntu2004.exe" | "ubuntu2204.exe" | "ubuntu2404.exe"
        | "debian.exe" | "kali.exe" | "opensuse.exe" | "sles.exe" => Some(ShellKind::Wsl),
        "bash.exe" | "sh.exe" | "zsh.exe" | "mintty.exe" => Some(ShellKind::GitBash),
        _ => None,
    }
}

fn collect_descendant_exes(hwnd: HWND) -> Vec<String> {
    let mut root_pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut root_pid)) };
    if root_pid == 0 {
        return Vec::new();
    }

    let Ok(snap) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
        return Vec::new();
    };

    let mut children_map: HashMap<u32, Vec<(u32, String)>> = HashMap::new();
    let mut entry = PROCESSENTRY32W {
        dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };

    unsafe {
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]).to_ascii_lowercase();
                children_map
                    .entry(entry.th32ParentProcessID)
                    .or_default()
                    .push((entry.th32ProcessID, name));

                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    let mut result = Vec::new();
    let mut stack = vec![root_pid];
    let mut visited = 0usize;
    while let Some(pid) = stack.pop() {
        visited += 1;
        if visited > 128 {
            break;
        }
        if let Some(children) = children_map.get(&pid) {
            for (child_pid, name) in children {
                result.push(name.clone());
                stack.push(*child_pid);
            }
        }
    }
    result
}

/// Formats the `cd` / `Set-Location` command appropriate for `shell` and `path`.
pub fn build_cd_command(shell: ShellKind, path: &Path) -> String {
    let raw = path.to_string_lossy();
    match shell {
        ShellKind::PowerShell => {
            let escaped = raw.replace('\'', "''");
            format!("Set-Location -LiteralPath '{escaped}'")
        }
        ShellKind::Cmd => {
            let sanitized = raw.replace('"', "");
            format!("cd /d \"{sanitized}\"")
        }
        ShellKind::GitBash => {
            let unix = to_git_bash_path(&raw);
            let escaped = escape_posix_single_quotes(&unix);
            format!("cd '{escaped}'")
        }
        ShellKind::Wsl => {
            let unix = to_wsl_path(&raw);
            let escaped = escape_posix_single_quotes(&unix);
            format!("cd '{escaped}'")
        }
    }
}

fn escape_posix_single_quotes(s: &str) -> String {
    s.replace('\'', "'\\''")
}

fn to_git_bash_path(win_path: &str) -> String {
    let bytes = win_path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = win_path[2..].replace('\\', "/");
        if rest.is_empty() || rest == "/" {
            format!("/{drive}")
        } else if rest.starts_with('/') {
            format!("/{drive}{rest}")
        } else {
            format!("/{drive}/{rest}")
        }
    } else {
        win_path.replace('\\', "/")
    }
}

fn to_wsl_path(win_path: &str) -> String {
    // Handle \\wsl.localhost\<Distro>\... or \\wsl$\<Distro>\...
    for prefix in [r"\\wsl.localhost\", r"\\wsl$\"] {
        if let Some(rest) = strip_prefix_ascii_ci(win_path, prefix) {
            let mut parts = rest.splitn(2, '\\');
            let _distro = parts.next();
            let inner = parts.next().unwrap_or("");
            let unix = inner.replace('\\', "/");
            if unix.is_empty() {
                return "/".to_string();
            }
            return format!("/{unix}");
        }
    }

    let bytes = win_path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        let drive = (bytes[0] as char).to_ascii_lowercase();
        let rest = win_path[2..].replace('\\', "/");
        if rest.is_empty() || rest == "/" {
            format!("/mnt/{drive}")
        } else if rest.starts_with('/') {
            format!("/mnt/{drive}{rest}")
        } else {
            format!("/mnt/{drive}/{rest}")
        }
    } else {
        win_path.replace('\\', "/")
    }
}

fn strip_prefix_ascii_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

/// Types the `cd` command into the target terminal window and presses Enter.
pub fn switch_terminal_path(hwnd: HWND, target_dir: &Path, hotkey: &HotkeySpec) -> bool {
    let root = get_root_window(hwnd);
    if !is_terminal_window(root) {
        return false;
    }

    let shell = detect_shell(root);
    let cmd = build_cd_command(shell, target_dir);

    wait_and_release_modifiers(hotkey, 250);

    // Abort if user switched away from this terminal while releasing keys.
    let fg_root = get_root_window(unsafe { GetForegroundWindow() });
    if fg_root != root {
        return false;
    }

    send_unicode_text(&cmd);
    send_enter();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_detection_rules() {
        assert_eq!(
            detect_shell_from_hints("mintty", "mintty.exe", "/c/Users", &[]),
            ShellKind::GitBash
        );
        assert_eq!(
            detect_shell_from_hints("ConsoleWindowClass", "cmd.exe", "Administrator: cmd", &[]),
            ShellKind::Cmd
        );
        assert_eq!(
            detect_shell_from_hints("ConsoleWindowClass", "powershell.exe", "Windows PowerShell", &[]),
            ShellKind::PowerShell
        );
        assert_eq!(
            detect_shell_from_hints(
                "CASCADIA_HOSTING_WINDOW_CLASS",
                "windowsterminal.exe",
                "Ubuntu-22.04",
                &[]
            ),
            ShellKind::Wsl
        );
        assert_eq!(
            detect_shell_from_hints(
                "CASCADIA_HOSTING_WINDOW_CLASS",
                "windowsterminal.exe",
                "MINGW64:/d/work",
                &[]
            ),
            ShellKind::GitBash
        );
        assert_eq!(
            detect_shell_from_hints(
                "CASCADIA_HOSTING_WINDOW_CLASS",
                "windowsterminal.exe",
                "Command Prompt",
                &[]
            ),
            ShellKind::Cmd
        );
        assert_eq!(
            detect_shell_from_hints(
                "CASCADIA_HOSTING_WINDOW_CLASS",
                "windowsterminal.exe",
                "user@laptop: ~/repo",
                &["openconsole.exe".into(), "bash.exe".into()],
            ),
            ShellKind::GitBash
        );
        assert_eq!(
            detect_shell_from_hints(
                "CASCADIA_HOSTING_WINDOW_CLASS",
                "windowsterminal.exe",
                "Custom Title",
                &["openconsole.exe".into(), "pwsh.exe".into()],
            ),
            ShellKind::PowerShell
        );
    }

    #[test]
    fn cd_command_formatting() {
        let win_dir = Path::new(r"D:\My Work\it's a folder");
        assert_eq!(
            build_cd_command(ShellKind::PowerShell, win_dir),
            "Set-Location -LiteralPath 'D:\\My Work\\it''s a folder'"
        );
        assert_eq!(
            build_cd_command(ShellKind::Cmd, win_dir),
            "cd /d \"D:\\My Work\\it's a folder\""
        );
        assert_eq!(
            build_cd_command(ShellKind::GitBash, win_dir),
            "cd '/d/My Work/it'\\''s a folder'"
        );
        assert_eq!(
            build_cd_command(ShellKind::Wsl, win_dir),
            "cd '/mnt/d/My Work/it'\\''s a folder'"
        );

        let wsl_unc = Path::new(r"\\wsl.localhost\Ubuntu-22.04\home\alice\projects");
        assert_eq!(
            build_cd_command(ShellKind::Wsl, wsl_unc),
            "cd '/home/alice/projects'"
        );
        let wsl_root = Path::new(r"\\wsl$\Debian");
        assert_eq!(build_cd_command(ShellKind::Wsl, wsl_root), "cd '/'");
    }

    #[test]
    fn localized_cmd_titles_detected() {
        for title in [
            "命令提示符",
            "命令提示字元",
            "コマンド プロンプト",
            "명령 프롬프트",
            "Invite de commandes",
            "Eingabeaufforderung",
            "Símbolo del sistema",
            "Prompt de Comando",
            "Командная строка",
            "Командний рядок",
            "موجه الأوامر",
            "कमांड प्रॉम्प्ट",
        ] {
            assert_eq!(
                detect_shell_from_hints(
                    "CASCADIA_HOSTING_WINDOW_CLASS",
                    "windowsterminal.exe",
                    title,
                    &[]
                ),
                ShellKind::Cmd,
                "Failed for localized CMD title: {title}"
            );
        }
    }
}
