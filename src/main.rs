#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod win_main {
    use std::sync::atomic::Ordering;
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND};
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetForegroundWindow, GetMessageW, IsWindow, IsWindowVisible,
        MessageBoxW, TranslateMessage, MB_ICONERROR, MB_OK, MSG,
    };

    use folderhop::config::{self, AppConfig, RuntimeConfig};
    use folderhop::dialog;
    use folderhop::explorer;
    use folderhop::hook::{self, JumpJob, SharedState};
    use folderhop::i18n::{self, fmt1};
    use folderhop::log;
    use folderhop::terminal;
    use folderhop::tray;
    use folderhop::winutil::{
        get_class_name, get_root_window, get_window_text, is_bypass_modifier_down, to_wide,
        wait_for_mouse_release,
    };

    struct SwitchingGuard<'a> {
        state: &'a SharedState,
    }

    impl<'a> SwitchingGuard<'a> {
        fn enter(state: &'a SharedState) -> Self {
            state.is_switching.store(true, Ordering::Release);
            Self { state }
        }
    }

    impl Drop for SwitchingGuard<'_> {
        fn drop(&mut self) {
            self.state.mark_switch_finished();
            self.state.is_switching.store(false, Ordering::Release);
        }
    }

    fn show_error_box(title: &str, text: &str) {
        let t = to_wide(title);
        let m = to_wide(text);
        unsafe {
            MessageBoxW(None, PCWSTR(m.as_ptr()), PCWSTR(t.as_ptr()), MB_OK | MB_ICONERROR);
        }
    }

    fn spawn_worker(rx: mpsc::Receiver<JumpJob>, state: Arc<SharedState>) {
        std::thread::Builder::new()
            .name("folderhop-sta-worker".to_string())
            .spawn(move || unsafe {
                let com_hr = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                if com_hr.is_err() {
                    log::warn(&format!("Worker STA CoInitializeEx failed: {:?}", com_hr));
                } else {
                    log::debug("Worker STA thread COM initialized.");
                }

                while let Ok(mut job) = rx.recv() {
                    // Drain queued jobs and keep only the latest request.
                    while let Ok(newer) = rx.try_recv() {
                        job = newer;
                    }

                    let _guard = SwitchingGuard::enter(&state);
                    match job {
                        JumpJob::Hotkey {
                            target_hwnd,
                            is_terminal,
                            hotkey,
                        } => {
                            let hwnd = HWND(target_hwnd as *mut std::ffi::c_void);
                            let cls = get_class_name(hwnd);
                            let title = get_window_text(hwnd);
                            if let Some(path) = explorer::get_topmost_explorer_path() {
                                let ok = if is_terminal {
                                    terminal::switch_terminal_path(hwnd, &path, &hotkey)
                                } else {
                                    dialog::switch_dialog_path(hwnd, &path, Some(&hotkey))
                                };
                                log::info(&format!(
                                    "Hotkey jump -> kind={} hwnd=0x{:x} class='{}' title='{}' path='{}' ok={ok}",
                                    if is_terminal { "terminal" } else { "dialog" },
                                    target_hwnd,
                                    cls,
                                    title,
                                    path.display()
                                ));
                            } else {
                                log::warn(&format!(
                                    "Hotkey matched {} hwnd=0x{:x} class='{}' title='{}', but no Explorer/Total Commander path resolved.",
                                    if is_terminal { "terminal" } else { "dialog" },
                                    target_hwnd,
                                    cls,
                                    title
                                ));
                            }
                        }
                        JumpJob::ReturnSwitch {
                            dialog: dlg_raw,
                            explorer: exp_raw,
                        } => {
                            let dlg = HWND(dlg_raw as *mut std::ffi::c_void);
                            let exp = HWND(exp_raw as *mut std::ffi::c_void);

                            // Wait until click finishes; abort if user is dragging the dialog window.
                            if !wait_for_mouse_release(600) {
                                log::debug("Return-to-dialog aborted: mouse button still held.");
                                continue;
                            }
                            std::thread::sleep(Duration::from_millis(40));

                            let bypass_held = state
                                .config
                                .try_read()
                                .map(|c| is_bypass_modifier_down(c.bypass_modifier))
                                .unwrap_or(false);
                            if bypass_held {
                                log::debug("Return-to-dialog aborted: bypass modifier held.");
                                continue;
                            }

                            if !IsWindow(dlg).as_bool()
                                || !IsWindowVisible(dlg).as_bool()
                                || get_root_window(GetForegroundWindow()) != dlg
                                || !dialog::is_file_dialog(dlg)
                            {
                                log::debug(&format!(
                                    "Return-to-dialog aborted: dialog 0x{:x} no longer active/valid.",
                                    dlg_raw
                                ));
                                continue;
                            }

                            if let Some(path) = explorer::get_explorer_path_for_hwnd(exp) {
                                let ok = dialog::switch_dialog_path(dlg, &path, None);
                                log::info(&format!(
                                    "Return-to-dialog sync -> dlg=0x{:x} exp=0x{:x} path='{}' ok={ok}",
                                    dlg_raw,
                                    exp_raw,
                                    path.display()
                                ));
                            } else {
                                log::warn(&format!(
                                    "Return-to-dialog failed: could not resolve path for file manager 0x{:x}",
                                    exp_raw
                                ));
                            }
                        }
                    }
                }

                if com_hr.is_ok() {
                    CoUninitialize();
                }
            })
            .expect("Failed to spawn STA worker thread");
    }

    pub fn run(verbose: bool) {
        let sys_lang = i18n::detect_system_lang();
        let sys_strs = i18n::strings(sys_lang);

        // Enforce single running instance.
        let mutex_name = to_wide(r"Global\FolderHop_SingleInstance_Mutex");
        let mutex = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
        let Ok(mutex_handle) = mutex else {
            show_error_box("FolderHop", &sys_strs.err_mutex_create);
            return;
        };
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(mutex_handle);
            }
            return;
        }

        log::init(verbose);
        let ui_kind = if cfg!(feature = "egui-ui") {
            "egui-ui"
        } else {
            "win32-ui"
        };
        log::info(&format!(
            "FolderHop v{} starting (pid={}, ui={}, log={})",
            env!("CARGO_PKG_VERSION"),
            std::process::id(),
            ui_kind,
            log::active_log_path().display()
        ));

        let com_hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if com_hr.is_err() {
            log::warn(&format!("Main thread CoInitializeEx failed: {:?}", com_hr));
        }

        let cfg_path = config::config_path();
        let runtime_cfg: RuntimeConfig = match config::load_or_create(&cfg_path, sys_lang) {
            Ok((_app, rt)) => rt,
            Err(err) => {
                log::warn(&format!("Config load error (using defaults): {err}"));
                let body = fmt1(&sys_strs.err_config_fallback, "{err}", &err);
                show_error_box(&sys_strs.err_config_title, &body);
                config::validate_config(&AppConfig::default(), sys_lang).unwrap()
            }
        };
        log::info(&format!(
            "Config: path={}, hotkey='{}', click_to_switch={}, bypass_modifier={:?}, lang={:?}",
            cfg_path.display(),
            runtime_cfg.app.hotkey,
            runtime_cfg.app.click_to_switch,
            runtime_cfg.bypass_modifier,
            runtime_cfg.lang
        ));

        let active_lang = runtime_cfg.lang;
        let active_strs = i18n::strings(active_lang);

        let (job_tx, job_rx) = mpsc::channel();
        let state = Arc::new(SharedState::new(runtime_cfg, job_tx));

        spawn_worker(job_rx, Arc::clone(&state));

        let tray_hwnd = match tray::init_tray(Arc::clone(&state), active_lang) {
            Ok(h) => {
                log::info(&format!("Tray initialized (hwnd=0x{:x}).", h.0 as isize));
                h
            }
            Err(e) => {
                log::warn(&format!("Tray init failed: {e}"));
                show_error_box(&active_strs.err_startup_failed_title, &e);
                unsafe {
                    if com_hr.is_ok() {
                        CoUninitialize();
                    }
                    let _ = CloseHandle(mutex_handle);
                }
                return;
            }
        };

        let hook_guard = match hook::install_hooks(Arc::clone(&state), active_lang) {
            Ok(g) => {
                log::info("Global keyboard & foreground event hooks installed.");
                g
            }
            Err(e) => {
                log::warn(&format!("Hook installation failed: {e}"));
                tray::cleanup_tray(tray_hwnd);
                show_error_box(&active_strs.err_startup_failed_title, &e);
                unsafe {
                    if com_hr.is_ok() {
                        CoUninitialize();
                    }
                    let _ = CloseHandle(mutex_handle);
                }
                return;
            }
        };

        let mut msg = MSG::default();
        unsafe {
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        log::info("FolderHop daemon exiting.");
        drop(hook_guard);
        tray::cleanup_tray(tray_hwnd);
        unsafe {
            if com_hr.is_ok() {
                CoUninitialize();
            }
            let _ = CloseHandle(mutex_handle);
        }
    }
}

fn main() {
    let verbose = std::env::args().any(|a| a == "--debug" || a == "--verbose" || a == "-v")
        || matches!(
            std::env::var("FOLDERHOP_LOG").ok().as_deref(),
            Some(v) if !v.is_empty() && v != "0"
        );

    #[cfg(target_os = "linux")]
    {
        if std::env::args().any(|a| a == "--trigger") {
            folderhop::linux::trigger_running_daemon();
            return;
        }
        if std::env::args().any(|a| a == "--setup-wayland") {
            folderhop::linux::gnome_ext::run_setup_wayland_cli();
            return;
        }
    }

    if std::env::args().any(|a| a == "--settings") {
        folderhop::log::init_append(verbose);
        folderhop::log::info("Settings window subprocess starting...");
        folderhop::settings_ui::run_settings_window();
        return;
    }

    #[cfg(windows)]
    win_main::run(verbose);

    #[cfg(target_os = "linux")]
    folderhop::linux::run_linux_daemon();
}
