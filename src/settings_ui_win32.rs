use std::path::Path;
use std::ptr::{addr_of_mut, null_mut};

use windows::core::PCWSTR;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateFontIndirectW, DeleteObject, GetDC, GetDeviceCaps, GetStockObject, ReleaseDC,
    COLOR_BTNFACE, DEFAULT_GUI_FONT, HBRUSH, HFONT, HGDIOBJ, LOGFONTW, LOGPIXELSX,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Controls::{
    InitCommonControlsEx, ICC_STANDARD_CLASSES, INITCOMMONCONTROLSEX,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU, VK_OEM_3,
    VK_RCONTROL, VK_RETURN, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT, VK_SPACE, VK_TAB,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRectEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageW, GetSystemMetrics, GetWindowLongPtrW, LoadIconW, LoadImageW, MessageBoxW,
    PostQuitMessage, RegisterClassExW, SendMessageW, SetWindowLongPtrW, SetWindowTextW,
    ShowWindow, SystemParametersInfoW, TranslateMessage, GWLP_USERDATA, HICON, IDI_APPLICATION,
    IMAGE_ICON, LR_DEFAULTCOLOR, MB_ICONERROR, MB_OK, MSG, NONCLIENTMETRICSW, SM_CXSCREEN,
    SM_CYSCREEN, SPI_GETNONCLIENTMETRICS, SW_SHOW, SW_SHOWNORMAL,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_KEYDOWN,
    WM_SETFONT, WM_SYSKEYDOWN, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_GROUP,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WS_VSCROLL,
};

use crate::autostart;
use crate::config::{self, AppConfig};
use crate::i18n::{self, Lang, LangSetting};
use crate::tray::{WM_APP_RELOAD_CONFIG, WM_APP_SET_RECORDING};
use crate::winutil::{
    find_existing_settings_window, force_foreground, is_key_down, notify_daemon_message, to_wide,
};

const SETTINGS_WND_CLASS: &str = "FolderHopSettingsWindow";

const ID_GRP_SHORTCUT: isize = 101;
const ID_LBL_HOTKEY: isize = 102;
const ID_BTN_RECORD: isize = 103;
const ID_BTN_RESET: isize = 104;

const ID_GRP_SYNC: isize = 201;
const ID_CHK_SYNC: isize = 202;
const ID_LBL_BYPASS: isize = 203;
const ID_CMB_BYPASS: isize = 204;

const ID_GRP_GENERAL: isize = 301;
const ID_LBL_LANG: isize = 302;
const ID_CMB_LANG: isize = 303;
const ID_CHK_AUTOSTART: isize = 304;

const ID_BTN_OPEN_DIR: isize = 401;
const ID_BTN_DEFAULTS: isize = 402;
const ID_BTN_CANCEL: isize = 403;
const ID_BTN_SAVE: isize = 404;

const BS_PUSHBUTTON_STYLE: u32 = 0x0000_0000;
const BS_DEFPUSHBUTTON_STYLE: u32 = 0x0000_0001;
const BS_AUTOCHECKBOX_STYLE: u32 = 0x0000_0003;
const BS_GROUPBOX_STYLE: u32 = 0x0000_0007;
const SS_LEFT_STYLE: u32 = 0x0000_0000;
const SS_CENTERIMAGE_STYLE: u32 = 0x0000_0200;
const CBS_DROPDOWNLIST_STYLE: u32 = 0x0003;
const CBS_HASSTRINGS_STYLE: u32 = 0x0200;

const BM_GETCHECK_MSG: u32 = 0x00F0;
const BM_SETCHECK_MSG: u32 = 0x00F1;
const BST_UNCHECKED_VAL: usize = 0;
const BST_CHECKED_VAL: usize = 1;

const CB_ADDSTRING_MSG: u32 = 0x0143;
const CB_SETCURSEL_MSG: u32 = 0x014E;
const CB_GETCURSEL_MSG: u32 = 0x0147;
const CB_RESETCONTENT_MSG: u32 = 0x014B;

const BN_CLICKED_CODE: u16 = 0;
const CBN_SELCHANGE_CODE: u16 = 1;

const FW_BOLD_WEIGHT: i32 = 700;

const BYPASS_VALUES: [&str; 4] = ["Shift", "Alt", "Ctrl", "None"];

struct Win32SettingsState {
    hwnd: HWND,
    font_normal: HFONT,
    font_bold: HFONT,
    owns_normal_font: bool,
    owns_bold_font: bool,

    hotkey: String,
    click_to_switch: bool,
    bypass_modifier: String,
    folder_picker_auto_enter: bool,
    lang_setting: LangSetting,
    autostart: bool,
    initial_autostart: bool,
    recording: bool,

    lbl_title: HWND,
    lbl_subtitle: HWND,
    grp_shortcut: HWND,
    lbl_hotkey: HWND,
    btn_record: HWND,
    btn_reset: HWND,
    grp_sync: HWND,
    chk_sync: HWND,
    lbl_bypass: HWND,
    cmb_bypass: HWND,
    grp_general: HWND,
    lbl_lang: HWND,
    cmb_lang: HWND,
    chk_autostart: HWND,
    btn_open_dir: HWND,
    btn_defaults: HWND,
    btn_cancel: HWND,
    btn_save: HWND,
}

impl Win32SettingsState {
    fn preview_lang(&self) -> Lang {
        self.lang_setting.resolve()
    }

    fn set_recording(&mut self, active: bool) {
        if self.recording != active {
            self.recording = active;
            notify_daemon_message(WM_APP_SET_RECORDING, usize::from(active));
            self.update_record_button_text();
        }
    }

    fn update_record_button_text(&self) {
        let strs = i18n::strings(self.preview_lang());
        let text = if self.recording {
            strs.settings_hotkey_recording.clone()
        } else {
            format!("{}  ({})", self.hotkey, strs.settings_hotkey_hint)
        };
        set_control_text(self.btn_record, &text);
    }

    fn populate_bypass_combo(&self) {
        let strs = i18n::strings(self.preview_lang());
        unsafe {
            SendMessageW(self.cmb_bypass, CB_RESETCONTENT_MSG, WPARAM(0), LPARAM(0));
            let mut selected_idx = 0usize;
            for (idx, val) in BYPASS_VALUES.iter().enumerate() {
                let label = if *val == "None" {
                    strs.settings_bypass_none.as_str()
                } else {
                    *val
                };
                let wide = to_wide(label);
                SendMessageW(
                    self.cmb_bypass,
                    CB_ADDSTRING_MSG,
                    WPARAM(0),
                    LPARAM(wide.as_ptr() as isize),
                );
                if self.bypass_modifier.eq_ignore_ascii_case(val) {
                    selected_idx = idx;
                }
            }
            SendMessageW(self.cmb_bypass, CB_SETCURSEL_MSG, WPARAM(selected_idx), LPARAM(0));
        }
    }

    fn populate_lang_combo(&self) {
        let strs = i18n::strings(self.preview_lang());
        unsafe {
            SendMessageW(self.cmb_lang, CB_RESETCONTENT_MSG, WPARAM(0), LPARAM(0));
            let auto_wide = to_wide(&strs.menu_lang_auto);
            SendMessageW(
                self.cmb_lang,
                CB_ADDSTRING_MSG,
                WPARAM(0),
                LPARAM(auto_wide.as_ptr() as isize),
            );
            let mut selected_idx = 0usize;
            for (idx, &lang) in Lang::ALL.iter().enumerate() {
                let wide = to_wide(lang.native_name());
                SendMessageW(
                    self.cmb_lang,
                    CB_ADDSTRING_MSG,
                    WPARAM(0),
                    LPARAM(wide.as_ptr() as isize),
                );
                if self.lang_setting == LangSetting::Fixed(lang) {
                    selected_idx = idx + 1;
                }
            }
            SendMessageW(self.cmb_lang, CB_SETCURSEL_MSG, WPARAM(selected_idx), LPARAM(0));
        }
    }

    fn apply_localization(&self) {
        let strs = i18n::strings(self.preview_lang());
        set_control_text(self.hwnd, &strs.settings_title);
        set_control_text(
            self.lbl_title,
            &format!("FolderHop  v{}", env!("CARGO_PKG_VERSION")),
        );
        set_control_text(self.lbl_subtitle, &strs.settings_subtitle);

        set_control_text(self.grp_shortcut, &strs.settings_section_shortcut);
        set_control_text(self.lbl_hotkey, &strs.settings_hotkey_label);
        self.update_record_button_text();
        set_control_text(self.btn_reset, &strs.settings_hotkey_reset);

        set_control_text(self.grp_sync, &strs.settings_section_sync);
        set_control_text(self.chk_sync, &strs.menu_return_sync);
        set_control_text(self.lbl_bypass, &strs.settings_bypass_label);
        self.populate_bypass_combo();

        set_control_text(self.grp_general, &strs.settings_section_general);
        set_control_text(self.lbl_lang, &strs.settings_language_label);
        self.populate_lang_combo();
        set_control_text(self.chk_autostart, &strs.menu_autostart);

        set_control_text(self.btn_open_dir, &strs.settings_open_config_dir);
        set_control_text(self.btn_defaults, &strs.settings_btn_defaults);
        set_control_text(self.btn_cancel, &strs.settings_btn_cancel);
        set_control_text(self.btn_save, &strs.settings_btn_save);
    }

    fn sync_controls_from_state(&self) {
        unsafe {
            SendMessageW(
                self.chk_sync,
                BM_SETCHECK_MSG,
                WPARAM(if self.click_to_switch {
                    BST_CHECKED_VAL
                } else {
                    BST_UNCHECKED_VAL
                }),
                LPARAM(0),
            );
            SendMessageW(
                self.chk_autostart,
                BM_SETCHECK_MSG,
                WPARAM(if self.autostart {
                    BST_CHECKED_VAL
                } else {
                    BST_UNCHECKED_VAL
                }),
                LPARAM(0),
            );
        }
        self.apply_localization();
    }

    fn read_controls_into_state(&mut self) {
        unsafe {
            self.click_to_switch =
                SendMessageW(self.chk_sync, BM_GETCHECK_MSG, WPARAM(0), LPARAM(0)).0
                    == BST_CHECKED_VAL as isize;
            self.autostart =
                SendMessageW(self.chk_autostart, BM_GETCHECK_MSG, WPARAM(0), LPARAM(0)).0
                    == BST_CHECKED_VAL as isize;

            let bypass_idx =
                SendMessageW(self.cmb_bypass, CB_GETCURSEL_MSG, WPARAM(0), LPARAM(0)).0;
            if bypass_idx >= 0 && (bypass_idx as usize) < BYPASS_VALUES.len() {
                self.bypass_modifier = BYPASS_VALUES[bypass_idx as usize].to_string();
            }

            let lang_idx = SendMessageW(self.cmb_lang, CB_GETCURSEL_MSG, WPARAM(0), LPARAM(0)).0;
            if lang_idx == 0 {
                self.lang_setting = LangSetting::Auto;
            } else if lang_idx > 0 && ((lang_idx - 1) as usize) < Lang::ALL.len() {
                self.lang_setting = LangSetting::Fixed(Lang::ALL[(lang_idx - 1) as usize]);
            }
        }
    }

    fn save_and_close(&mut self) {
        self.read_controls_into_state();
        let target_lang = self.preview_lang();
        let cfg = AppConfig {
            hotkey: self.hotkey.trim().to_string(),
            click_to_switch: self.click_to_switch,
            bypass_modifier: self.bypass_modifier.clone(),
            folder_picker_auto_enter: self.folder_picker_auto_enter,
            language: self.lang_setting.as_config_str().to_string(),
        };

        if let Err(e) = config::validate_config(&cfg, target_lang) {
            show_error(self.hwnd, target_lang, &e);
            return;
        }

        let cfg_path = config::config_path();
        if let Err(e) = config::save_config(&cfg_path, &cfg, target_lang) {
            show_error(self.hwnd, target_lang, &e);
            return;
        }

        if self.autostart != self.initial_autostart {
            if let Err(e) = autostart::set_autostart(self.autostart, target_lang) {
                show_error(self.hwnd, target_lang, &e);
                return;
            }
            self.initial_autostart = self.autostart;
        }

        self.set_recording(false);
        notify_daemon_message(WM_APP_RELOAD_CONFIG, 0);
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }

    fn handle_key_while_recording(&mut self, vk: u32) -> bool {
        if !self.recording {
            return false;
        }
        if is_modifier_vk(vk as u16) {
            return true;
        }

        let ctrl = is_key_down(VK_CONTROL.0);
        let alt = is_key_down(VK_MENU.0);
        let shift = is_key_down(VK_SHIFT.0);
        let win = is_key_down(VK_LWIN.0) || is_key_down(VK_RWIN.0);

        if vk as u16 == VK_ESCAPE.0 && !ctrl && !alt && !shift && !win {
            self.set_recording(false);
            return true;
        }

        let Some(token) = vk_to_token(vk) else {
            return true;
        };

        let candidate = format_recorded_hotkey(ctrl, alt, shift, win, token);
        let lang = self.preview_lang();
        match config::parse_hotkey(&candidate, lang) {
            Ok(_) => {
                self.hotkey = candidate;
                self.set_recording(false);
            }
            Err(err) => {
                show_error(self.hwnd, lang, &err);
            }
        }
        true
    }
}

/// Launches the native Win32 FolderHop settings window (single-instance, Windows 7+ safe).
pub fn run_settings_window() {
    let mutex_name = to_wide(r"Global\FolderHop_Settings_Mutex");
    let mutex = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
    let Ok(mutex_handle) = mutex else {
        return;
    };
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        if let Some(existing) = find_existing_settings_window() {
            force_foreground(existing);
        }
        unsafe {
            let _ = CloseHandle(mutex_handle);
        }
        return;
    }

    unsafe {
        let icc = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES,
        };
        let _ = InitCommonControlsEx(&icc);
    }

    let sys_lang = i18n::detect_system_lang();
    let cfg_path = config::config_path();
    let (app_cfg, runtime_cfg) = match config::load_or_create(&cfg_path, sys_lang) {
        Ok(pair) => pair,
        Err(_) => {
            let def = AppConfig::default();
            let rt = config::validate_config(&def, sys_lang).unwrap();
            (def, rt)
        }
    };
    let initial_autostart = autostart::is_autostart_enabled();

    let hinstance = match unsafe { GetModuleHandleW(None) } {
        Ok(h) => h,
        Err(_) => {
            unsafe {
                let _ = CloseHandle(mutex_handle);
            }
            return;
        }
    };

    let class_name = to_wide(SETTINGS_WND_CLASS);
    let icon = load_app_icon();
    let bg_brush = HBRUSH((COLOR_BTNFACE.0 + 1) as *mut std::ffi::c_void);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(settings_wnd_proc),
        hInstance: hinstance.into(),
        hIcon: icon,
        hIconSm: icon,
        hbrBackground: bg_brush,
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };
    unsafe {
        if RegisterClassExW(&wc) == 0 {
            let _ = CloseHandle(mutex_handle);
            return;
        }
    }

    let dpi = query_system_dpi();
    let sc = |px: i32| -> i32 { (px * dpi + 48) / 96 };

    let client_w = sc(480);
    let client_h = sc(445);
    let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: client_w,
        bottom: client_h,
    };
    unsafe {
        let _ = AdjustWindowRectEx(&mut rect, style, false, Default::default());
    }
    let win_w = rect.right - rect.left;
    let win_h = rect.bottom - rect.top;
    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(win_w);
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) }.max(win_h);
    let pos_x = (screen_w - win_w) / 2;
    let pos_y = (screen_h - win_h) / 2;

    let title_wide = to_wide(&i18n::strings(runtime_cfg.lang).settings_title);
    let hwnd = match unsafe {
        CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title_wide.as_ptr()),
            style,
            pos_x,
            pos_y,
            win_w,
            win_h,
            None,
            None,
            hinstance,
            None,
        )
    } {
        Ok(h) if !h.0.is_null() => h,
        _ => {
            unsafe {
                let _ = CloseHandle(mutex_handle);
            }
            return;
        }
    };

    let (font_normal, owns_normal_font, font_bold, owns_bold_font) = create_ui_fonts();

    let button_cls = to_wide("BUTTON");
    let static_cls = to_wide("STATIC");
    let combo_cls = to_wide("COMBOBOX");

    let mk = |cls: &[u16], ctrl_style: u32, x: i32, y: i32, w: i32, h: i32, id: isize, bold: bool| -> HWND {
        let ctrl = unsafe {
            CreateWindowExW(
                Default::default(),
                PCWSTR(cls.as_ptr()),
                PCWSTR::null(),
                windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE(
                    WS_CHILD.0 | WS_VISIBLE.0 | ctrl_style,
                ),
                sc(x),
                sc(y),
                sc(w),
                sc(h),
                hwnd,
                windows::Win32::UI::WindowsAndMessaging::HMENU(id as *mut std::ffi::c_void),
                hinstance,
                None,
            )
            .unwrap_or(HWND(null_mut()))
        };
        let font = if bold { font_bold } else { font_normal };
        if !ctrl.0.is_null() && !font.0.is_null() {
            unsafe {
                SendMessageW(ctrl, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
            }
        }
        ctrl
    };

    // Header
    let lbl_title = mk(&static_cls, SS_LEFT_STYLE, 18, 14, 444, 24, 0, true);
    let lbl_subtitle = mk(&static_cls, SS_LEFT_STYLE, 18, 38, 444, 20, 0, false);

    // Group 1: Shortcut
    let grp_shortcut = mk(&button_cls, BS_GROUPBOX_STYLE | WS_GROUP.0, 18, 68, 444, 74, ID_GRP_SHORTCUT, true);
    let lbl_hotkey = mk(&static_cls, SS_LEFT_STYLE | SS_CENTERIMAGE_STYLE, 32, 96, 110, 28, ID_LBL_HOTKEY, false);
    let btn_record = mk(&button_cls, BS_PUSHBUTTON_STYLE | WS_TABSTOP.0, 146, 95, 194, 30, ID_BTN_RECORD, false);
    let btn_reset = mk(&button_cls, BS_PUSHBUTTON_STYLE | WS_TABSTOP.0, 348, 95, 100, 30, ID_BTN_RESET, false);

    // Group 2: Auto-Sync
    let grp_sync = mk(&button_cls, BS_GROUPBOX_STYLE | WS_GROUP.0, 18, 152, 444, 96, ID_GRP_SYNC, true);
    let chk_sync = mk(&button_cls, BS_AUTOCHECKBOX_STYLE | WS_TABSTOP.0, 32, 178, 414, 24, ID_CHK_SYNC, false);
    let lbl_bypass = mk(&static_cls, SS_LEFT_STYLE | SS_CENTERIMAGE_STYLE, 32, 208, 220, 26, ID_LBL_BYPASS, false);
    let cmb_bypass = mk(
        &combo_cls,
        CBS_DROPDOWNLIST_STYLE | CBS_HASSTRINGS_STYLE | WS_VSCROLL.0 | WS_TABSTOP.0,
        262,
        208,
        186,
        160,
        ID_CMB_BYPASS,
        false,
    );

    // Group 3: General & System
    let grp_general = mk(&button_cls, BS_GROUPBOX_STYLE | WS_GROUP.0, 18, 258, 444, 100, ID_GRP_GENERAL, true);
    let lbl_lang = mk(&static_cls, SS_LEFT_STYLE | SS_CENTERIMAGE_STYLE, 32, 286, 220, 26, ID_LBL_LANG, false);
    let cmb_lang = mk(
        &combo_cls,
        CBS_DROPDOWNLIST_STYLE | CBS_HASSTRINGS_STYLE | WS_VSCROLL.0 | WS_TABSTOP.0,
        262,
        286,
        186,
        240,
        ID_CMB_LANG,
        false,
    );
    let chk_autostart = mk(&button_cls, BS_AUTOCHECKBOX_STYLE | WS_TABSTOP.0, 32, 322, 414, 24, ID_CHK_AUTOSTART, false);

    // Footer buttons
    let btn_open_dir = mk(&button_cls, BS_PUSHBUTTON_STYLE | WS_TABSTOP.0, 18, 396, 154, 30, ID_BTN_OPEN_DIR, false);
    let btn_defaults = mk(&button_cls, BS_PUSHBUTTON_STYLE | WS_TABSTOP.0, 198, 396, 84, 30, ID_BTN_DEFAULTS, false);
    let btn_cancel = mk(&button_cls, BS_PUSHBUTTON_STYLE | WS_TABSTOP.0, 288, 396, 84, 30, ID_BTN_CANCEL, false);
    let btn_save = mk(&button_cls, BS_DEFPUSHBUTTON_STYLE | WS_TABSTOP.0, 378, 396, 84, 30, ID_BTN_SAVE, false);

    let state = Box::new(Win32SettingsState {
        hwnd,
        font_normal,
        font_bold,
        owns_normal_font,
        owns_bold_font,
        hotkey: app_cfg.hotkey,
        click_to_switch: app_cfg.click_to_switch,
        bypass_modifier: normalize_bypass_choice(&app_cfg.bypass_modifier),
        folder_picker_auto_enter: app_cfg.folder_picker_auto_enter,
        lang_setting: runtime_cfg.lang_setting,
        autostart: initial_autostart,
        initial_autostart,
        recording: false,
        lbl_title,
        lbl_subtitle,
        grp_shortcut,
        lbl_hotkey,
        btn_record,
        btn_reset,
        grp_sync,
        chk_sync,
        lbl_bypass,
        cmb_bypass,
        grp_general,
        lbl_lang,
        cmb_lang,
        chk_autostart,
        btn_open_dir,
        btn_defaults,
        btn_cancel,
        btn_save,
    });
    let state_ptr = Box::into_raw(state);
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);
        (*state_ptr).sync_controls_from_state();
        let _ = ShowWindow(hwnd, SW_SHOW);
    }

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).into() {
            if msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32SettingsState;
                if !ptr.is_null() && (*ptr).handle_key_while_recording(msg.wParam.0 as u32) {
                    continue;
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = CloseHandle(mutex_handle);
    }
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32SettingsState;
            if !ptr.is_null() {
                let state = &mut *ptr;
                let id = (wparam.0 & 0xFFFF) as isize;
                let code = ((wparam.0 >> 16) & 0xFFFF) as u16;
                match (id, code) {
                    (ID_BTN_RECORD, BN_CLICKED_CODE) => {
                        let next = !state.recording;
                        state.set_recording(next);
                    }
                    (ID_BTN_RESET, BN_CLICKED_CODE) => {
                        state.set_recording(false);
                        state.hotkey = AppConfig::default().hotkey;
                        state.update_record_button_text();
                    }
                    (ID_CMB_LANG, CBN_SELCHANGE_CODE) => {
                        let idx =
                            SendMessageW(state.cmb_lang, CB_GETCURSEL_MSG, WPARAM(0), LPARAM(0)).0;
                        if idx == 0 {
                            state.lang_setting = LangSetting::Auto;
                        } else if idx > 0 && ((idx - 1) as usize) < Lang::ALL.len() {
                            state.lang_setting =
                                LangSetting::Fixed(Lang::ALL[(idx - 1) as usize]);
                        }
                        state.apply_localization();
                    }
                    (ID_CMB_BYPASS, CBN_SELCHANGE_CODE) => {
                        let idx =
                            SendMessageW(state.cmb_bypass, CB_GETCURSEL_MSG, WPARAM(0), LPARAM(0)).0;
                        if idx >= 0 && (idx as usize) < BYPASS_VALUES.len() {
                            state.bypass_modifier = BYPASS_VALUES[idx as usize].to_string();
                        }
                    }
                    (ID_BTN_OPEN_DIR, BN_CLICKED_CODE) => {
                        open_config_folder();
                    }
                    (ID_BTN_DEFAULTS, BN_CLICKED_CODE) => {
                        state.set_recording(false);
                        let def = AppConfig::default();
                        state.hotkey = def.hotkey;
                        state.click_to_switch = def.click_to_switch;
                        state.bypass_modifier = def.bypass_modifier;
                        state.folder_picker_auto_enter = def.folder_picker_auto_enter;
                        state.lang_setting = LangSetting::Auto;
                        state.sync_controls_from_state();
                    }
                    (ID_BTN_CANCEL, BN_CLICKED_CODE) => {
                        state.set_recording(false);
                        let _ = DestroyWindow(hwnd);
                    }
                    (ID_BTN_SAVE, BN_CLICKED_CODE) => {
                        state.save_and_close();
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut Win32SettingsState;
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let mut state = Box::from_raw(ptr);
                state.set_recording(false);
                if state.owns_normal_font && !state.font_normal.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(state.font_normal.0));
                }
                if state.owns_bold_font && !state.font_bold.0.is_null() {
                    let _ = DeleteObject(HGDIOBJ(state.font_bold.0));
                }
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn query_system_dpi() -> i32 {
    unsafe {
        let hdc = GetDC(None);
        if hdc.0.is_null() {
            return 96;
        }
        let dpi = GetDeviceCaps(hdc, LOGPIXELSX);
        let _ = ReleaseDC(None, hdc);
        if dpi > 0 {
            dpi
        } else {
            96
        }
    }
}

fn create_ui_fonts() -> (HFONT, bool, HFONT, bool) {
    unsafe {
        let mut ncm = NONCLIENTMETRICSW {
            cbSize: std::mem::size_of::<NONCLIENTMETRICSW>() as u32,
            ..Default::default()
        };
        if SystemParametersInfoW(
            SPI_GETNONCLIENTMETRICS,
            ncm.cbSize,
            Some(addr_of_mut!(ncm) as *mut std::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            let normal_lf: LOGFONTW = ncm.lfMessageFont;
            let mut bold_lf: LOGFONTW = ncm.lfMessageFont;
            bold_lf.lfWeight = FW_BOLD_WEIGHT;
            let f_norm = CreateFontIndirectW(&normal_lf);
            let f_bold = CreateFontIndirectW(&bold_lf);
            let owns_norm = !f_norm.0.is_null();
            let owns_bold = !f_bold.0.is_null();
            let fallback = HFONT(GetStockObject(DEFAULT_GUI_FONT).0);
            return (
                if owns_norm { f_norm } else { fallback },
                owns_norm,
                if owns_bold { f_bold } else { fallback },
                owns_bold,
            );
        }
        let fallback = HFONT(GetStockObject(DEFAULT_GUI_FONT).0);
        (fallback, false, fallback, false)
    }
}

fn load_app_icon() -> HICON {
    unsafe {
        if let Ok(hmod) = GetModuleHandleW(None) {
            if let Ok(handle) = LoadImageW(
                hmod,
                PCWSTR(1 as *const u16),
                IMAGE_ICON,
                32,
                32,
                LR_DEFAULTCOLOR,
            ) {
                return HICON(handle.0);
            }
        }
        LoadIconW(None, IDI_APPLICATION).unwrap_or_default()
    }
}

fn set_control_text(hwnd: HWND, text: &str) {
    if hwnd.0.is_null() {
        return;
    }
    let wide = to_wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, PCWSTR(wide.as_ptr()));
    }
}

fn show_error(parent: HWND, lang: Lang, msg: &str) {
    let title = to_wide(&i18n::strings(lang).err_config_title);
    let body = to_wide(msg);
    unsafe {
        MessageBoxW(
            parent,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn open_config_folder() {
    let cfg = config::config_path();
    let dir = cfg.parent().unwrap_or_else(|| Path::new("."));
    let dir_wide = to_wide(&dir.to_string_lossy());
    let open_wide = to_wide("open");
    unsafe {
        ShellExecuteW(
            HWND::default(),
            PCWSTR(open_wide.as_ptr()),
            PCWSTR(dir_wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

fn normalize_bypass_choice(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "shift" => "Shift".to_string(),
        "alt" | "menu" => "Alt".to_string(),
        "ctrl" | "control" => "Ctrl".to_string(),
        "none" | "" => "None".to_string(),
        _ => raw.trim().to_string(),
    }
}

fn is_modifier_vk(vk: u16) -> bool {
    matches!(
        vk,
        x if x == VK_SHIFT.0
            || x == VK_LSHIFT.0
            || x == VK_RSHIFT.0
            || x == VK_CONTROL.0
            || x == VK_LCONTROL.0
            || x == VK_RCONTROL.0
            || x == VK_MENU.0
            || x == VK_LMENU.0
            || x == VK_RMENU.0
            || x == VK_LWIN.0
            || x == VK_RWIN.0
    )
}

/// Maps a Win32 virtual key code to a canonical `config.toml` key token.
pub fn vk_to_token(vk: u32) -> Option<&'static str> {
    match vk {
        0x41..=0x5A => Some(match vk {
            0x41 => "A",
            0x42 => "B",
            0x43 => "C",
            0x44 => "D",
            0x45 => "E",
            0x46 => "F",
            0x47 => "G",
            0x48 => "H",
            0x49 => "I",
            0x4A => "J",
            0x4B => "K",
            0x4C => "L",
            0x4D => "M",
            0x4E => "N",
            0x4F => "O",
            0x50 => "P",
            0x51 => "Q",
            0x52 => "R",
            0x53 => "S",
            0x54 => "T",
            0x55 => "U",
            0x56 => "V",
            0x57 => "W",
            0x58 => "X",
            0x59 => "Y",
            _ => "Z",
        }),
        0x30..=0x39 => Some(match vk {
            0x30 => "0",
            0x31 => "1",
            0x32 => "2",
            0x33 => "3",
            0x34 => "4",
            0x35 => "5",
            0x36 => "6",
            0x37 => "7",
            0x38 => "8",
            _ => "9",
        }),
        0x70..=0x87 => Some(match vk {
            0x70 => "F1",
            0x71 => "F2",
            0x72 => "F3",
            0x73 => "F4",
            0x74 => "F5",
            0x75 => "F6",
            0x76 => "F7",
            0x77 => "F8",
            0x78 => "F9",
            0x79 => "F10",
            0x7A => "F11",
            0x7B => "F12",
            0x7C => "F13",
            0x7D => "F14",
            0x7E => "F15",
            0x7F => "F16",
            0x80 => "F17",
            0x81 => "F18",
            0x82 => "F19",
            0x83 => "F20",
            0x84 => "F21",
            0x85 => "F22",
            0x86 => "F23",
            _ => "F24",
        }),
        x if x == VK_SPACE.0 as u32 => Some("Space"),
        x if x == VK_TAB.0 as u32 => Some("Tab"),
        x if x == VK_RETURN.0 as u32 => Some("Enter"),
        x if x == VK_OEM_3.0 as u32 => Some("`"),
        _ => None,
    }
}

/// Formats modifier flags and primary key token into a canonical `config.toml` hotkey string.
pub fn format_recorded_hotkey(
    ctrl: bool,
    alt: bool,
    shift: bool,
    win: bool,
    key_token: &str,
) -> String {
    let mut parts = Vec::with_capacity(5);
    if ctrl {
        parts.push("Ctrl");
    }
    if alt {
        parts.push("Alt");
    }
    if shift {
        parts.push("Shift");
    }
    if win {
        parts.push("Win");
    }
    parts.push(key_token);
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vk_to_token_and_hotkey_formatting() {
        assert_eq!(vk_to_token(b'G' as u32), Some("G"));
        assert_eq!(vk_to_token(b'0' as u32), Some("0"));
        assert_eq!(vk_to_token(0x70), Some("F1"));
        assert_eq!(vk_to_token(0x87), Some("F24"));
        assert_eq!(vk_to_token(VK_SPACE.0 as u32), Some("Space"));
        assert_eq!(vk_to_token(VK_OEM_3.0 as u32), Some("`"));
        assert_eq!(vk_to_token(VK_SHIFT.0 as u32), None);

        assert_eq!(
            format_recorded_hotkey(true, false, true, false, "G"),
            "Ctrl+Shift+G"
        );
        assert_eq!(format_recorded_hotkey(false, true, false, false, "`"), "Alt+`");
    }
}
