use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use windows::core::{Interface, PCWSTR, VARIANT};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, MAX_PATH, RECT, WPARAM};
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, IServiceProvider, CLSCTX_ALL,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    IFolderView, IPersistFolder2, IShellBrowser, IShellWindows, IWebBrowserApp,
    SHGetPathFromIDListEx, SID_STopLevelBrowser, ShellWindows, GPFIDL_DEFAULT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DestroyWindow,
    EnumChildWindows, EnumWindows, GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, RegisterClassExW, SendMessageTimeoutW,
    SetWindowLongPtrW, GUITHREADINFO, GWLP_USERDATA, HWND_MESSAGE, MSGFLT_ALLOW, SMTO_ABORTIFHUNG,
    WM_COPYDATA, WM_GETTEXT, WM_GETTEXTLENGTH, WNDCLASSEXW,
};

use crate::log;
use crate::winutil::{get_class_name, get_root_window, to_wide};

const WM_TC_USER_QUERY: u32 = 1074; // WM_USER + 50 (Total Commander 9.0+)
const TC_QUERY_ACTIVE_SIDE: usize = 1000;
const TC_QUERY_LEFT_PATH_HWND: usize = 9;
const TC_QUERY_RIGHT_PATH_HWND: usize = 10;
const TC_IPC_TIMEOUT_MS: u32 = 250;

const TC_COPYDATA_GW: usize = (b'G' as usize) | ((b'W' as usize) << 8);
const TC_COPYDATA_RW: usize = (b'R' as usize) | ((b'W' as usize) << 8);
const TC_COPYDATA_RA: usize = (b'R' as usize) | ((b'A' as usize) << 8);

/// Returns true if `cls` is a supported Windows file manager window class.
pub fn is_supported_file_manager_class(cls: &str) -> bool {
    matches!(cls, "CabinetWClass" | "TTOTAL_CMD")
}

/// Queries all visible native Windows Explorer windows (`CabinetWClass`) and returns
/// a map from `HWND` (as `isize`) to each window's current filesystem directory.
///
/// Must be called on a COM-initialized (STA) thread. Desktop and virtual shell folders
/// without a filesystem path (e.g. This PC, Recycle Bin, Control Panel) are omitted.
pub fn get_all_explorer_paths() -> HashMap<isize, PathBuf> {
    let mut result = HashMap::new();
    unsafe {
        let Ok(shell_windows): windows::core::Result<IShellWindows> =
            CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)
        else {
            return result;
        };

        let Ok(count) = shell_windows.Count() else {
            return result;
        };

        for idx in 0..count {
            let index = VARIANT::from(idx);
            let Ok(disp) = shell_windows.Item(&index) else {
                continue;
            };
            let Ok(web): windows::core::Result<IWebBrowserApp> = disp.cast() else {
                continue;
            };
            let Ok(raw_hwnd) = web.HWND() else {
                continue;
            };
            let hwnd = HWND(raw_hwnd.0 as *mut std::ffi::c_void);
            if hwnd.0.is_null() || !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                continue;
            }
            if get_class_name(hwnd) != "CabinetWClass" {
                continue;
            }

            if let Some(path) = extract_explorer_path(&web) {
                if is_valid_filesystem_dir(&path) {
                    result.insert(hwnd.0 as isize, path);
                }
            }
        }
    }
    result
}

/// Returns the filesystem path of the topmost (most recently active in Z-order)
/// supported file manager window (Windows Explorer or Total Commander), or `None` if none is valid.
pub fn get_topmost_explorer_path() -> Option<PathBuf> {
    let explorer_paths = get_all_explorer_paths();

    struct SearchState<'a> {
        explorer_paths: &'a HashMap<isize, PathBuf>,
        found: Option<PathBuf>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut SearchState<'_>);
        if let Some(path) = state.explorer_paths.get(&(hwnd.0 as isize)) {
            state.found = Some(path.clone());
            return BOOL(0); // Stop enumeration at the topmost match
        }
        if IsWindowVisible(hwnd).as_bool() && get_class_name(hwnd) == "TTOTAL_CMD" {
            if let Some(path) = get_total_commander_path(hwnd) {
                state.found = Some(path);
                return BOOL(0);
            }
        }
        BOOL(1)
    }

    let mut state = SearchState {
        explorer_paths: &explorer_paths,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut state as *mut _ as isize));
    }
    state.found
}

/// Returns the filesystem path for a specific file manager window (Explorer or Total Commander).
pub fn get_explorer_path_for_hwnd(hwnd: HWND) -> Option<PathBuf> {
    let root = get_root_window(hwnd);
    if root.0.is_null() || !unsafe { IsWindow(root).as_bool() } {
        return None;
    }
    match get_class_name(root).as_str() {
        "CabinetWClass" => {
            let paths = get_all_explorer_paths();
            paths.get(&(root.0 as isize)).cloned()
        }
        "TTOTAL_CMD" => get_total_commander_path(root),
        _ => None,
    }
}

/// Normalizes a raw Total Commander path string (from `TPathPanel` or `WM_COPYDATA`).
///
/// Strips trailing `>` characters and `TPathPanel` filter masks (`\*.*`, `\*.rs`, etc.)
/// while rejecting FTP, WFX plugin (`\\\...`), search result headers, or other virtual paths.
pub fn parse_tc_raw_path(raw: &str, from_path_panel: bool) -> Option<PathBuf> {
    let mut s = raw.trim().trim_end_matches('>').trim();
    if s.is_empty() {
        return None;
    }

    if from_path_panel {
        if let Some(idx) = s.rfind('\\') {
            let tail = &s[idx + 1..];
            if tail.is_empty()
                || tail.contains('*')
                || tail.contains('?')
                || tail.contains(';')
                || tail.contains('|')
            {
                let cut = if idx == 2 && s.as_bytes().get(1) == Some(&b':') {
                    3
                } else if idx == 0 {
                    1
                } else {
                    idx
                };
                s = &s[..cut];
            }
        }
    }

    // Trim trailing backslash unless it is a drive root like `C:\`.
    while s.ends_with('\\') && !(s.len() == 3 && s.as_bytes().get(1) == Some(&b':')) {
        s = &s[..s.len() - 1];
    }

    if !is_drive_or_unc_syntax(s) {
        return None;
    }
    Some(PathBuf::from(s))
}

fn is_drive_or_unc_syntax(s: &str) -> bool {
    let bytes = s.as_bytes();
    let is_drive = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && bytes[2] == b'\\';
    // UNC starts with `\\server` (reject WFX plugin paths starting with `\\\`).
    let is_unc = s.starts_with(r"\\")
        && bytes.get(2).is_some_and(|&b| b != b'\\');
    is_drive || is_unc
}

fn resolve_tc_filesystem_dir(candidate: &Path) -> Option<PathBuf> {
    resolve_tc_filesystem_dir_with(candidate, |p| p.is_dir(), |p| p.is_file())
}

fn resolve_tc_filesystem_dir_with(
    candidate: &Path,
    is_dir: impl Fn(&Path) -> bool,
    is_file: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let s = candidate.to_string_lossy();
    if !is_drive_or_unc_syntax(&s) {
        return None;
    }
    if is_dir(candidate) {
        return Some(candidate.to_path_buf());
    }

    // Walk up if TC is browsing inside an archive (e.g. `D:\docs\archive.zip\sub\dir`).
    let mut cur = Some(candidate);
    while let Some(node) = cur {
        if is_file(node) {
            if let Some(parent) = node.parent() {
                if is_dir(parent) {
                    return Some(parent.to_path_buf());
                }
            }
            return None;
        }
        cur = node.parent();
    }
    None
}

/// Extracts the active panel's filesystem directory from a Total Commander (`TTOTAL_CMD`) window.
pub fn get_total_commander_path(tc_hwnd: HWND) -> Option<PathBuf> {
    if tc_hwnd.0.is_null() || !unsafe { IsWindow(tc_hwnd).as_bool() } {
        return None;
    }

    // Tier 1: TC 9.0+ official WM_USER+50 (1074) query.
    if let Some(raw) = query_tc_path_via_wm_user(tc_hwnd) {
        let resolved = parse_tc_raw_path(&raw, true).and_then(|p| resolve_tc_filesystem_dir(&p));
        log::debug(&format!(
            "TC 0x{:x} WM_USER+50 raw='{}' -> resolved={:?}",
            tc_hwnd.0 as isize, raw, resolved
        ));
        return resolved;
    }

    // Tier 2: TC 9.50+ WM_COPYDATA ("SP") fallback when TPathPanel is hidden.
    if let Some(raw) = query_tc_path_via_copydata(tc_hwnd) {
        let resolved = parse_tc_raw_path(&raw, false).and_then(|p| resolve_tc_filesystem_dir(&p));
        log::debug(&format!(
            "TC 0x{:x} WM_COPYDATA raw='{}' -> resolved={:?}",
            tc_hwnd.0 as isize, raw, resolved
        ));
        return resolved;
    }

    // Tier 3: Legacy TC 8.x fallback scanning child `TPathPanel` controls by focus X position.
    if let Some(raw) = query_tc_path_via_child_panels(tc_hwnd) {
        let resolved = parse_tc_raw_path(&raw, true).and_then(|p| resolve_tc_filesystem_dir(&p));
        log::debug(&format!(
            "TC 0x{:x} TPathPanel fallback raw='{}' -> resolved={:?}",
            tc_hwnd.0 as isize, raw, resolved
        ));
        return resolved;
    }

    None
}

fn send_msg_timeout(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<usize> {
    let mut res: usize = 0;
    let ok = unsafe {
        SendMessageTimeoutW(
            hwnd,
            msg,
            wparam,
            lparam,
            SMTO_ABORTIFHUNG,
            TC_IPC_TIMEOUT_MS,
            Some(&mut res),
        )
    };
    if ok.0 != 0 {
        Some(res)
    } else {
        None
    }
}

fn read_window_text_timeout(hwnd: HWND) -> Option<String> {
    if hwnd.0.is_null() || !unsafe { IsWindow(hwnd).as_bool() } {
        return None;
    }
    let len = send_msg_timeout(hwnd, WM_GETTEXTLENGTH, WPARAM(0), LPARAM(0))?;
    if len == 0 || len > 32768 {
        return None;
    }
    let mut buf = vec![0u16; len + 2];
    let copied = send_msg_timeout(
        hwnd,
        WM_GETTEXT,
        WPARAM(buf.len()),
        LPARAM(buf.as_mut_ptr() as isize),
    )?;
    if copied == 0 {
        return None;
    }
    let actual_len = copied.min(buf.len());
    let nul_pos = buf[..actual_len]
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(actual_len);
    Some(String::from_utf16_lossy(&buf[..nul_pos]))
}

fn query_tc_path_via_wm_user(tc_hwnd: HWND) -> Option<String> {
    let side = send_msg_timeout(
        tc_hwnd,
        WM_TC_USER_QUERY,
        WPARAM(TC_QUERY_ACTIVE_SIDE),
        LPARAM(0),
    )?;
    let panel_query = match side {
        1 => TC_QUERY_LEFT_PATH_HWND,
        2 => TC_QUERY_RIGHT_PATH_HWND,
        _ => return None,
    };
    let panel_raw = send_msg_timeout(tc_hwnd, WM_TC_USER_QUERY, WPARAM(panel_query), LPARAM(0))?;
    if panel_raw == 0 {
        return None;
    }
    let panel_hwnd = HWND(panel_raw as *mut std::ffi::c_void);
    read_window_text_timeout(panel_hwnd)
}

#[repr(C)]
struct CopyDataStruct {
    dw_data: usize,
    cb_data: u32,
    lp_data: *mut std::ffi::c_void,
}

static TC_RECV_CLASS_READY: OnceLock<bool> = OnceLock::new();

fn ensure_tc_recv_window_class() -> bool {
    *TC_RECV_CLASS_READY.get_or_init(|| unsafe {
        let Ok(hinst) = GetModuleHandleW(None) else {
            return false;
        };
        let cls = to_wide("FolderHopTcCopyDataRecv");
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(tc_copydata_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: PCWSTR(cls.as_ptr()),
            ..Default::default()
        };
        RegisterClassExW(&wc) != 0
    })
}

unsafe extern "system" fn tc_copydata_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_COPYDATA && lparam.0 != 0 {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Option<String>;
        if !ptr.is_null() {
            let cds = &*(lparam.0 as *const CopyDataStruct);
            if !cds.lp_data.is_null() && cds.cb_data > 0 {
                let text = if cds.dw_data == TC_COPYDATA_RW {
                    let count = (cds.cb_data as usize) / 2;
                    let slice = std::slice::from_raw_parts(cds.lp_data as *const u16, count);
                    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
                    Some(String::from_utf16_lossy(&slice[..end]))
                } else if cds.dw_data == TC_COPYDATA_RA {
                    let slice =
                        std::slice::from_raw_parts(cds.lp_data as *const u8, cds.cb_data as usize);
                    let end = slice.iter().position(|&b| b == 0).unwrap_or(slice.len());
                    Some(String::from_utf8_lossy(&slice[..end]).into_owned())
                } else {
                    None
                };
                if text.is_some() {
                    *ptr = text;
                }
            }
        }
        return LRESULT(1);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

fn query_tc_path_via_copydata(tc_hwnd: HWND) -> Option<String> {
    if !ensure_tc_recv_window_class() {
        return None;
    }
    let hinst = unsafe { GetModuleHandleW(None).ok()? };
    let cls = to_wide("FolderHopTcCopyDataRecv");
    let recv_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(cls.as_ptr()),
            PCWSTR::null(),
            Default::default(),
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            None,
            hinst,
            None,
        )
        .ok()?
    };
    if recv_hwnd.0.is_null() {
        return None;
    }

    let _ = unsafe { ChangeWindowMessageFilterEx(recv_hwnd, WM_COPYDATA, MSGFLT_ALLOW, None) };

    let mut reply: Option<String> = None;
    unsafe {
        SetWindowLongPtrW(
            recv_hwnd,
            GWLP_USERDATA,
            (&mut reply as *mut Option<String>) as isize,
        );
    }

    let mut cmd = *b"SP\0";
    let mut cds = CopyDataStruct {
        dw_data: TC_COPYDATA_GW,
        cb_data: cmd.len() as u32,
        lp_data: cmd.as_mut_ptr() as *mut std::ffi::c_void,
    };
    let _ = send_msg_timeout(
        tc_hwnd,
        WM_COPYDATA,
        WPARAM(recv_hwnd.0 as usize),
        LPARAM(&mut cds as *mut CopyDataStruct as isize),
    );

    unsafe {
        SetWindowLongPtrW(recv_hwnd, GWLP_USERDATA, 0);
        let _ = DestroyWindow(recv_hwnd);
    }
    reply
}

fn query_tc_path_via_child_panels(tc_hwnd: HWND) -> Option<String> {
    struct PanelCandidate {
        center_x: i32,
        text: String,
    }

    unsafe extern "system" fn collect_panel(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd).as_bool() && get_class_name(hwnd) == "TPathPanel" {
            if let Some(text) = read_window_text_timeout(hwnd) {
                let mut rc = RECT::default();
                let center_x = if GetWindowRect(hwnd, &mut rc).is_ok() {
                    (rc.left + rc.right) / 2
                } else {
                    0
                };
                let list = &mut *(lparam.0 as *mut Vec<PanelCandidate>);
                list.push(PanelCandidate { center_x, text });
            }
        }
        BOOL(1)
    }

    let mut panels: Vec<PanelCandidate> = Vec::new();
    unsafe {
        let _ = EnumChildWindows(
            tc_hwnd,
            Some(collect_panel),
            LPARAM(&mut panels as *mut Vec<PanelCandidate> as isize),
        );
    }
    if panels.is_empty() {
        return None;
    }
    if panels.len() == 1 {
        return Some(panels.remove(0).text);
    }

    let tid = unsafe { GetWindowThreadProcessId(tc_hwnd, None) };
    if tid != 0 {
        let mut gti = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if unsafe { GetGUIThreadInfo(tid, &mut gti).is_ok() } && !gti.hwndFocus.0.is_null() {
            let mut rc = RECT::default();
            if unsafe { GetWindowRect(gti.hwndFocus, &mut rc).is_ok() } {
                let focus_x = (rc.left + rc.right) / 2;
                panels.sort_by_key(|p| (p.center_x - focus_x).abs());
            }
        }
    }
    panels.into_iter().next().map(|p| p.text)
}

unsafe fn extract_explorer_path(web: &IWebBrowserApp) -> Option<PathBuf> {
    if let Some(path) = extract_path_via_shell_browser(web) {
        return Some(path);
    }
    if let Ok(url) = web.LocationURL() {
        let s = url.to_string();
        if !s.is_empty() {
            return decode_file_url(&s);
        }
    }
    None
}

unsafe fn extract_path_via_shell_browser(web: &IWebBrowserApp) -> Option<PathBuf> {
    let sp: IServiceProvider = web.cast().ok()?;
    let browser: IShellBrowser = sp.QueryService(&SID_STopLevelBrowser).ok()?;
    let view = browser.QueryActiveShellView().ok()?;
    let folder_view: IFolderView = view.cast().ok()?;
    let persist: IPersistFolder2 = folder_view.GetFolder().ok()?;
    let pidl = persist.GetCurFolder().ok()?;

    let mut buf = [0u16; MAX_PATH as usize * 4];
    let ok = SHGetPathFromIDListEx(pidl, &mut buf, GPFIDL_DEFAULT).as_bool();
    CoTaskMemFree(Some(pidl as *const _));

    if !ok {
        return None;
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    if len == 0 {
        return None;
    }
    let s = String::from_utf16_lossy(&buf[..len]);
    Some(PathBuf::from(s))
}

fn is_valid_filesystem_dir(path: &Path) -> bool {
    let s = path.to_string_lossy();
    if s.is_empty() {
        return false;
    }
    // Reject shell namespace GUID paths (`::{...}`) and require a local drive or UNC path.
    let bytes = s.as_bytes();
    let is_drive = bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':';
    let is_unc = s.starts_with(r"\\");
    if !(is_drive || is_unc) {
        return false;
    }
    path.is_dir()
}

/// Decodes an Explorer `LocationURL` (`file:///C:/...` or `file://server/share/...`) into a `PathBuf`.
pub fn decode_file_url(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let raw_path = if let Some(local) = rest.strip_prefix('/') {
        // file:///C:/Users/... -> C:/Users/...
        local.replace('/', "\\")
    } else {
        // file://server/share/... -> \\server\share\...
        format!(r"\\{}", rest.replace('/', "\\"))
    };

    let decoded = percent_decode_utf8(&raw_path)?;
    if decoded.is_empty() {
        return None;
    }
    Some(PathBuf::from(decoded))
}

fn percent_decode_utf8(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h = from_hex(bytes[i + 1]);
            let l = from_hex(bytes[i + 2]);
            if let (Some(hi), Some(lo)) = (h, l) {
                out.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).ok()
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

    #[test]
    fn decode_local_and_unc_file_urls() {
        assert_eq!(
            decode_file_url("file:///C:/Users/Test/My%20Docs/%E4%B8%AD%E6%96%87"),
            Some(PathBuf::from(r"C:\Users\Test\My Docs\中文"))
        );
        assert_eq!(
            decode_file_url("file://wsl.localhost/Ubuntu/home/user"),
            Some(PathBuf::from(r"\\wsl.localhost\Ubuntu\home\user"))
        );
        assert_eq!(decode_file_url("https://example.com"), None);
    }

    #[test]
    fn shell_windows_com_smoke_test() {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let paths = get_all_explorer_paths();
            // Every returned path (if Explorer windows happen to be open) must be a real directory.
            for path in paths.values() {
                assert!(path.is_dir(), "Unexpected non-directory: {:?}", path);
            }
            if hr.is_ok() {
                CoUninitialize();
            }
        }
    }

    #[test]
    fn parse_tc_paths_and_filter_masks() {
        assert_eq!(
            parse_tc_raw_path(r"C:\*.*", true),
            Some(PathBuf::from(r"C:\"))
        );
        assert_eq!(
            parse_tc_raw_path(r"D:\work\quickpos\*.*", true),
            Some(PathBuf::from(r"D:\work\quickpos"))
        );
        assert_eq!(
            parse_tc_raw_path(r"D:\work\*.rs;*.toml>", true),
            Some(PathBuf::from(r"D:\work"))
        );
        assert_eq!(
            parse_tc_raw_path(r"\\server\share\dir\*.*", true),
            Some(PathBuf::from(r"\\server\share\dir"))
        );
        assert_eq!(
            parse_tc_raw_path(r"D:\work\quickpos\", false),
            Some(PathBuf::from(r"D:\work\quickpos"))
        );
        assert_eq!(parse_tc_raw_path(r"\\\Plugins\SFTP\*.*", true), None);
        assert_eq!(parse_tc_raw_path("0:/var/log/*.*", true), None);
        assert_eq!(parse_tc_raw_path("Search result:", true), None);
        assert_eq!(parse_tc_raw_path("", false), None);
    }

    #[test]
    fn resolve_tc_archive_fallback_and_nonexistent_rejection() {
        let is_dir = |p: &Path| {
            matches!(
                p.to_str(),
                Some(r"D:\") | Some(r"D:\docs") | Some(r"D:\work")
            )
        };
        let is_file = |p: &Path| matches!(p.to_str(), Some(r"D:\docs\archive.zip"));

        assert_eq!(
            resolve_tc_filesystem_dir_with(Path::new(r"D:\work"), is_dir, is_file),
            Some(PathBuf::from(r"D:\work"))
        );
        assert_eq!(
            resolve_tc_filesystem_dir_with(
                Path::new(r"D:\docs\archive.zip\sub\dir"),
                is_dir,
                is_file
            ),
            Some(PathBuf::from(r"D:\docs"))
        );
        assert_eq!(
            resolve_tc_filesystem_dir_with(Path::new(r"D:\docs\archive.zip"), is_dir, is_file),
            Some(PathBuf::from(r"D:\docs"))
        );
        assert_eq!(
            resolve_tc_filesystem_dir_with(Path::new(r"D:\missing\sub"), is_dir, is_file),
            None
        );
        assert_eq!(
            resolve_tc_filesystem_dir_with(Path::new(r"\\\Plugins\Virtual"), is_dir, is_file),
            None
        );
    }
}
