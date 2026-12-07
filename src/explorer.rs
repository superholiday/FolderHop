use std::collections::HashMap;
use std::path::{Path, PathBuf};

use windows::core::{Interface, VARIANT};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, MAX_PATH};
use windows::Win32::System::Com::{
    CoCreateInstance, CoTaskMemFree, IServiceProvider, CLSCTX_ALL,
};
use windows::Win32::UI::Shell::{
    IFolderView, IPersistFolder2, IShellBrowser, IShellWindows, IWebBrowserApp,
    SHGetPathFromIDListEx, SID_STopLevelBrowser, ShellWindows, GPFIDL_DEFAULT,
};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, IsWindow, IsWindowVisible};

use crate::winutil::{get_class_name, get_root_window};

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
/// native Explorer window, or `None` if no valid Explorer folder is open.
pub fn get_topmost_explorer_path() -> Option<PathBuf> {
    let paths = get_all_explorer_paths();
    if paths.is_empty() {
        return None;
    }

    struct SearchState<'a> {
        paths: &'a HashMap<isize, PathBuf>,
        found: Option<PathBuf>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut SearchState<'_>);
        if let Some(path) = state.paths.get(&(hwnd.0 as isize)) {
            state.found = Some(path.clone());
            return BOOL(0); // Stop enumeration at the topmost match
        }
        BOOL(1)
    }

    let mut state = SearchState {
        paths: &paths,
        found: None,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut state as *mut _ as isize));
    }
    state.found
}

/// Returns the filesystem path for a specific Explorer window (or child HWND inside it).
pub fn get_explorer_path_for_hwnd(hwnd: HWND) -> Option<PathBuf> {
    let root = get_root_window(hwnd);
    if get_class_name(root) != "CabinetWClass" {
        return None;
    }
    let paths = get_all_explorer_paths();
    paths.get(&(root.0 as isize)).cloned()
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
}
