pub mod file_manager;
pub mod gnome_ext;
pub mod log;
pub mod tray;
pub mod uinput;
pub mod wayland_gnome;
pub mod x11_loop;
pub mod x11_util;

use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Instant;

use crate::config::{self, AppConfig, RuntimeConfig};
use crate::i18n;
use crate::linux_logic::{detect_linux_session_mode, LinuxSessionMode};

const COOLDOWN_MS: u64 = 350;

pub struct LinuxSharedState {
    pub config: RwLock<RuntimeConfig>,
    pub paused: AtomicBool,
    pub is_switching: AtomicBool,
    pub recording_hotkey: AtomicBool,
    pub should_exit: AtomicBool,
    pub config_generation: AtomicU64,
    pending_trigger: AtomicBool,
    last_switch_ms: AtomicU64,
    pending_file_manager: AtomicIsize,
    start_instant: Instant,
}

impl LinuxSharedState {
    pub fn new(config: RuntimeConfig) -> Self {
        Self {
            config: RwLock::new(config),
            paused: AtomicBool::new(false),
            is_switching: AtomicBool::new(false),
            recording_hotkey: AtomicBool::new(false),
            should_exit: AtomicBool::new(false),
            config_generation: AtomicU64::new(1),
            pending_trigger: AtomicBool::new(false),
            last_switch_ms: AtomicU64::new(0),
            pending_file_manager: AtomicIsize::new(0),
            start_instant: Instant::now(),
        }
    }

    pub fn request_trigger(&self) {
        self.pending_trigger.store(true, Ordering::Release);
    }

    pub fn take_pending_trigger(&self) -> bool {
        self.pending_trigger.swap(false, Ordering::AcqRel)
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

    pub fn set_pending_file_manager(&self, win: u32) {
        self.pending_file_manager
            .store(win as isize, Ordering::Release);
    }

    pub fn take_pending_file_manager(&self) -> u32 {
        self.pending_file_manager.swap(0, Ordering::AcqRel) as u32
    }

    pub fn peek_pending_file_manager(&self) -> u32 {
        self.pending_file_manager.load(Ordering::Acquire) as u32
    }

    pub fn reload_from_disk(&self) -> Result<(), String> {
        let path = config::config_path();
        let fallback = i18n::detect_system_lang();
        let (_app, runtime) = config::load_or_create(&path, fallback)?;
        {
            let mut guard = self.config.write().unwrap();
            *guard = runtime;
        }
        self.config_generation.fetch_add(1, Ordering::AcqRel);
        Ok(())
    }
}

/// Returns the Unix domain socket path used for IPC between `--settings` and the daemon.
pub fn ipc_socket_path() -> PathBuf {
    if let Ok(rt) = std::env::var("XDG_RUNTIME_DIR") {
        let trimmed = rt.trim();
        if !trimmed.is_empty() {
            return Path::new(trimmed).join("folderhop-daemon.sock");
        }
    }
    PathBuf::from("/tmp/folderhop-daemon.sock")
}

/// Sends a control command (`"RELOAD\n"`, `"REC:1\n"`, `"REC:0\n"`, `"TRIGGER\n"`, `"EXIT\n"`) to the daemon.
pub fn notify_daemon_ipc(cmd: &str) {
    let path = ipc_socket_path();
    if let Ok(mut stream) = UnixStream::connect(&path) {
        let _ = stream.write_all(cmd.as_bytes());
    }
}

/// Invoked by `folderhop --trigger` (e.g. from GNOME custom shortcut) to trigger a jump on the running daemon.
pub fn trigger_running_daemon() {
    let path = ipc_socket_path();
    match UnixStream::connect(&path) {
        Ok(mut stream) => {
            let _ = stream.write_all(b"TRIGGER\n");
        }
        Err(err) => {
            eprintln!("FolderHop daemon is not running ({}): {err}", path.display());
        }
    }
}

fn spawn_ipc_listener(sock_path: PathBuf, state: Arc<LinuxSharedState>, tray_handle: tray::LinuxTrayHandle) {
    let _ = std::fs::remove_file(&sock_path);
    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return;
    };

    std::thread::Builder::new()
        .name("folderhop-linux-ipc".to_string())
        .spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else {
                    break;
                };
                let mut buf = [0u8; 128];
                let Ok(n) = s.read(&mut buf) else {
                    continue;
                };
                let msg = String::from_utf8_lossy(&buf[..n]);
                for line in msg.lines() {
                    let cmd = line.trim();
                    if !cmd.is_empty() {
                        log::debug(&format!("IPC received: {cmd}"));
                    }
                    match cmd {
                        "RELOAD" => {
                            let _ = state.reload_from_disk();
                            tray_handle.refresh();
                        }
                        "REC:1" => state.recording_hotkey.store(true, Ordering::Release),
                        "REC:0" => state.recording_hotkey.store(false, Ordering::Release),
                        "TRIGGER" => state.request_trigger(),
                        "EXIT" => state.should_exit.store(true, Ordering::Release),
                        _ => {}
                    }
                }
            }
        })
        .ok();
}

/// Runs the FolderHop Linux X11 daemon (single-instance, SNI tray + X11 hotkey/focus loop).
pub fn run_linux_daemon() {
    let verbose = std::env::args().any(|a| a == "--debug" || a == "--verbose" || a == "-v")
        || matches!(
            std::env::var("FOLDERHOP_LOG").ok().as_deref(),
            Some(v) if !v.is_empty() && v != "0"
        );

    let sock_path = ipc_socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock_path) {
        let _ = stream.write_all(b"PING\n");
        eprintln!(
            "FolderHop 已经在运行中 (IPC socket: {}). 若需重启调试，请先执行 `pkill folderhop`。",
            sock_path.display()
        );
        return;
    }

    log::init(verbose);

    let sys_lang = i18n::detect_system_lang();
    let cfg_path = config::config_path();
    let runtime_cfg = match config::load_or_create(&cfg_path, sys_lang) {
        Ok((_app, rt)) => rt,
        Err(err) => {
            log::warn(&format!("FolderHop config error (falling back to defaults): {err}"));
            eprintln!("FolderHop config error: {err}");
            config::validate_config(&AppConfig::default(), sys_lang).unwrap()
        }
    };

    let env_or_unset = |name: &str| -> String {
        std::env::var(name).unwrap_or_else(|_| "<unset>".to_string())
    };
    log::info(&format!(
        "FolderHop v{} starting (pid={}, verbose={}, log={})",
        env!("CARGO_PKG_VERSION"),
        std::process::id(),
        verbose,
        log::log_file_path().display()
    ));
    log::info(&format!(
        "Env: DISPLAY={}, XDG_SESSION_TYPE={}, WAYLAND_DISPLAY={}, XDG_CURRENT_DESKTOP={}, HOME={}",
        env_or_unset("DISPLAY"),
        env_or_unset("XDG_SESSION_TYPE"),
        env_or_unset("WAYLAND_DISPLAY"),
        env_or_unset("XDG_CURRENT_DESKTOP"),
        env_or_unset("HOME")
    ));
    log::info(&format!(
        "Config: path={}, hotkey='{}', click_to_switch={}, bypass_modifier={:?}, folder_picker_auto_enter={}",
        cfg_path.display(),
        runtime_cfg.app.hotkey,
        runtime_cfg.app.click_to_switch,
        runtime_cfg.bypass_modifier,
        runtime_cfg.app.folder_picker_auto_enter
    ));

    let state = Arc::new(LinuxSharedState::new(runtime_cfg));
    let tray_handle = tray::spawn_tray(Arc::clone(&state));
    spawn_ipc_listener(sock_path.clone(), Arc::clone(&state), tray_handle.clone());

    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let wayland_display = std::env::var("WAYLAND_DISPLAY").unwrap_or_default();
    let current_desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let mode = detect_linux_session_mode(&session_type, &wayland_display, &current_desktop);
    log::info(&format!("Session mode detected: {mode:?}"));

    let loop_res = match mode {
        LinuxSessionMode::X11 => x11_loop::run_x11_event_loop(Arc::clone(&state)),
        LinuxSessionMode::WaylandGnome => wayland_gnome::run_wayland_gnome_loop(Arc::clone(&state)),
        LinuxSessionMode::WaylandUnsupported => {
            log::warn("Unsupported Wayland compositor detected (non-GNOME); falling back to X11 loop (XWayland only).");
            x11_loop::run_x11_event_loop(Arc::clone(&state))
        }
    };

    if let Err(err) = loop_res {
        log::warn(&format!("FolderHop event loop error: {err}"));
        eprintln!("FolderHop event loop error: {err}");
    }

    log::info("FolderHop daemon exiting.");
    tray_handle.shutdown();
    let _ = std::fs::remove_file(&sock_path);
}
