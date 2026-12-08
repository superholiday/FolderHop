use std::sync::atomic::Ordering;
use std::sync::{Arc, OnceLock};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIIF_ERROR, NIIF_INFO, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    GetCursorPos, LoadIconW, LoadImageW, PostMessageW, PostQuitMessage, RegisterClassW,
    RegisterWindowMessageW, SetForegroundWindow, TrackPopupMenu, HICON, IDI_APPLICATION,
    IMAGE_ICON, LR_DEFAULTCOLOR, LR_SHARED, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR,
    MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND,
    WM_CONTEXTMENU, WM_DESTROY, WM_LBUTTONDBLCLK, WM_NULL, WM_RBUTTONUP, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::autostart;
use crate::config;
use crate::hook::SharedState;
use crate::i18n::{self, fmt1, Lang, LangSetting};
use crate::log;
use crate::winutil::{find_existing_settings_window, force_foreground, to_wide};

const WM_TRAY_CALLBACK: u32 = WM_APP + 1;
pub const WM_APP_RELOAD_CONFIG: u32 = WM_APP + 2;
pub const WM_APP_SET_RECORDING: u32 = WM_APP + 3;

const TRAY_ICON_ID: u32 = 1;

const IDM_TITLE: usize = 1000;
const IDM_OPEN_SETTINGS: usize = 1001;
const IDM_TOGGLE_PAUSE: usize = 1002;
const IDM_TOGGLE_CLICK_SWITCH: usize = 1003;
const IDM_TOGGLE_AUTOSTART: usize = 1004;
const IDM_EXIT: usize = 1005;

const IDM_LANG_AUTO: usize = 2000;
const IDM_LANG_BASE: usize = 2001;

struct TrayContext {
    state: Arc<SharedState>,
    taskbar_created_msg: u32,
}

static TRAY_CTX: OnceLock<TrayContext> = OnceLock::new();

/// Creates the hidden message window and registers the FolderHop system tray icon.
pub fn init_tray(state: Arc<SharedState>, lang: Lang) -> Result<HWND, String> {
    let strs = i18n::strings(lang);
    let taskbar_msg = unsafe { RegisterWindowMessageW(PCWSTR(to_wide("TaskbarCreated").as_ptr())) };
    let _ = TRAY_CTX.set(TrayContext {
        state,
        taskbar_created_msg: taskbar_msg,
    });

    let hinstance = unsafe {
        GetModuleHandleW(None)
            .map_err(|e| fmt1(&strs.err_tray_module_handle, "{err}", &e.to_string()))?
    };
    let class_name = to_wide("FolderHopHiddenWindow");

    let wc = WNDCLASSW {
        lpfnWndProc: Some(tray_wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };
    unsafe {
        if RegisterClassW(&wc) == 0 {
            return Err(strs.err_tray_register_class.clone());
        }
    }

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("FolderHop").as_ptr()),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            hinstance,
            None,
        )
        .map_err(|e| fmt1(&strs.err_tray_create_window, "{err}", &e.to_string()))?
    };

    add_tray_icon(hwnd);
    Ok(hwnd)
}

/// Removes the tray icon and destroys the hidden window cleanly.
pub fn cleanup_tray(hwnd: HWND) {
    remove_tray_icon(hwnd);
    if !hwnd.0.is_null() {
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }
}

fn active_lang(state: &SharedState) -> Lang {
    state
        .config
        .read()
        .map(|c| c.lang)
        .unwrap_or_else(|_| i18n::detect_system_lang())
}

fn load_app_icon() -> HICON {
    unsafe {
        if let Ok(hmod) = GetModuleHandleW(None) {
            if let Ok(handle) = LoadImageW(
                hmod,
                PCWSTR(1usize as *const u16),
                IMAGE_ICON,
                0,
                0,
                LR_DEFAULTCOLOR | LR_SHARED,
            ) {
                if !handle.0.is_null() {
                    return HICON(handle.0);
                }
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

fn build_tooltip(state: &SharedState) -> String {
    let paused = state.paused.load(Ordering::Acquire);
    let (hotkey, lang) = state
        .config
        .try_read()
        .map(|c| (c.app.hotkey.clone(), c.lang))
        .unwrap_or_else(|_| ("Ctrl+G".to_string(), i18n::detect_system_lang()));
    let strs = i18n::strings(lang);
    let tpl = if paused {
        &strs.tooltip_paused
    } else {
        &strs.tooltip_running
    };
    fmt1(tpl, "{hotkey}", &hotkey)
}

fn set_nid_tip(nid: &mut NOTIFYICONDATAW, tip: &str) {
    let wide = to_wide(tip);
    let max_len = nid.szTip.len().saturating_sub(1);
    let count = wide.len().min(max_len);
    nid.szTip.fill(0);
    nid.szTip[..count].copy_from_slice(&wide[..count]);
}

fn add_tray_icon(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY_CALLBACK,
        hIcon: load_app_icon(),
        ..Default::default()
    };
    let tip = TRAY_CTX
        .get()
        .map(|ctx| build_tooltip(&ctx.state))
        .unwrap_or_else(|| "FolderHop".to_string());
    set_nid_tip(&mut nid, &tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn update_tray_tooltip(hwnd: HWND) {
    let Some(ctx) = TRAY_CTX.get() else {
        return;
    };
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_TIP,
        ..Default::default()
    };
    set_nid_tip(&mut nid, &build_tooltip(&ctx.state));
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        ..Default::default()
    };
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn show_balloon(hwnd: HWND, title: &str, message: &str, is_error: bool) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ICON_ID,
        uFlags: NIF_INFO,
        dwInfoFlags: if is_error { NIIF_ERROR } else { NIIF_INFO },
        ..Default::default()
    };

    let t_wide = to_wide(title);
    let t_len = t_wide.len().min(nid.szInfoTitle.len().saturating_sub(1));
    nid.szInfoTitle[..t_len].copy_from_slice(&t_wide[..t_len]);

    let m_wide = to_wide(message);
    let m_len = m_wide.len().min(nid.szInfo.len().saturating_sub(1));
    nid.szInfo[..m_len].copy_from_slice(&m_wide[..m_len]);

    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

fn open_settings_window() {
    if let Some(existing) = find_existing_settings_window() {
        force_foreground(existing);
        return;
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).arg("--settings").spawn();
    }
}

fn show_context_menu(hwnd: HWND, ctx: &TrayContext) {
    let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
        return;
    };

    let paused = ctx.state.paused.load(Ordering::Acquire);
    let (click_switch, hotkey_label, lang_setting, lang) = ctx
        .state
        .config
        .read()
        .map(|c| {
            (
                c.app.click_to_switch,
                c.app.hotkey.clone(),
                c.lang_setting,
                c.lang,
            )
        })
        .unwrap_or_else(|_| {
            (
                true,
                "Ctrl+G".to_string(),
                LangSetting::Auto,
                i18n::detect_system_lang(),
            )
        });
    let strs = i18n::strings(lang);
    let autostart_on = autostart::is_autostart_enabled();

    unsafe {
        let header = to_wide(&format!(
            "FolderHop v{} ({hotkey_label})",
            env!("CARGO_PKG_VERSION")
        ));
        let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, IDM_TITLE, PCWSTR(header.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let settings_label = to_wide(&strs.menu_settings);
        let _ = AppendMenuW(
            menu,
            MF_STRING,
            IDM_OPEN_SETTINGS,
            PCWSTR(settings_label.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let pause_label = to_wide(if paused {
            &strs.menu_resume
        } else {
            &strs.menu_pause
        });
        let _ = AppendMenuW(
            menu,
            MF_STRING | if paused { MF_CHECKED } else { MF_UNCHECKED },
            IDM_TOGGLE_PAUSE,
            PCWSTR(pause_label.as_ptr()),
        );

        let click_label = to_wide(&strs.menu_return_sync);
        let _ = AppendMenuW(
            menu,
            MF_STRING | if click_switch { MF_CHECKED } else { MF_UNCHECKED },
            IDM_TOGGLE_CLICK_SWITCH,
            PCWSTR(click_label.as_ptr()),
        );

        let auto_label = to_wide(&strs.menu_autostart);
        let _ = AppendMenuW(
            menu,
            MF_STRING | if autostart_on { MF_CHECKED } else { MF_UNCHECKED },
            IDM_TOGGLE_AUTOSTART,
            PCWSTR(auto_label.as_ptr()),
        );

        if let Ok(lang_menu) = CreatePopupMenu() {
            let auto_lang_label = to_wide(&strs.menu_lang_auto);
            let _ = AppendMenuW(
                lang_menu,
                MF_STRING
                    | if lang_setting == LangSetting::Auto {
                        MF_CHECKED
                    } else {
                        MF_UNCHECKED
                    },
                IDM_LANG_AUTO,
                PCWSTR(auto_lang_label.as_ptr()),
            );
            let _ = AppendMenuW(lang_menu, MF_SEPARATOR, 0, PCWSTR::null());

            for (idx, &item_lang) in Lang::ALL.iter().enumerate() {
                let label = to_wide(item_lang.native_name());
                let checked = lang_setting == LangSetting::Fixed(item_lang);
                let _ = AppendMenuW(
                    lang_menu,
                    MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED },
                    IDM_LANG_BASE + idx,
                    PCWSTR(label.as_ptr()),
                );
            }

            let lang_root_label = to_wide(&strs.menu_language);
            let _ = AppendMenuW(
                menu,
                MF_POPUP | MF_STRING,
                lang_menu.0 as usize,
                PCWSTR(lang_root_label.as_ptr()),
            );
        }

        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());

        let exit_label = to_wide(&strs.menu_exit);
        let _ = AppendMenuW(menu, MF_STRING, IDM_EXIT, PCWSTR(exit_label.as_ptr()));

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

fn handle_menu_command(hwnd: HWND, cmd: usize, ctx: &TrayContext) {
    let lang = active_lang(&ctx.state);
    let strs = i18n::strings(lang);

    match cmd {
        IDM_OPEN_SETTINGS => {
            log::info("Tray menu: opening settings window.");
            open_settings_window();
        }
        IDM_TOGGLE_PAUSE => {
            let was_paused = ctx.state.paused.fetch_xor(true, Ordering::AcqRel);
            log::info(&format!("Tray menu: paused={}", !was_paused));
            update_tray_tooltip(hwnd);
            let msg = if was_paused {
                &strs.balloon_resumed
            } else {
                &strs.balloon_paused
            };
            show_balloon(hwnd, "FolderHop", msg, false);
        }
        IDM_TOGGLE_CLICK_SWITCH => {
            let updated_app = {
                let mut guard = ctx.state.config.write().unwrap();
                guard.app.click_to_switch = !guard.app.click_to_switch;
                guard.app.clone()
            };
            log::info(&format!(
                "Tray menu: click_to_switch={}",
                updated_app.click_to_switch
            ));
            let cfg_path = config::config_path();
            if let Err(e) = config::save_config(&cfg_path, &updated_app, lang) {
                log::warn(&format!("Failed to save config from tray: {e}"));
                show_balloon(hwnd, &strs.balloon_save_config_failed, &e, true);
            }
        }
        IDM_TOGGLE_AUTOSTART => {
            let target = !autostart::is_autostart_enabled();
            if let Err(e) = autostart::set_autostart(target, lang) {
                log::warn(&format!("Failed to set autostart={target}: {e}"));
                show_balloon(hwnd, &strs.balloon_autostart_failed, &e, true);
            } else {
                log::info(&format!("Tray menu: autostart={target}"));
                let msg = if target {
                    &strs.balloon_autostart_enabled
                } else {
                    &strs.balloon_autostart_disabled
                };
                show_balloon(hwnd, "FolderHop", msg, false);
            }
        }
        IDM_LANG_AUTO => {
            apply_language_choice(hwnd, ctx, LangSetting::Auto);
        }
        x if x >= IDM_LANG_BASE && x < IDM_LANG_BASE + Lang::ALL.len() => {
            let chosen = Lang::ALL[x - IDM_LANG_BASE];
            apply_language_choice(hwnd, ctx, LangSetting::Fixed(chosen));
        }
        IDM_EXIT => {
            remove_tray_icon(hwnd);
            unsafe {
                PostQuitMessage(0);
            }
        }
        _ => {}
    }
}

fn apply_language_choice(hwnd: HWND, ctx: &TrayContext, setting: LangSetting) {
    let resolved = setting.resolve();
    let updated_app = {
        let mut guard = ctx.state.config.write().unwrap();
        guard.lang_setting = setting;
        guard.lang = resolved;
        guard.app.language = setting.as_config_str().to_string();
        guard.app.clone()
    };
    update_tray_tooltip(hwnd);
    let cfg_path = config::config_path();
    if let Err(e) = config::save_config(&cfg_path, &updated_app, resolved) {
        let strs = i18n::strings(resolved);
        show_balloon(hwnd, &strs.balloon_save_config_failed, &e, true);
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(ctx) = TRAY_CTX.get() {
        if msg == ctx.taskbar_created_msg && ctx.taskbar_created_msg != 0 {
            add_tray_icon(hwnd);
            return LRESULT(0);
        }

        if msg == WM_APP_RELOAD_CONFIG {
            let path = config::config_path();
            let fallback = i18n::detect_system_lang();
            match config::load_or_create(&path, fallback) {
                Ok((_app, runtime)) => {
                    log::info(&format!(
                        "Config reloaded: hotkey='{}', click_to_switch={}, bypass_modifier={:?}, lang={:?}",
                        runtime.app.hotkey,
                        runtime.app.click_to_switch,
                        runtime.bypass_modifier,
                        runtime.lang
                    ));
                    {
                        let mut guard = ctx.state.config.write().unwrap();
                        *guard = runtime;
                    }
                    update_tray_tooltip(hwnd);
                }
                Err(e) => {
                    log::warn(&format!("Config reload failed: {e}"));
                    let strs = i18n::strings(active_lang(&ctx.state));
                    show_balloon(hwnd, &strs.balloon_config_reload_failed, &e, true);
                }
            }
            return LRESULT(0);
        }

        if msg == WM_APP_SET_RECORDING {
            ctx.state
                .recording_hotkey
                .store(wparam.0 != 0, Ordering::Release);
            return LRESULT(0);
        }

        if msg == WM_TRAY_CALLBACK {
            let event = (lparam.0 as u32) & 0xFFFF;
            match event {
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    show_context_menu(hwnd, ctx);
                }
                WM_LBUTTONDBLCLK => {
                    open_settings_window();
                }
                _ => {}
            }
            return LRESULT(0);
        }

        if msg == WM_COMMAND {
            let cmd = (wparam.0 & 0xFFFF) as usize;
            handle_menu_command(hwnd, cmd, ctx);
            return LRESULT(0);
        }
    }

    if msg == WM_DESTROY {
        remove_tray_icon(hwnd);
        return LRESULT(0);
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
