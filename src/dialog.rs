use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE,
};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_VM_OPERATION, PROCESS_VM_WRITE};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEINPUT, VIRTUAL_KEY, VK_MENU, VK_RETURN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetDlgItem, GetParent, GetSystemMetrics, GetWindowRect,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, PostMessageW, SendMessageTimeoutW,
    SendMessageW, BM_CLICK, BN_CLICKED, SMTO_ABORTIFHUNG, SM_CXSCREEN, SM_CYSCREEN, WM_COMMAND,
    WM_GETTEXT, WM_GETTEXTLENGTH, WM_KEYDOWN, WM_KEYUP, WM_NEXTDLGCTL, WM_SETTEXT,
};

use crate::config::HotkeySpec;
use crate::winutil::{
    force_foreground, get_class_name, get_root_window, send_key_chord, to_wide,
    wait_and_release_modifiers,
};

const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;
const BFFM_SETSELECTIONW: u32 = 0x0400 + 103;

/// Returns true if `hwnd` (or its top-level dialog ancestor) is a standard Windows file
/// Open / Save / Folder-Picker dialog (`#32770` hosting Explorer shell view or `SHBrowseForFolder`).
pub fn is_file_dialog(hwnd: HWND) -> bool {
    let root = get_root_window(hwnd);
    if root.0.is_null() || !unsafe { IsWindow(root).as_bool() } {
        return false;
    }
    if get_class_name(root) != "#32770" {
        return false;
    }

    let probe = probe_dialog(root);
    (probe.has_shell_view && (probe.address_band_root.is_some() || probe.filename_edit.is_some()))
        || probe.has_browse_for_folder
}

#[derive(Default)]
struct DialogProbe {
    has_shell_view: bool,
    has_browse_for_folder: bool,
    ok_button: Option<HWND>,
    filename_edit: Option<HWND>,
    has_filename_combobox: bool,
    address_band_root: Option<HWND>,
    address_toolbar: Option<HWND>,
}

impl DialogProbe {
    fn is_folder_picker(&self) -> bool {
        self.address_band_root.is_some() && !self.has_filename_combobox
    }
}

fn probe_dialog(dlg: HWND) -> DialogProbe {
    let mut children = Vec::new();
    unsafe extern "system" fn collect_child(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let list = &mut *(lparam.0 as *mut Vec<HWND>);
        list.push(hwnd);
        BOOL(1)
    }
    unsafe {
        let _ = EnumChildWindows(dlg, Some(collect_child), LPARAM(&mut children as *mut _ as isize));
    }

    let mut probe = DialogProbe::default();

    // Check standard dialog IDs first.
    if let Ok(ok_btn) = unsafe { GetDlgItem(dlg, 1) } {
        if get_class_name(ok_btn) == "Button" {
            probe.ok_button = Some(ok_btn);
        }
    }

    for &child in &children {
        let cls = get_class_name(child);
        match cls.as_str() {
            "DUIViewWndClassName" | "SHELLDLL_DefView" => probe.has_shell_view = true,
            "SHBrowseForFolder ShellNameSpace Control" => probe.has_browse_for_folder = true,
            "Address Band Root" => {
                if probe.address_band_root.is_none() {
                    probe.address_band_root = Some(child);
                }
            }
            "ToolbarWindow32" => {
                if let Some(addr_root) = probe.address_band_root {
                    if is_descendant_of(child, addr_root) && probe.address_toolbar.is_none() {
                        probe.address_toolbar = Some(child);
                    }
                }
            }
            _ => {}
        }
    }

    // Priority 1: Classic/modern ComboBoxEx32 (ID 1148) -> Edit
    if let Ok(cmb13) = unsafe { GetDlgItem(dlg, 1148) } {
        if let Some(edit) = find_descendant_by_class(cmb13, "Edit") {
            probe.filename_edit = Some(edit);
            probe.has_filename_combobox = true;
        }
    }

    // Priority 2: Modern Win10 IFileDialog places filename ComboBox -> Edit inside FloatNotifySink.
    if probe.filename_edit.is_none() {
        for &child in &children {
            if get_class_name(child) != "Edit" {
                continue;
            }
            let parent = unsafe { GetParent(child) }.unwrap_or(HWND::default());
            if get_class_name(parent) != "ComboBox" {
                continue;
            }
            if has_ancestor_in(
                child,
                dlg,
                &[
                    "Address Band Root",
                    "UniversalSearchBand",
                    "SearchEditBoxWrapperClass",
                ],
            ) {
                continue;
            }
            probe.filename_edit = Some(child);
            probe.has_filename_combobox = true;
            break;
        }
    }

    // Priority 3: Legacy dialog / FOS_PICKFOLDERS edit box (ID 1152).
    if probe.filename_edit.is_none() {
        if let Ok(edt1) = unsafe { GetDlgItem(dlg, 1152) } {
            if get_class_name(edt1) == "Edit" {
                probe.filename_edit = Some(edt1);
            }
        }
    }

    // Classic non-BIF_NEWDIALOGSTYLE SHBrowseForFolder hosts a SysTreeView32 with ID 14145.
    if !probe.has_browse_for_folder {
        if let Ok(tree) = unsafe { GetDlgItem(dlg, 14145) } {
            if get_class_name(tree) == "SysTreeView32" {
                probe.has_browse_for_folder = true;
            }
        }
    }

    probe
}

fn is_descendant_of(mut hwnd: HWND, ancestor: HWND) -> bool {
    while !hwnd.0.is_null() {
        if hwnd == ancestor {
            return true;
        }
        hwnd = unsafe { GetParent(hwnd) }.unwrap_or(HWND::default());
    }
    false
}

fn has_ancestor_in(mut hwnd: HWND, stop_at: HWND, classes: &[&str]) -> bool {
    while !hwnd.0.is_null() && hwnd != stop_at {
        let cls = get_class_name(hwnd);
        if classes.iter().any(|&c| c == cls) {
            return true;
        }
        hwnd = unsafe { GetParent(hwnd) }.unwrap_or(HWND::default());
    }
    false
}

fn find_descendant_by_class(parent: HWND, target_class: &str) -> Option<HWND> {
    struct Search<'a> {
        target: &'a str,
        found: Option<HWND>,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let s = &mut *(lparam.0 as *mut Search<'_>);
        if get_class_name(hwnd) == s.target {
            s.found = Some(hwnd);
            return BOOL(0);
        }
        BOOL(1)
    }
    let mut search = Search {
        target: target_class,
        found: None,
    };
    unsafe {
        let _ = EnumChildWindows(parent, Some(cb), LPARAM(&mut search as *mut _ as isize));
    }
    search.found
}

/// Switches a standard Windows file dialog (`dlg`) to `target_dir`, preserving any existing
/// filename text and restoring keyboard focus to the filename edit box.
pub fn switch_dialog_path(
    dlg: HWND,
    target_dir: &Path,
    hotkey_to_release: Option<&HotkeySpec>,
) -> bool {
    let root = get_root_window(dlg);
    if root.0.is_null() || !unsafe { IsWindow(root).as_bool() && IsWindowVisible(root).as_bool() } {
        return false;
    }

    let probe = probe_dialog(root);
    if probe.has_browse_for_folder {
        return switch_via_browse_for_folder(root, target_dir);
    }
    if !probe.has_shell_view {
        return false;
    }

    let orig_filename = probe
        .filename_edit
        .map(get_edit_text)
        .unwrap_or_default();

    let target_str = target_dir.to_string_lossy().into_owned();

    let switched = if probe.is_folder_picker() {
        // Folder-picker dialogs may accept and close on IDOK, so navigate via Address Bar first.
        switch_via_address_bar(root, &probe, &target_str, hotkey_to_release)
    } else {
        if switch_via_filename_box(root, &probe, &target_str) {
            true
        } else {
            switch_via_address_bar(root, &probe, &target_str, hotkey_to_release)
        }
    };

    if switched {
        restore_filename_and_focus(root, probe.filename_edit, &orig_filename);
    }
    switched
}

fn switch_via_filename_box(dlg: HWND, probe: &DialogProbe, target_dir: &str) -> bool {
    let Some(edit) = probe.filename_edit else {
        return false;
    };

    let wide = to_wide(target_dir);
    unsafe {
        SendMessageW(dlg, WM_NEXTDLGCTL, WPARAM(edit.0 as usize), LPARAM(1));
        SendMessageW(edit, EM_SETSEL, WPARAM(0), LPARAM(-1));
        SendMessageW(edit, EM_REPLACESEL, WPARAM(1), LPARAM(wide.as_ptr() as isize));
    }

    // Trigger navigation via IDOK.
    if let Some(ok_btn) = probe.ok_button {
        let wparam = WPARAM(((BN_CLICKED as usize) << 16) | 1);
        unsafe {
            let _ = PostMessageW(dlg, WM_COMMAND, wparam, LPARAM(ok_btn.0 as isize));
        }
    } else {
        unsafe {
            let _ = PostMessageW(dlg, WM_COMMAND, WPARAM(1), LPARAM(0));
        }
    }

    // Wait up to 350ms for the dialog to consume the path and navigate.
    let deadline = Instant::now() + Duration::from_millis(350);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(15));
        let cur = get_edit_text(edit);
        if cur != target_dir {
            return true;
        }
    }

    // Fallback: try BM_CLICK directly on the OK button if PostMessage didn't trigger it.
    if let Some(ok_btn) = probe.ok_button {
        unsafe {
            SendMessageW(ok_btn, BM_CLICK, WPARAM(0), LPARAM(0));
        }
        let deadline2 = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline2 {
            std::thread::sleep(Duration::from_millis(15));
            if get_edit_text(edit) != target_dir {
                return true;
            }
        }
    }

    false
}

fn switch_via_address_bar(
    dlg: HWND,
    probe: &DialogProbe,
    target_dir: &str,
    hotkey_to_release: Option<&HotkeySpec>,
) -> bool {
    let Some(addr_root) = probe.address_band_root else {
        return false;
    };

    force_foreground(dlg);
    if let Some(hk) = hotkey_to_release {
        wait_and_release_modifiers(hk, 200);
    }

    // Focus the address bar edit mode with Alt+D.
    send_key_chord(&[VK_MENU], VIRTUAL_KEY(b'D' as u16));

    let mut addr_edit = wait_for_visible_edit(addr_root, 200);
    if addr_edit.is_none() {
        if let Some(toolbar) = probe.address_toolbar {
            click_right_edge_of_toolbar(toolbar);
            addr_edit = wait_for_visible_edit(addr_root, 200);
        }
    }

    let Some(edit) = addr_edit else {
        return false;
    };

    let wide = to_wide(target_dir);
    unsafe {
        SendMessageW(edit, WM_SETTEXT, WPARAM(0), LPARAM(wide.as_ptr() as isize));
        let _ = PostMessageW(edit, WM_KEYDOWN, WPARAM(VK_RETURN.0 as usize), LPARAM(0));
        let _ = PostMessageW(edit, WM_KEYUP, WPARAM(VK_RETURN.0 as usize), LPARAM(0));
    }

    let deadline = Instant::now() + Duration::from_millis(300);
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(15));
        if unsafe { !IsWindowVisible(edit).as_bool() } {
            return true;
        }
    }
    true
}

fn wait_for_visible_edit(addr_root: HWND, timeout_ms: u64) -> Option<HWND> {
    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    while Instant::now() < deadline {
        if let Some(edit) = find_descendant_by_class(addr_root, "Edit") {
            if unsafe { IsWindowVisible(edit).as_bool() } {
                return Some(edit);
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

fn click_right_edge_of_toolbar(toolbar: HWND) {
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(toolbar, &mut rect).is_err() } {
        return;
    }
    let click_x = (rect.right - 8).max(rect.left + 2);
    let click_y = (rect.top + rect.bottom) / 2;

    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1);
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(1);
    let abs_x = ((click_x as f64) * 65535.0 / (screen_w as f64 - 1.0).max(1.0)).round() as i32;
    let abs_y = ((click_y as f64) * 65535.0 / (screen_h as f64 - 1.0).max(1.0)).round() as i32;

    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: abs_x,
                    dy: abs_y,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_LEFTDOWN,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: abs_x,
                    dy: abs_y,
                    mouseData: 0,
                    dwFlags: MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_LEFTUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

fn restore_filename_and_focus(dlg: HWND, filename_edit: Option<HWND>, orig_filename: &str) {
    let Some(edit) = filename_edit else {
        return;
    };
    if !orig_filename.is_empty() && get_edit_text(edit) != orig_filename {
        let wide = to_wide(orig_filename);
        unsafe {
            SendMessageW(edit, WM_SETTEXT, WPARAM(0), LPARAM(wide.as_ptr() as isize));
        }
    }

    unsafe {
        let _ = PostMessageW(dlg, WM_NEXTDLGCTL, WPARAM(edit.0 as usize), LPARAM(1));
    }
    if !orig_filename.is_empty() {
        let sel_end = filename_selection_end(orig_filename) as isize;
        unsafe {
            SendMessageW(edit, EM_SETSEL, WPARAM(0), LPARAM(sel_end));
        }
    }
}

fn get_edit_text(edit: HWND) -> String {
    let len = unsafe { SendMessageW(edit, WM_GETTEXTLENGTH, WPARAM(0), LPARAM(0)).0 };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let copied = unsafe {
        SendMessageW(
            edit,
            WM_GETTEXT,
            WPARAM(buf.len()),
            LPARAM(buf.as_mut_ptr() as isize),
        )
        .0
    };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

/// Switches a legacy `SHBrowseForFolder` dialog by writing the UTF-16 path into the
/// target process and sending `BFFM_SETSELECTIONW`.
fn switch_via_browse_for_folder(dlg: HWND, target_dir: &Path) -> bool {
    let normalized = normalize_browse_folder_path(target_dir);
    let wide = to_wide(&normalized);
    let byte_len = wide.len() * std::mem::size_of::<u16>();

    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(dlg, Some(&mut pid));
    }
    if pid == 0 {
        return false;
    }

    let Ok(process) = (unsafe { OpenProcess(PROCESS_VM_OPERATION | PROCESS_VM_WRITE, false, pid) })
    else {
        return false;
    };

    let remote_buf = unsafe {
        VirtualAllocEx(
            process,
            None,
            byte_len,
            MEM_COMMIT | MEM_RESERVE,
            PAGE_READWRITE,
        )
    };
    if remote_buf.is_null() {
        unsafe {
            let _ = CloseHandle(process);
        }
        return false;
    }

    let write_ok = unsafe {
        WriteProcessMemory(
            process,
            remote_buf,
            wide.as_ptr() as *const std::ffi::c_void,
            byte_len,
            None,
        )
        .is_ok()
    };
    if !write_ok {
        unsafe {
            let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
            let _ = CloseHandle(process);
        }
        return false;
    }

    let mut result = 0usize;
    let sent = unsafe {
        SendMessageTimeoutW(
            dlg,
            BFFM_SETSELECTIONW,
            WPARAM(1),
            LPARAM(remote_buf as isize),
            SMTO_ABORTIFHUNG,
            3000,
            Some(&mut result),
        )
    };

    unsafe {
        // Only free when the dialog processed the message; if hung, avoid use-after-free.
        if sent.0 != 0 {
            let _ = VirtualFreeEx(process, remote_buf, 0, MEM_RELEASE);
        }
        let _ = CloseHandle(process);
    }

    sent.0 != 0
}

/// Normalizes a directory path for `BFFM_SETSELECTIONW` (removes trailing backslashes except
/// for drive roots such as `D:\`).
pub fn normalize_browse_folder_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return format!("{}\\", &s[..2]);
    }
    if bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return s.into_owned();
    }
    let trimmed = s.trim_end_matches('\\');
    if trimmed.len() == 2 && trimmed.as_bytes()[0].is_ascii_alphabetic() && trimmed.as_bytes()[1] == b':' {
        format!("{trimmed}\\")
    } else if trimmed.is_empty() {
        s.into_owned()
    } else {
        trimmed.to_string()
    }
}

/// Computes the UTF-16 selection end index covering the filename stem (excluding extension).
pub fn filename_selection_end(filename: &str) -> usize {
    if let Some(dot_idx) = filename.rfind('.') {
        if dot_idx > 0 {
            return filename[..dot_idx].encode_utf16().count();
        }
    }
    filename.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_stem_selection() {
        assert_eq!(filename_selection_end("report.pdf"), 6);
        assert_eq!(filename_selection_end("archive.tar.gz"), 11);
        assert_eq!(filename_selection_end("README"), 6);
        assert_eq!(filename_selection_end(".gitignore"), 10);
        assert_eq!(filename_selection_end("新建文档.docx"), 4);
    }

    #[test]
    fn browse_for_folder_path_normalization() {
        assert_eq!(normalize_browse_folder_path(Path::new(r"D:\")), r"D:\");
        assert_eq!(normalize_browse_folder_path(Path::new(r"D:")), r"D:\");
        assert_eq!(normalize_browse_folder_path(Path::new(r"D:\work\")), r"D:\work");
        assert_eq!(normalize_browse_folder_path(Path::new(r"D:\work")), r"D:\work");
        assert_eq!(
            normalize_browse_folder_path(Path::new(r"E:\资料\测试\\")),
            r"E:\资料\测试"
        );
        assert_eq!(
            normalize_browse_folder_path(Path::new(r"\\server\share\")),
            r"\\server\share"
        );
    }
}
