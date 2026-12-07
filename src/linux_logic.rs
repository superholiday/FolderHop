use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::config::HotkeySpec;

/// Supported Linux desktop file managers (prioritizing Kylin Peony & UOS dde-file-manager).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileManagerKind {
    Peony,
    DdeFileManager,
    Nautilus,
    Dolphin,
    Thunar,
    Nemo,
    Pcmanfm,
    Caja,
}

/// Identifies whether an X11 `WM_CLASS` (instance, class) belongs to a supported file manager.
pub fn classify_file_manager(instance: &str, class: &str) -> Option<FileManagerKind> {
    let inst = instance.trim().to_ascii_lowercase();
    let cls = class.trim().to_ascii_lowercase();
    for token in [inst.as_str(), cls.as_str()] {
        if token.is_empty() {
            continue;
        }
        match token {
            "peony" | "peony-qt" | "ukui-peony" | "peony-qt-desktop" => {
                return Some(FileManagerKind::Peony)
            }
            "dde-file-manager" | "org.deepin.dde-file-manager" | "deepin-file-manager" => {
                return Some(FileManagerKind::DdeFileManager);
            }
            "nautilus" | "org.gnome.nautilus" => return Some(FileManagerKind::Nautilus),
            "dolphin" | "org.kde.dolphin" => return Some(FileManagerKind::Dolphin),
            "thunar" => return Some(FileManagerKind::Thunar),
            "nemo" => return Some(FileManagerKind::Nemo),
            "pcmanfm" | "pcmanfm-qt" => return Some(FileManagerKind::Pcmanfm),
            "caja" => return Some(FileManagerKind::Caja),
            _ => {}
        }
    }
    None
}

/// Returns true if an X11 `WM_CLASS` belongs to a Linux terminal emulator (including Kylin & UOS).
pub fn is_linux_terminal_class(instance: &str, class: &str) -> bool {
    let inst = instance.trim().to_ascii_lowercase();
    let cls = class.trim().to_ascii_lowercase();
    const TERMINALS: &[&str] = &[
        "deepin-terminal",
        "mate-terminal",
        "mate-terminal.real",
        "ukui-terminal",
        "kylin-terminal",
        "qterminal",
        "x-terminal-emulator",
        "gnome-terminal",
        "gnome-terminal-server",
        "konsole",
        "xfce4-terminal",
        "lxterminal",
        "terminator",
        "tilix",
        "alacritty",
        "kitty",
        "wezterm",
        "org.wezfurlong.wezterm",
        "xterm",
        "uxterm",
        "urxvt",
        "rxvt",
        "st",
        "st-256color",
        "foot",
        "sakura",
        "guake",
        "yakuake",
        "tabby",
        "hyper",
    ];
    if TERMINALS.iter().any(|&t| inst == t || cls == t) {
        return true;
    }

    const TERMINAL_PREFIXES: &[&str] = &[
        "mate-terminal",
        "gnome-terminal",
        "ukui-terminal",
        "deepin-terminal",
        "kylin-terminal",
    ];
    TERMINAL_PREFIXES
        .iter()
        .any(|p| inst.starts_with(p) || cls.starts_with(p))
}

/// Returns true if an X11 window is likely a file Open / Save / Folder-Picker dialog
/// (supports GTK, Qt, Kylin Peony / UKUI portal, UOS dde-file-manager / DDE portal, WPS, browsers).
pub fn is_linux_file_dialog(
    instance: &str,
    class: &str,
    role: &str,
    title: &str,
    is_dialog_type: bool,
    has_transient_parent: bool,
) -> bool {
    let inst = instance.trim().to_ascii_lowercase();
    let cls = class.trim().to_ascii_lowercase();
    let lower_role = role.trim().to_ascii_lowercase();
    let lower_title = title.trim().to_lowercase();

    if lower_role.contains("filechooser")
        || lower_role.contains("filedialog")
        || lower_role.contains("file-chooser")
        || lower_role.contains("file-dialog")
    {
        return true;
    }

    if inst.contains("xdg-desktop-portal")
        || cls.contains("xdg-desktop-portal")
        || inst.starts_with("dde-file-dialog")
        || cls.starts_with("dde-file-dialog")
        || inst.starts_with("dde-select-dialog")
        || cls.starts_with("dde-select-dialog")
        || inst.contains("dde-file-dialog")
        || cls.contains("dde-file-dialog")
        || inst.contains("dde-select-dialog")
        || cls.contains("dde-select-dialog")
        || matches!(
            inst.as_str(),
            "peony-qt-filedialog"
                | "ukui-file-dialog"
                | "ky-file-dialog"
                | "kdialog"
                | "zenity"
                | "yad"
        )
        || matches!(
            cls.as_str(),
            "peony-qt-filedialog"
                | "ukui-file-dialog"
                | "ky-file-dialog"
                | "kdialog"
                | "zenity"
                | "yad"
        )
    {
        return true;
    }

    let is_dialog_ish = is_dialog_type || has_transient_parent;

    // UOS dde-file-manager / Kylin Peony acting as an embedded/portal file dialog.
    if is_dialog_ish
        && matches!(
            inst.as_str(),
            "dde-file-manager" | "peony" | "peony-qt"
        )
    {
        return true;
    }
    if is_dialog_ish
        && matches!(
            cls.as_str(),
            "dde-file-manager" | "peony" | "peony-qt"
        )
    {
        return true;
    }

    if !is_dialog_ish {
        return false;
    }

    const EXCLUDE_KEYWORDS: &[&str] = &[
        "save changes",
        "do you want to save",
        "discard changes",
        "保存更改",
        "是否保存",
        "确认保存",
        "删除",
        "delete",
        "overwrite",
        "覆盖",
        "已存在",
        "already exists",
    ];
    if EXCLUDE_KEYWORDS.iter().any(|kw| lower_title.contains(kw)) {
        return false;
    }

    if lower_title == "open"
        || lower_title.starts_with("open ")
        || lower_title == "save"
        || lower_title.starts_with("save ")
    {
        return true;
    }

    const DIALOG_KEYWORDS: &[&str] = &[
        "open file",
        "open folder",
        "open directory",
        "open workspace",
        "save file",
        "save as",
        "select file",
        "select folder",
        "select directory",
        "select workspace",
        "choose file",
        "choose folder",
        "choose directory",
        "choose workspace",
        "add folder",
        "upload file",
        "choose",
        "select",
        "browse",
        "upload",
        "export",
        "import",
        "location",
        "打开文件",
        "打开文件夹",
        "打开目录",
        "打开工作区",
        "打开",
        "保存文件",
        "另存为",
        "另存",
        "保存",
        "保存位置",
        "下载位置",
        "选择位置",
        "位置",
        "选择文件",
        "选择文件夹",
        "选择目录",
        "选择工作区",
        "选择路径",
        "添加文件夹",
        "目标文件夹",
        "目标目录",
        "所有文件",
        "选取文件",
        "选取文件夹",
        "文件选择",
        "目录选择",
        "导出",
        "导入",
        "上传",
        "浏览",
        "開啟檔案",
        "開啟資料夾",
        "儲存檔案",
        "另存新檔",
        "選擇檔案",
        "選擇資料夾",
        "ファイルを開く",
        "名前を付けて保存",
        "フォルダーの選択",
        "열기",
        "다른 이름으로 저장",
        "폴더 선택",
    ];

    DIALOG_KEYWORDS.iter().any(|kw| lower_title.contains(kw))
}

/// Returns `true` when the dialog appears to be a GTK folder-picker (`GTK_FILE_CHOOSER_ACTION_SELECT_FOLDER`),
/// where sending `Enter` after pasting a directory path into `Ctrl+L` can prematurely accept and close
/// the dialog instead of navigating. Excludes native DDE / Qt / Peony dialogs where `Enter` safely navigates.
pub fn is_gtk_folder_picker_dialog(
    instance: &str,
    class: &str,
    _role: &str,
    title: &str,
) -> bool {
    let inst = instance.trim().to_ascii_lowercase();
    let cls = class.trim().to_ascii_lowercase();

    // Non-GTK native dialogs navigate safely on Enter without auto-closing.
    if inst.contains("dde-file-dialog")
        || cls.contains("dde-file-dialog")
        || inst.contains("dde-select-dialog")
        || cls.contains("dde-select-dialog")
        || matches!(
            inst.as_str(),
            "peony-qt-filedialog" | "ukui-file-dialog" | "ky-file-dialog" | "kdialog"
        )
        || matches!(
            cls.as_str(),
            "peony-qt-filedialog" | "ukui-file-dialog" | "ky-file-dialog" | "kdialog"
        )
    {
        return false;
    }

    let lower_title = title.trim().to_lowercase();
    const FOLDER_PICKER_KEYWORDS: &[&str] = &[
        "open folder",
        "open directory",
        "open workspace",
        "select folder",
        "select directory",
        "select workspace",
        "choose folder",
        "choose directory",
        "choose workspace",
        "add folder",
        "pick folder",
        "打开文件夹",
        "打开目录",
        "打开工作区",
        "选择文件夹",
        "选择目录",
        "选择工作区",
        "选取文件夹",
        "选取目录",
        "添加文件夹",
        "下载位置",
        "保存位置",
        "选择位置",
        "開啟資料夾",
        "選擇資料夾",
        "フォルダーの選択",
        "フォルダを選択",
        "폴더 선택",
    ];
    FOLDER_PICKER_KEYWORDS
        .iter()
        .any(|kw| lower_title.contains(kw))
}

fn join_posix(base: &Path, rel: &str) -> PathBuf {
    let b = base.to_string_lossy();
    let b_trimmed = b.trim_end_matches('/');
    let r_trimmed = rel.trim_start_matches('/');
    if r_trimmed.is_empty() {
        PathBuf::from(if b_trimmed.is_empty() { "/" } else { b_trimmed })
    } else if b_trimmed.is_empty() {
        PathBuf::from(format!("/{r_trimmed}"))
    } else {
        PathBuf::from(format!("{b_trimmed}/{r_trimmed}"))
    }
}

/// Parses `~/.config/user-dirs.dirs` into a map of XDG directory keys (`"DESKTOP"`, etc.) to paths.
pub fn parse_xdg_user_dirs(content: &str, home_dir: &Path) -> HashMap<String, PathBuf> {
    let mut map = HashMap::new();
    let home_str = home_dir.to_string_lossy();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((lhs, rhs)) = trimmed.split_once('=') else {
            continue;
        };
        let key = lhs.trim();
        if !key.starts_with("XDG_") || !key.ends_with("_DIR") {
            continue;
        }
        let short_key = &key[4..key.len() - 4];
        let val = rhs.trim().trim_matches('"').trim_matches('\'');
        let expanded = if let Some(rest) = val.strip_prefix("$HOME") {
            join_posix(home_dir, rest)
        } else if let Some(rest) = val.strip_prefix("~/") {
            join_posix(home_dir, rest)
        } else if val == "~" {
            home_dir.to_path_buf()
        } else if val.starts_with('/') {
            PathBuf::from(val)
        } else {
            PathBuf::from(val.replace("$HOME", &home_str))
        };
        map.insert(short_key.to_string(), expanded);
    }
    map
}

fn strip_fm_title_suffix(title: &str) -> &str {
    let mut cleaned = title.trim();
    for suffix in [
        " - 文件管理器",
        " — 文件管理器",
        " - 深度文件管理器",
        " - Peony",
        " - 牡丹",
        " - 文件",
        " — Dolphin",
        " - Dolphin",
        " - Thunar",
        " - Nautilus",
        " - Nemo",
        " - Caja",
    ] {
        if let Some(stripped) = cleaned.strip_suffix(suffix) {
            cleaned = stripped.trim();
            break;
        }
    }
    cleaned
}

/// Extracts a folder basename hint from a Linux file manager window title (e.g. `"my_project - 文件管理器"` -> `Some("my_project")`),
/// returning `None` if empty or already an explicit path (`/` or `~`).
pub fn extract_basename_hint_from_title(title: &str) -> Option<String> {
    let cleaned = strip_fm_title_suffix(title);
    if cleaned.is_empty() {
        return None;
    }
    let mut candidate = cleaned;
    for sep in [" — ", " - "] {
        if let Some(left) = candidate.split(sep).next() {
            candidate = left.trim();
            break;
        }
    }
    if candidate.is_empty() || candidate.starts_with('/') || candidate.starts_with('~') {
        return None;
    }
    Some(candidate.to_string())
}

/// Parses watched `(sdev, ino)` pairs from Linux `/proc/<pid>/fdinfo/*` inotify lines.
pub fn parse_inotify_watches(fdinfo_content: &str) -> Vec<(u64, u64)> {
    let mut watches = Vec::new();
    for line in fdinfo_content.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("inotify ") {
            continue;
        }
        let mut ino = 0u64;
        let mut sdev = 0u64;
        for token in trimmed.split_whitespace() {
            if let Some(hex) = token.strip_prefix("ino:") {
                if let Ok(val) = u64::from_str_radix(hex.trim(), 16) {
                    ino = val;
                }
            } else if let Some(hex) = token.strip_prefix("sdev:") {
                if let Ok(val) = u64::from_str_radix(hex.trim(), 16) {
                    sdev = val;
                }
            }
        }
        if ino != 0 {
            let pair = (sdev, ino);
            if !watches.contains(&pair) {
                watches.push(pair);
            }
        }
    }
    watches
}

/// Converts a Unix `stat::st_dev` (`MetadataExt::dev()`) into Linux kernel `new_encode_dev` (`sdev`) encoding.
pub const fn unix_dev_to_kdev(dev: u64) -> u64 {
    let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
    let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
    (major << 20) | minor
}

fn unescape_mount_field(raw: &str) -> String {
    raw.replace("\\040", " ").replace("\\011", "\t")
}

/// Parses `/proc/mounts` into candidate user-visible mount point paths, filtering virtual/system filesystems.
pub fn parse_proc_mounts(content: &str) -> Vec<PathBuf> {
    const IGNORED_FS: &[&str] = &[
        "proc",
        "sysfs",
        "devtmpfs",
        "devpts",
        "tmpfs",
        "cgroup",
        "cgroup2",
        "pstore",
        "securityfs",
        "debugfs",
        "tracefs",
        "configfs",
        "fusectl",
        "mqueue",
        "hugetlbfs",
        "autofs",
        "squashfs",
        "overlay",
        "rpc_pipefs",
        "binfmt_misc",
        "efivarfs",
        "gvfsd-fuse",
        "portal",
    ];
    const IGNORED_PREFIXES: &[&str] = &[
        "/boot", "/proc", "/sys", "/dev", "/run", "/snap", "/var", "/usr", "/etc", "/efi",
    ];

    let mut mounts = Vec::new();
    for line in content.lines() {
        let mut fields = line.split_whitespace();
        let Some(_dev) = fields.next() else {
            continue;
        };
        let Some(mp_raw) = fields.next() else {
            continue;
        };
        let Some(fstype) = fields.next() else {
            continue;
        };

        if IGNORED_FS.contains(&fstype) {
            continue;
        }
        let mp = unescape_mount_field(mp_raw);
        if mp == "/" {
            continue;
        }
        if IGNORED_PREFIXES
            .iter()
            .any(|p| mp == *p || mp.starts_with(&format!("{p}/")))
        {
            continue;
        }
        let pb = PathBuf::from(mp);
        if !mounts.contains(&pb) {
            mounts.push(pb);
        }
    }
    mounts
}

/// Extracts candidate directory paths from a Linux file manager window title
/// (ordered from most specific to fallback split).
pub fn extract_path_candidates_from_title(
    title: &str,
    home_dir: &Path,
    user_dirs: &HashMap<String, PathBuf>,
) -> Vec<PathBuf> {
    let mut raw_parts = Vec::new();
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    // Strip known file-manager application suffixes first.
    let cleaned = strip_fm_title_suffix(trimmed);

    raw_parts.push(cleaned);
    for sep in [" — ", " - "] {
        if let Some(left) = cleaned.split(sep).next() {
            let l = left.trim();
            if !l.is_empty() && l != cleaned {
                raw_parts.push(l);
            }
        }
    }

    let mut out = Vec::new();
    for cand in raw_parts {
        if let Some(p) = resolve_title_token(cand, home_dir, user_dirs) {
            if !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Extracts the primary directory path from a Linux file manager window title.
pub fn extract_path_from_title(
    title: &str,
    home_dir: &Path,
    user_dirs: &HashMap<String, PathBuf>,
) -> Option<PathBuf> {
    extract_path_candidates_from_title(title, home_dir, user_dirs)
        .into_iter()
        .next()
}

fn resolve_title_token(
    cand: &str,
    home_dir: &Path,
    user_dirs: &HashMap<String, PathBuf>,
) -> Option<PathBuf> {
    if cand.starts_with('/') {
        return Some(PathBuf::from(cand));
    }
    if cand == "~" {
        return Some(home_dir.to_path_buf());
    }
    if let Some(rest) = cand.strip_prefix("~/") {
        return Some(join_posix(home_dir, rest));
    }

    let lower = cand.to_lowercase();
    if lower == "数据盘" {
        return Some(PathBuf::from("/data"));
    }
    if matches!(lower.as_str(), "计算机" | "computer" | "文件系统" | "file system") {
        return Some(PathBuf::from("/"));
    }
    if matches!(
        lower.as_str(),
        "home" | "主目录" | "個人資料夾" | "个人文件夹" | "个人" | "home folder" | "ホーム" | "홈"
    ) {
        return Some(home_dir.to_path_buf());
    }

    let xdg_key = match lower.as_str() {
        "desktop" | "桌面" | "デスクトップ" | "바탕 화면" => Some("DESKTOP"),
        "documents" | "文档" | "文件" | "ドキュメント" | "문서" => Some("DOCUMENTS"),
        "downloads" | "下载" | "下載" | "ダウンロード" | "다운로드" => Some("DOWNLOAD"),
        "pictures" | "图片" | "圖片" | "ピクチャ" | "사진" => Some("PICTURES"),
        "music" | "音乐" | "音樂" | "ミュージック" | "음악" => Some("MUSIC"),
        "videos" | "视频" | "影片" | "ビデオ" | "비디오" => Some("VIDEOS"),
        _ => None,
    };
    if let Some(key) = xdg_key {
        if let Some(p) = user_dirs.get(key) {
            return Some(p.clone());
        }
        let fallback = match key {
            "DESKTOP" => "Desktop",
            "DOCUMENTS" => "Documents",
            "DOWNLOAD" => "Downloads",
            "PICTURES" => "Pictures",
            "MUSIC" => "Music",
            "VIDEOS" => "Videos",
            _ => "",
        };
        if !fallback.is_empty() {
            return Some(join_posix(home_dir, fallback));
        }
    }

    None
}

/// Formats a POSIX shell `cd` command with single-quote escaping.
pub fn build_posix_cd_command(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let escaped = raw.replace('\'', "'\\''");
    format!("cd '{escaped}'")
}

/// Formats a directory path for Linux file dialog location entry (`Ctrl+L -> Ctrl+V -> Return`),
/// ensuring a trailing `/` so GTK3 `GtkFileChooserEntry` navigates into the folder instead of
/// leaving the entry in filename/autocomplete state.
pub fn format_dialog_path(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if raw.is_empty() {
        return "/".to_string();
    }
    if raw.ends_with('/') {
        raw.into_owned()
    } else {
        format!("{raw}/")
    }
}

/// Maps a `HotkeySpec.vk` code (`0x41..=0x5A`, `0x30..=0x39`, `F1..F24`, etc.) to an X11 KeySym.
pub const fn vk_to_x11_keysym(vk: u32) -> Option<u32> {
    match vk {
        // A-Z -> lowercase X11 keysym 'a'..'z' (0x0061..=0x007A)
        0x41..=0x5A => Some(vk + 0x20),
        // 0-9 -> '0'..'9' (0x0030..=0x0039)
        0x30..=0x39 => Some(vk),
        // F1..F24 -> XK_F1..XK_F24 (0xFFBE..=0xFFD5)
        0x70..=0x87 => Some(0xFFBE + (vk - 0x70)),
        0x20 => Some(0x0020), // Space
        0x09 => Some(0xFF09), // Tab
        0x0D => Some(0xFF0D), // Return
        0x1B => Some(0xFF1B), // Escape
        0xC0 => Some(0x0060), // grave / backtick
        _ => None,
    }
}

/// Detected Linux graphical session backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxSessionMode {
    X11,
    WaylandGnome,
    WaylandUnsupported,
}

/// Detects whether to run on X11, GNOME Wayland, or another unsupported Wayland compositor.
pub fn detect_linux_session_mode(
    xdg_session_type: &str,
    wayland_display: &str,
    xdg_current_desktop: &str,
) -> LinuxSessionMode {
    let sess = xdg_session_type.trim();
    let is_wayland = sess.eq_ignore_ascii_case("wayland")
        || (!wayland_display.trim().is_empty() && !sess.eq_ignore_ascii_case("x11"));
    if !is_wayland {
        return LinuxSessionMode::X11;
    }
    if xdg_current_desktop.to_ascii_lowercase().contains("gnome") {
        LinuxSessionMode::WaylandGnome
    } else {
        LinuxSessionMode::WaylandUnsupported
    }
}

/// Extracts the major GNOME Shell version from `gnome-shell --version` output (e.g., `"GNOME Shell 3.36.9"` -> `Some(3)`).
pub fn parse_gnome_shell_major(version_output: &str) -> Option<u32> {
    for token in version_output.split_whitespace() {
        let first = token.trim().split('.').next()?;
        if !first.is_empty() && first.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(v) = first.parse::<u32>() {
                return Some(v);
            }
        }
    }
    None
}

/// Formats a `HotkeySpec` into a GTK/GNOME `gsettings` accelerator string (e.g. `"<Alt>g"`, `"<Control><Shift>F5"`).
pub fn format_gnome_accel(spec: &HotkeySpec) -> Option<String> {
    let key_part = match spec.vk {
        0x41..=0x5A => {
            let ch = (spec.vk as u8 as char).to_ascii_lowercase();
            ch.to_string()
        }
        0x30..=0x39 => {
            let ch = spec.vk as u8 as char;
            ch.to_string()
        }
        0x70..=0x87 => format!("F{}", spec.vk - 0x70 + 1),
        0x20 => "space".to_string(),
        0x09 => "Tab".to_string(),
        0x0D => "Return".to_string(),
        0x1B => "Escape".to_string(),
        0xC0 => "grave".to_string(),
        _ => return None,
    };

    let mut out = String::new();
    if spec.ctrl {
        out.push_str("<Control>");
    }
    if spec.alt {
        out.push_str("<Alt>");
    }
    if spec.shift {
        out.push_str("<Shift>");
    }
    if spec.win {
        out.push_str("<Super>");
    }
    out.push_str(&key_part);
    Some(out)
}

/// Formats a plain string as a quoted GVariant string literal for `gsettings set`
/// (escaping backslashes and single quotes).
pub fn format_gvariant_string(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('\'', "\\'");
    format!("'{escaped}'")
}

pub const CLIPBOARD_PROBE_SENTINEL: &str = "__FOLDERHOP_CLIPBOARD_PROBE__";

/// Returns `true` if `text` captured from a file dialog entry looks like a plain Save filename
/// (e.g. `"百度一下.html"` or `"report.pdf"`) rather than an already-entered path, probe sentinel,
/// or empty string.
pub fn is_plain_save_filename(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty()
        || trimmed == CLIPBOARD_PROBE_SENTINEL
        || trimmed.len() > 255
        || trimmed.starts_with('/')
        || trimmed.starts_with('~')
        || trimmed.starts_with("file://")
        || trimmed.contains('/')
        || trimmed.contains('\n')
        || trimmed.contains('\r')
    {
        return false;
    }
    true
}

/// Ensures `slot_path` is included in a `gsettings` GVariant string array (e.g. `"@as []"` or `"['...']"`).
pub fn add_gnome_custom_keybinding_path(current_gsettings_list: &str, slot_path: &str) -> String {
    let trimmed = current_gsettings_list.trim();
    let mut entries: Vec<String> = Vec::new();
    let inner = trimmed
        .strip_prefix("@as")
        .unwrap_or(trimmed)
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']');

    for raw in inner.split(',') {
        let item = raw.trim().trim_matches('\'').trim_matches('"').trim();
        if !item.is_empty() && !entries.iter().any(|e| e == item) {
            entries.push(item.to_string());
        }
    }
    if !entries.iter().any(|e| e == slot_path) {
        entries.push(slot_path.to_string());
    }

    let quoted: Vec<String> = entries.into_iter().map(|e| format!("'{e}'")).collect();
    format!("[{}]", quoted.join(", "))
}

/// Window metadata reported by the FolderHop GNOME Shell bridge extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeWindowInfo {
    pub id: u64,
    pub instance: String,
    pub class: String,
    pub title: String,
    pub pid: Option<u32>,
    pub is_dialog: bool,
    pub is_desktop: bool,
    pub is_dock: bool,
    pub transient_for_id: Option<u64>,
}

fn parse_bool_flag(raw: &str) -> bool {
    matches!(raw.trim(), "1" | "true" | "TRUE")
}

/// Parses a single `\x1f`-delimited 9-field record emitted by the GNOME bridge extension.
pub fn parse_gnome_window_line(line: &str) -> Option<GnomeWindowInfo> {
    let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
    if trimmed.is_empty() {
        return None;
    }
    let fields: Vec<&str> = trimmed.split('\x1f').collect();
    if fields.len() < 9 {
        return None;
    }
    let id = fields[0].trim().parse::<u64>().ok()?;
    let pid = fields[4].trim().parse::<u32>().ok().filter(|&p| p != 0);
    let transient_for_id = fields[8].trim().parse::<u64>().ok().filter(|&t| t != 0);

    Some(GnomeWindowInfo {
        id,
        instance: fields[1].to_string(),
        class: fields[2].to_string(),
        title: fields[3].to_string(),
        pid,
        is_dialog: parse_bool_flag(fields[5]),
        is_desktop: parse_bool_flag(fields[6]),
        is_dock: parse_bool_flag(fields[7]),
        transient_for_id,
    })
}

/// Parses newline-delimited `ListWindowsStacking` output from the GNOME bridge extension.
pub fn parse_gnome_window_list(payload: &str) -> Vec<GnomeWindowInfo> {
    payload
        .lines()
        .filter_map(parse_gnome_window_line)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_kylin_and_uos_file_managers() {
        assert_eq!(
            classify_file_manager("peony", "Peony"),
            Some(FileManagerKind::Peony)
        );
        assert_eq!(
            classify_file_manager("dde-file-manager", "dde-file-manager"),
            Some(FileManagerKind::DdeFileManager)
        );
        assert_eq!(
            classify_file_manager("org.gnome.Nautilus", "Org.gnome.Nautilus"),
            Some(FileManagerKind::Nautilus)
        );
        assert_eq!(classify_file_manager("firefox", "Navigator"), None);
    }

    #[test]
    fn identifies_kylin_and_uos_terminals() {
        assert!(is_linux_terminal_class("deepin-terminal", "deepin-terminal"));
        assert!(is_linux_terminal_class("mate-terminal", "Mate-terminal"));
        assert!(is_linux_terminal_class("ukui-terminal", "ukui-terminal"));
        assert!(is_linux_terminal_class("qterminal", "qterminal"));
        assert!(!is_linux_terminal_class("peony", "peony"));
    }

    #[test]
    fn detects_linux_file_dialogs() {
        assert!(is_linux_file_dialog(
            "xdg-desktop-portal-ukui",
            "xdg-desktop-portal-ukui",
            "",
            "",
            false,
            false
        ));
        assert!(is_linux_file_dialog(
            "dde-file-manager",
            "dde-file-manager",
            "",
            "打开",
            true,
            false
        ));
        assert!(!is_linux_file_dialog(
            "dde-file-manager",
            "dde-file-manager",
            "",
            "主目录",
            false,
            false
        ));
        assert!(is_linux_file_dialog(
            "chrome",
            "Google-chrome",
            "",
            "保存文件",
            true,
            true
        ));
        assert!(is_linux_file_dialog(
            "google-chrome-stable",
            "Google-chrome-stable",
            "",
            "位置",
            true,
            true
        ));
        assert!(is_linux_file_dialog(
            "google-chrome-stable",
            "Google-chrome-stable",
            "GtkFileChooserDialog",
            "任意标题",
            false,
            false
        ));
        assert!(is_linux_file_dialog(
            "dde-file-dialog",
            "dde-file-dialog",
            "",
            "ds",
            true,
            true
        ));
        assert!(is_linux_file_dialog(
            "dde-select-dialog-x11",
            "dde-select-dialog-x11",
            "",
            "图片",
            true,
            true
        ));
        assert!(!is_linux_file_dialog(
            "wps",
            "Wps",
            "",
            "文档1 - WPS 文字",
            false,
            false
        ));
    }

    #[test]
    fn extracts_paths_from_titles_and_xdg_dirs() {
        let home = Path::new("/home/kylin");
        let xdg_raw = r#"
# Comment
XDG_DESKTOP_DIR="$HOME/桌面"
XDG_DOWNLOAD_DIR="$HOME/下载"
XDG_DOCUMENTS_DIR="$HOME/Documents"
"#;
        let user_dirs = parse_xdg_user_dirs(xdg_raw, home);
        assert_eq!(
            extract_path_from_title("/data/work/project", home, &user_dirs),
            Some(PathBuf::from("/data/work/project"))
        );
        assert_eq!(
            extract_path_from_title("~/repo - 文件管理器", home, &user_dirs),
            Some(PathBuf::from("/home/kylin/repo"))
        );
        assert_eq!(
            extract_path_from_title("桌面", home, &user_dirs),
            Some(PathBuf::from("/home/kylin/桌面"))
        );
        assert_eq!(
            extract_path_from_title("主目录", home, &user_dirs),
            Some(PathBuf::from("/home/kylin"))
        );
    }

    #[test]
    fn formats_posix_cd_and_keysyms() {
        assert_eq!(
            build_posix_cd_command(Path::new("/home/user/it's here")),
            "cd '/home/user/it'\\''s here'"
        );
        assert_eq!(vk_to_x11_keysym(b'G' as u32), Some(b'g' as u32));
        assert_eq!(vk_to_x11_keysym(0x70), Some(0xFFBE));
        assert_eq!(vk_to_x11_keysym(0x0D), Some(0xFF0D));
    }

    #[test]
    fn parses_inotify_watches_and_proc_mounts() {
        let fdinfo = "\
pos:\t0
flags:\t02004000
mnt_id:\t15
ino:\t13847
inotify wd:1 ino:1200a3 sdev:800001 mask:fce ignored_mask:0 fhandle-bytes:8 fhandle-type:1 f_handle:a300120000000000
inotify wd:2 ino:4f0001 sdev:800010 mask:fce ignored_mask:0
inotify wd:3 ino:1200a3 sdev:800001 mask:fce ignored_mask:0
inotify wd:4 ino:0 sdev:800001 mask:fce ignored_mask:0
";
        assert_eq!(
            parse_inotify_watches(fdinfo),
            vec![(0x800001, 0x1200a3), (0x800010, 0x4f0001)]
        );
        // major=8, minor=1 -> st_dev = (8 << 8) | 1 = 0x801, kernel new_encode_dev = (8 << 20) | 1 = 0x800001
        assert_eq!(unix_dev_to_kdev(0x801), 0x800001);

        let mounts = "\
sysfs /sys sysfs rw,nosuid 0 0
proc /proc proc rw 0 0
/dev/sda2 / ext4 rw 0 0
/dev/sda3 /data ext4 rw 0 0
/dev/sdb1 /media/hook/My\\040Drive fuseblk rw 0 0
tmpfs /run/user/1000 tmpfs rw 0 0
";
        assert_eq!(
            parse_proc_mounts(mounts),
            vec![PathBuf::from("/data"), PathBuf::from("/media/hook/My Drive")]
        );
    }

    #[test]
    fn extracts_basename_hint_and_matches_extended_kylin_classes() {
        assert_eq!(
            extract_basename_hint_from_title("my_project - 文件管理器"),
            Some("my_project".to_string())
        );
        assert_eq!(extract_basename_hint_from_title("/data/work"), None);
        assert_eq!(extract_basename_hint_from_title("~/repo"), None);

        let empty_dirs = HashMap::new();
        assert_eq!(
            extract_path_from_title("数据盘", Path::new("/home/hook"), &empty_dirs),
            Some(PathBuf::from("/data"))
        );

        assert_eq!(
            classify_file_manager("peony-qt-desktop", "peony-qt-desktop"),
            Some(FileManagerKind::Peony)
        );
        assert!(is_linux_terminal_class("kylin-terminal", "kylin-terminal"));
        assert!(is_linux_terminal_class("mate-terminal.real", "Mate-terminal"));

        assert!(is_linux_file_dialog(
            "peony-qt-filedialog",
            "peony-qt-filedialog",
            "",
            "",
            false,
            false
        ));
        assert!(is_linux_file_dialog("app", "App", "", "Open", true, false));
        assert!(is_linux_file_dialog("app", "App", "", "Save", false, true));
        assert!(is_linux_file_dialog("app", "App", "", "导出文件", true, false));
        assert!(!is_linux_file_dialog(
            "gedit",
            "Gedit",
            "",
            "保存更改？",
            true,
            true
        ));
        assert!(!is_linux_file_dialog(
            "gedit",
            "Gedit",
            "",
            "Do you want to save changes?",
            true,
            true
        ));
    }

    #[test]
    fn formats_dialog_path_with_trailing_slash() {
        assert_eq!(format_dialog_path(Path::new("/")), "/");
        assert_eq!(format_dialog_path(Path::new("/data")), "/data/");
        assert_eq!(format_dialog_path(Path::new("/data/")), "/data/");
        assert_eq!(format_dialog_path(Path::new("/data/src/ds")), "/data/src/ds/");
    }

    #[test]
    fn wayland_gnome_helpers_work() {
        assert_eq!(
            detect_linux_session_mode("x11", "", "UKUI"),
            LinuxSessionMode::X11
        );
        assert_eq!(
            detect_linux_session_mode("wayland", "wayland-0", "ubuntu:GNOME"),
            LinuxSessionMode::WaylandGnome
        );
        assert_eq!(
            detect_linux_session_mode("", "wayland-0", "GNOME"),
            LinuxSessionMode::WaylandGnome
        );
        assert_eq!(
            detect_linux_session_mode("wayland", "wayland-0", "KDE"),
            LinuxSessionMode::WaylandUnsupported
        );

        assert_eq!(parse_gnome_shell_major("GNOME Shell 3.36.9"), Some(3));
        assert_eq!(parse_gnome_shell_major("GNOME Shell 42.9"), Some(42));
        assert_eq!(parse_gnome_shell_major("GNOME Shell 46.0"), Some(46));
        assert_eq!(parse_gnome_shell_major("unknown"), None);

        assert_eq!(
            format_gnome_accel(&HotkeySpec {
                ctrl: false,
                alt: true,
                shift: false,
                win: false,
                vk: b'G' as u32,
            }),
            Some("<Alt>g".to_string())
        );
        assert_eq!(
            format_gnome_accel(&HotkeySpec {
                ctrl: true,
                alt: false,
                shift: true,
                win: false,
                vk: 0x74,
            }),
            Some("<Control><Shift>F5".to_string())
        );

        let slot = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/folderhop/";
        assert_eq!(
            add_gnome_custom_keybinding_path("@as []", slot),
            format!("['{slot}']")
        );
        assert_eq!(
            add_gnome_custom_keybinding_path(
                &format!("['/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/custom0/', '{slot}']"),
                slot
            ),
            format!("['/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/custom0/', '{slot}']")
        );

        assert_eq!(
            format_gvariant_string("\"/home/hook/a/work/folderhop\" --trigger"),
            "'\"/home/hook/a/work/folderhop\" --trigger'"
        );
        assert_eq!(
            format_gvariant_string("it's\\here"),
            "'it\\'s\\\\here'"
        );
        assert_eq!(format_gvariant_string("<Alt>g"), "'<Alt>g'");

        let payload = "101\x1forg.gnome.Nautilus\x1fOrg.gnome.Nautilus\x1fDownloads\x1f2234\x1f0\x1f0\x1f0\x1f0\n\
                       102\x1fgedit\x1fGedit\x1fOpen\x1f3300\x1f1\x1f0\x1f0\x1f100\n";
        let list = parse_gnome_window_list(payload);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, 101);
        assert_eq!(list[0].pid, Some(2234));
        assert!(!list[0].is_dialog);
        assert_eq!(list[1].id, 102);
        assert!(list[1].is_dialog);
        assert_eq!(list[1].transient_for_id, Some(100));

        assert!(is_plain_save_filename("百度一下，你就知道.html"));
        assert!(is_plain_save_filename("report.pdf"));
        assert!(!is_plain_save_filename("/home/hook/a/"));
        assert!(!is_plain_save_filename("~/work"));
        assert!(!is_plain_save_filename("file:///data"));
        assert!(!is_plain_save_filename(""));
        assert!(!is_plain_save_filename(CLIPBOARD_PROBE_SENTINEL));

        assert!(is_gtk_folder_picker_dialog(
            "xdg-desktop-portal-gtk",
            "Xdg-desktop-portal-gtk",
            "GtkFileChooserDialog",
            "Open workspace"
        ));
        assert!(!is_gtk_folder_picker_dialog(
            "xdg-desktop-portal-gtk",
            "Xdg-desktop-portal-gtk",
            "GtkFileChooserDialog",
            "所有文件"
        ));
        assert!(!is_gtk_folder_picker_dialog(
            "dde-select-dialog-x11",
            "dde-select-dialog-x11",
            "",
            "选择文件夹"
        ));
        assert!(is_gtk_folder_picker_dialog(
            "firefox",
            "Firefox",
            "",
            "选择文件夹"
        ));
    }
}
