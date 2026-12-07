use std::path::Path;
use std::time::{Duration, Instant};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, BOOL, HWND, LPARAM, WPARAM};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::System::Threading::{
    AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, VIRTUAL_KEY, VK_CONTROL, VK_LBUTTON, VK_LCONTROL, VK_LMENU, VK_LSHIFT,
    VK_LWIN, VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, BringWindowToTop, EnumWindows, FindWindowW, GetAncestor,
    GetClassNameW, GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, PostMessageW, SetForegroundWindow,
    ShowWindow, ASFW_ANY, GA_ROOT, SW_RESTORE,
};

use crate::config::{BypassModifier, HotkeySpec};

/// Encodes a Rust `&str` into a null-terminated UTF-16 buffer for Win32 APIs.
pub fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Returns the Win32 window class name, or an empty string on failure.
pub fn get_class_name(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 256];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..len as usize])
}

/// Returns the Win32 window title text, or an empty string if empty/unavailable.
pub fn get_window_text(hwnd: HWND) -> String {
    if hwnd.0.is_null() {
        return String::new();
    }
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; len as usize + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    if copied <= 0 {
        return String::new();
    }
    String::from_utf16_lossy(&buf[..copied as usize])
}

/// Resolves the top-level root ancestor window for `hwnd`.
pub fn get_root_window(hwnd: HWND) -> HWND {
    if hwnd.0.is_null() {
        return hwnd;
    }
    let root = unsafe { GetAncestor(hwnd, GA_ROOT) };
    if root.0.is_null() {
        hwnd
    } else {
        root
    }
}

/// Returns the lowercase executable filename (e.g. `"windowsterminal.exe"`) for `hwnd`'s process.
pub fn get_process_exe_name(hwnd: HWND) -> Option<String> {
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 {
        return None;
    }
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()? };
    let mut buf = vec![0u16; 1024];
    let mut size = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok()
    };
    let _ = unsafe { CloseHandle(handle) };
    if !ok || size == 0 {
        return None;
    }
    let full = String::from_utf16_lossy(&buf[..size as usize]);
    Path::new(&full)
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_ascii_lowercase())
}

/// Returns true if the given virtual key is currently pressed down.
pub fn is_key_down(vk: u16) -> bool {
    (unsafe { GetAsyncKeyState(vk as i32) } as u16 & 0x8000) != 0
}

/// Returns true if the configured bypass modifier key is currently held down.
pub fn is_bypass_modifier_down(modifier: BypassModifier) -> bool {
    match modifier {
        BypassModifier::Shift => is_key_down(VK_SHIFT.0),
        BypassModifier::Alt => is_key_down(VK_MENU.0),
        BypassModifier::Ctrl => is_key_down(VK_CONTROL.0),
        BypassModifier::None => false,
    }
}

/// Waits briefly for hotkey modifier keys to be released, then emits synthetic key-up
/// events for any still-held modifiers so subsequent `SendInput` / `VK_RETURN` isn't altered.
pub fn wait_and_release_modifiers(hotkey: &HotkeySpec, max_wait_ms: u64) {
    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    while Instant::now() < deadline {
        let ctrl_held = hotkey.ctrl && is_key_down(VK_CONTROL.0);
        let alt_held = hotkey.alt && is_key_down(VK_MENU.0);
        let shift_held = hotkey.shift && is_key_down(VK_SHIFT.0);
        let win_held = hotkey.win && (is_key_down(VK_LWIN.0) || is_key_down(VK_RWIN.0));
        if !(ctrl_held || alt_held || shift_held || win_held) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    let mut inputs = Vec::new();
    let candidate_vks = [
        VK_LCONTROL,
        VK_RCONTROL,
        VK_LMENU,
        VK_RMENU,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_LWIN,
        VK_RWIN,
    ];
    for vk in candidate_vks {
        if is_key_down(vk.0) {
            inputs.push(make_vk_input(vk, true));
        }
    }
    if !inputs.is_empty() {
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Constructs a keyboard `INPUT` event for a virtual key.
pub fn make_vk_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    let flags = if key_up {
        KEYEVENTF_KEYUP
    } else {
        Default::default()
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Sends a key chord such as Alt+D via `SendInput`.
pub fn send_key_chord(modifiers: &[VIRTUAL_KEY], key: VIRTUAL_KEY) {
    let mut inputs = Vec::with_capacity(modifiers.len() * 2 + 2);
    for &m in modifiers {
        inputs.push(make_vk_input(m, false));
    }
    inputs.push(make_vk_input(key, false));
    inputs.push(make_vk_input(key, true));
    for &m in modifiers.iter().rev() {
        inputs.push(make_vk_input(m, true));
    }
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Sends text directly to the active window via `KEYEVENTF_UNICODE` without touching the clipboard.
pub fn send_unicode_text(text: &str) {
    let utf16: Vec<u16> = text.encode_utf16().collect();
    if utf16.is_empty() {
        return;
    }

    // Chunked dispatch avoids overflowing console/terminal input queues on long paths.
    for chunk in utf16.chunks(32) {
        let mut inputs = Vec::with_capacity(chunk.len() * 2);
        for &code in chunk {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: code,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VIRTUAL_KEY(0),
                        wScan: code,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Sends a single Enter (`VK_RETURN`) press-and-release via `SendInput`.
pub fn send_enter() {
    let inputs = [
        make_vk_input(VK_RETURN, false),
        make_vk_input(VK_RETURN, true),
    ];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Waits until all mouse buttons are released or `max_wait_ms` elapses.
/// Returns `false` if a button remains held (e.g. user is dragging a window).
pub fn wait_for_mouse_release(max_wait_ms: u64) -> bool {
    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    loop {
        let down =
            is_key_down(VK_LBUTTON.0) || is_key_down(VK_RBUTTON.0) || is_key_down(VK_MBUTTON.0);
        if !down {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Brings `hwnd` to the foreground reliably across threads, restoring it if minimized.
pub fn force_foreground(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = AllowSetForegroundWindow(ASFW_ANY);
        if SetForegroundWindow(hwnd).as_bool()
            && get_root_window(GetForegroundWindow()) == get_root_window(hwnd)
        {
            return true;
        }

        let fg = GetForegroundWindow();
        let fg_tid = if fg.0.is_null() {
            0
        } else {
            GetWindowThreadProcessId(fg, None)
        };
        let target_tid = GetWindowThreadProcessId(hwnd, None);
        let cur_tid = GetCurrentThreadId();

        let attached_fg = fg_tid != 0 && fg_tid != cur_tid
            && AttachThreadInput(cur_tid, fg_tid, true).as_bool();
        let attached_target = target_tid != 0 && target_tid != cur_tid && target_tid != fg_tid
            && AttachThreadInput(cur_tid, target_tid, true).as_bool();

        let _ = BringWindowToTop(hwnd);
        let _ = SetForegroundWindow(hwnd);

        if attached_target {
            let _ = AttachThreadInput(cur_tid, target_tid, false);
        }
        if attached_fg {
            let _ = AttachThreadInput(cur_tid, fg_tid, false);
        }

        get_root_window(GetForegroundWindow()) == get_root_window(hwnd)
    }
}

/// Returns `true` if Windows is currently configured to use Dark Mode for apps.
pub fn is_windows_dark_theme() -> bool {
    let subkey = to_wide(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value_name = to_wide("AppsUseLightTheme");
    let mut value: u32 = 1;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value_name.as_ptr()),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut std::ffi::c_void),
            Some(&mut size),
        )
    };
    status.is_ok() && value == 0
}

/// Finds an already-open visible FolderHop settings window (excluding the hidden tray window).
pub fn find_existing_settings_window() -> Option<HWND> {
    struct Search {
        found: Option<HWND>,
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let cls = get_class_name(hwnd);
        if cls == "FolderHopHiddenWindow" {
            return BOOL(1);
        }
        if cls == "FolderHopSettingsWindow" {
            let state = &mut *(lparam.0 as *mut Search);
            state.found = Some(hwnd);
            return BOOL(0);
        }
        if let Some(exe) = get_process_exe_name(hwnd) {
            if exe == "folderhop.exe" {
                let state = &mut *(lparam.0 as *mut Search);
                state.found = Some(hwnd);
                return BOOL(0);
            }
        }
        BOOL(1)
    }

    let mut search = Search { found: None };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut search as *mut _ as isize));
    }
    search.found
}

/// Sends a custom `WM_APP` notification to the resident `FolderHopHiddenWindow` daemon.
pub fn notify_daemon_message(msg: u32, wparam: usize) {
    let cls = to_wide("FolderHopHiddenWindow");
    unsafe {
        if let Ok(hwnd) = FindWindowW(PCWSTR(cls.as_ptr()), PCWSTR::null()) {
            if !hwnd.0.is_null() {
                let _ = PostMessageW(hwnd, msg, WPARAM(wparam), LPARAM(0));
            }
        }
    }
}
