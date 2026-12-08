use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, OnceLock, RwLock};
use std::time::Instant;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetForegroundWindow, GetLastActivePopup, IsWindow, IsWindowVisible,
    SetWindowsHookExW, UnhookWindowsHookEx, EVENT_SYSTEM_FOREGROUND, HHOOK, KBDLLHOOKSTRUCT,
    WH_KEYBOARD_LL, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_KEYDOWN, WM_SYSKEYDOWN,
};

use crate::config::{HotkeySpec, RuntimeConfig};
use crate::dialog;
use crate::i18n::{self, fmt1, Lang};
use crate::log;
use crate::terminal;
use crate::winutil::{get_class_name, get_root_window, is_bypass_modifier_down, is_key_down};

const LLKHF_INJECTED: u32 = 0x0000_0010;
const COOLDOWN_MS: u64 = 350;

/// Work item dispatched from hooks to the STA worker thread.
#[derive(Debug, Clone)]
pub enum JumpJob {
    Hotkey {
        target_hwnd: isize,
        is_terminal: bool,
        hotkey: HotkeySpec,
    },
    ReturnSwitch {
        dialog: isize,
        explorer: isize,
    },
}

/// Shared coordination state accessed by the hook callbacks, tray UI, and worker thread.
pub struct SharedState {
    pub config: RwLock<RuntimeConfig>,
    pub paused: AtomicBool,
    pub is_switching: AtomicBool,
    pub recording_hotkey: AtomicBool,
    last_switch_ms: AtomicU64,
    pending_explorer: AtomicIsize,
    job_tx: mpsc::Sender<JumpJob>,
    start_instant: Instant,
}

impl SharedState {
    pub fn new(config: RuntimeConfig, job_tx: mpsc::Sender<JumpJob>) -> Self {
        Self {
            config: RwLock::new(config),
            paused: AtomicBool::new(false),
            is_switching: AtomicBool::new(false),
            recording_hotkey: AtomicBool::new(false),
            last_switch_ms: AtomicU64::new(0),
            pending_explorer: AtomicIsize::new(0),
            job_tx,
            start_instant: Instant::now(),
        }
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.start_instant.elapsed().as_millis() as u64 + 1
    }

    pub fn mark_switch_finished(&self) {
        self.last_switch_ms.store(self.elapsed_ms(), Ordering::Release);
    }

    pub fn is_in_cooldown(&self) -> bool {
        let last = self.last_switch_ms.load(Ordering::Acquire);
        if last == 0 {
            return false;
        }
        self.elapsed_ms().saturating_sub(last) < COOLDOWN_MS
    }
}

static GLOBAL_STATE: OnceLock<Arc<SharedState>> = OnceLock::new();

/// RAII handle that unhooks the keyboard and WinEvent hooks when dropped.
pub struct HookGuard {
    kbd_hook: HHOOK,
    event_hook: HWINEVENTHOOK,
}

impl Drop for HookGuard {
    fn drop(&mut self) {
        unsafe {
            if !self.kbd_hook.is_invalid() {
                let _ = UnhookWindowsHookEx(self.kbd_hook);
            }
            if !self.event_hook.is_invalid() {
                let _ = UnhookWinEvent(self.event_hook);
            }
        }
    }
}

/// Installs the global low-level keyboard hook and foreground WinEvent hook.
pub fn install_hooks(state: Arc<SharedState>, lang: Lang) -> Result<HookGuard, String> {
    let _ = GLOBAL_STATE.set(state);
    let strs = i18n::strings(lang);

    let kbd_hook = unsafe {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), None, 0)
            .map_err(|e| fmt1(&strs.err_install_kbd_hook, "{err}", &e.to_string()))?
    };

    let event_hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if event_hook.is_invalid() {
        unsafe {
            let _ = UnhookWindowsHookEx(kbd_hook);
        }
        return Err(strs.err_install_event_hook.clone());
    }

    Ok(HookGuard {
        kbd_hook,
        event_hook,
    })
}

unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    if msg != WM_KEYDOWN && msg != WM_SYSKEYDOWN {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let kb = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
    if (kb.flags.0 & LLKHF_INJECTED) != 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let Some(state) = GLOBAL_STATE.get() else {
        return CallNextHookEx(None, code, wparam, lparam);
    };

    if state.paused.load(Ordering::Acquire)
        || state.is_switching.load(Ordering::Acquire)
        || state.recording_hotkey.load(Ordering::Acquire)
    {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let Ok(cfg_guard) = state.config.try_read() else {
        return CallNextHookEx(None, code, wparam, lparam);
    };
    let hotkey = cfg_guard.hotkey;
    drop(cfg_guard);

    if !matches_hotkey(kb.vkCode, &hotkey) {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let fg = GetForegroundWindow();
    if fg.0.is_null() {
        return CallNextHookEx(None, code, wparam, lparam);
    }
    let root = get_root_window(fg);
    let root_cls = get_class_name(root);

    if dialog::is_file_dialog(root) {
        log::info(&format!(
            "Hotkey matched file dialog hwnd=0x{:x} class='{}'",
            root.0 as isize, root_cls
        ));
        let _ = state.job_tx.send(JumpJob::Hotkey {
            target_hwnd: root.0 as isize,
            is_terminal: false,
            hotkey,
        });
        return LRESULT(1);
    }

    if terminal::is_terminal_window(root) {
        log::info(&format!(
            "Hotkey matched terminal hwnd=0x{:x} class='{}'",
            root.0 as isize, root_cls
        ));
        let _ = state.job_tx.send(JumpJob::Hotkey {
            target_hwnd: root.0 as isize,
            is_terminal: true,
            hotkey,
        });
        return LRESULT(1);
    }

    log::debug(&format!(
        "Hotkey pressed on non-target hwnd=0x{:x} class='{}'; passing through.",
        root.0 as isize, root_cls
    ));
    CallNextHookEx(None, code, wparam, lparam)
}

fn matches_hotkey(vk: u32, spec: &HotkeySpec) -> bool {
    if vk != spec.vk {
        return false;
    }
    let ctrl_down = is_key_down(VK_CONTROL.0);
    let alt_down = is_key_down(VK_MENU.0);
    let shift_down = is_key_down(VK_SHIFT.0);
    let win_down = is_key_down(VK_LWIN.0) || is_key_down(VK_RWIN.0);

    ctrl_down == spec.ctrl
        && alt_down == spec.alt
        && shift_down == spec.shift
        && win_down == spec.win
}

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND || hwnd.0.is_null() || !IsWindow(hwnd).as_bool() {
        return;
    }
    let Some(state) = GLOBAL_STATE.get() else {
        return;
    };

    let root = get_root_window(hwnd);
    let cls = get_class_name(root);

    // Keep pending Explorer state across transient taskbar / alt-tab / shell overlays.
    if is_transient_shell_window(&cls) {
        return;
    }

    if crate::explorer::is_supported_file_manager_class(&cls) {
        let Ok(cfg_guard) = state.config.try_read() else {
            return;
        };
        let click_to_switch = cfg_guard.app.click_to_switch;
        let bypass = cfg_guard.bypass_modifier;
        drop(cfg_guard);

        if state.paused.load(Ordering::Acquire)
            || state.is_switching.load(Ordering::Acquire)
            || !click_to_switch
            || is_bypass_modifier_down(bypass)
        {
            log::debug(&format!(
                "File manager focus 0x{:x} ('{}') cleared pending_explorer (paused={}, switching={}, click_to_switch={}).",
                root.0 as isize,
                cls,
                state.paused.load(Ordering::Acquire),
                state.is_switching.load(Ordering::Acquire),
                click_to_switch
            ));
            state.pending_explorer.store(0, Ordering::Release);
        } else {
            log::debug(&format!(
                "File manager focus recorded pending_explorer=0x{:x} ('{}').",
                root.0 as isize,
                cls
            ));
            state
                .pending_explorer
                .store(root.0 as isize, Ordering::Release);
        }
        return;
    }

    if cls == "#32770" {
        let exp_raw = state.pending_explorer.swap(0, Ordering::AcqRel);
        if exp_raw == 0 {
            return;
        }
        if state.paused.load(Ordering::Acquire)
            || state.is_switching.load(Ordering::Acquire)
            || state.is_in_cooldown()
        {
            log::debug("Dialog #32770 return-sync skipped (paused/switching/cooldown).");
            return;
        }

        let Ok(cfg_guard) = state.config.try_read() else {
            return;
        };
        let click_to_switch = cfg_guard.app.click_to_switch;
        let bypass = cfg_guard.bypass_modifier;
        drop(cfg_guard);

        if !click_to_switch || is_bypass_modifier_down(bypass) {
            log::debug("Dialog #32770 return-sync skipped (disabled or bypass modifier held).");
            return;
        }

        log::debug(&format!(
            "Dialog #32770 focus queued ReturnSwitch: dlg=0x{:x} exp=0x{:x}",
            root.0 as isize, exp_raw
        ));
        let _ = state.job_tx.send(JumpJob::ReturnSwitch {
            dialog: root.0 as isize,
            explorer: exp_raw,
        });
        return;
    }

    // Returning to a modal dialog via its owner window (e.g. taskbar click) briefly activates the
    // owner before the #32770 popup receives focus; preserve pending_explorer across that hop.
    if state.pending_explorer.load(Ordering::Acquire) != 0 {
        let popup = GetLastActivePopup(root);
        if !popup.0.is_null()
            && popup != root
            && IsWindowVisible(popup).as_bool()
            && get_class_name(popup) == "#32770"
        {
            log::debug(&format!(
                "Owner window 0x{:x} ('{}') has active #32770 popup 0x{:x}; preserving pending_explorer.",
                root.0 as isize,
                cls,
                popup.0 as isize
            ));
            return;
        }
    }

    // Switching to any other window (Desktop, terminal, another app) clears pending_explorer.
    state.pending_explorer.store(0, Ordering::Release);
}

fn is_transient_shell_window(cls: &str) -> bool {
    matches!(
        cls,
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "MultitaskingViewFrame"
            | "NotifyIconOverflowWindow"
            | "TaskListThumbnailWnd"
            | "XamlExplorerHostIslandWindow"
            | "ForegroundStaging"
    )
}
