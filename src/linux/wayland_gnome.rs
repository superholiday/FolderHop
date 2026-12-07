use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc};
use std::time::Duration;

use zbus::blocking::{Connection, Proxy};

use crate::linux::file_manager::resolve_file_manager_path_from_meta;
use crate::linux::gnome_ext::{
    ensure_gnome_extension_installed, sync_gnome_shortcut, DBUS_DEST, DBUS_IFACE, DBUS_PATH,
    EXT_UUID,
};
use crate::linux::log;
use crate::linux::uinput::{request_uinput_setup_via_pkexec, VirtualKeyboard};
use crate::linux::LinuxSharedState;
use crate::linux_logic::{
    build_posix_cd_command, classify_file_manager, format_dialog_path,
    is_gtk_folder_picker_dialog, is_linux_file_dialog, is_linux_terminal_class,
    is_plain_save_filename, parse_gnome_window_line, parse_gnome_window_list, GnomeWindowInfo,
    CLIPBOARD_PROBE_SENTINEL,
};

fn make_proxy(conn: &Connection) -> Result<Proxy<'_>, String> {
    Proxy::new(conn, DBUS_DEST, DBUS_PATH, DBUS_IFACE)
        .map_err(|e| format!("创建 GNOME 桥接 D-Bus 代理失败: {e}"))
}

fn ping_ok(proxy: &Proxy<'_>) -> bool {
    proxy
        .call::<_, _, String>("Ping", &())
        .map(|s| s.trim() == "1")
        .unwrap_or(false)
}

fn get_focused_window(proxy: &Proxy<'_>) -> Option<GnomeWindowInfo> {
    let raw: String = proxy.call("GetFocusedWindow", &()).ok()?;
    parse_gnome_window_line(&raw)
}

fn list_windows_stacking(proxy: &Proxy<'_>) -> Vec<GnomeWindowInfo> {
    let Ok(raw) = proxy.call::<_, _, String>("ListWindowsStacking", &()) else {
        return Vec::new();
    };
    parse_gnome_window_list(&raw)
}

fn find_topmost_fm_path(proxy: &Proxy<'_>) -> Option<PathBuf> {
    let windows = list_windows_stacking(proxy);
    for w in windows.iter().rev() {
        if w.is_desktop || w.is_dock {
            continue;
        }
        if classify_file_manager(&w.instance, &w.class).is_none() {
            continue;
        }
        if let Some(p) =
            resolve_file_manager_path_from_meta(&w.instance, &w.class, &w.title, w.pid, w.id)
        {
            return Some(p);
        }
    }
    log::warn("Wayland: no topmost file manager window with a resolvable directory found.");
    None
}

fn find_fm_path_by_id(proxy: &Proxy<'_>, target_id: u64) -> Option<PathBuf> {
    let windows = list_windows_stacking(proxy);
    for w in windows {
        if w.id == target_id {
            return resolve_file_manager_path_from_meta(
                &w.instance,
                &w.class,
                &w.title,
                w.pid,
                w.id,
            );
        }
    }
    None
}

fn has_transient_file_dialog(proxy: &Proxy<'_>, owner_id: u64) -> bool {
    let windows = list_windows_stacking(proxy);
    for w in windows.iter().rev() {
        if w.id == owner_id || w.transient_for_id != Some(owner_id) {
            continue;
        }
        if is_linux_file_dialog(&w.instance, &w.class, "", &w.title, w.is_dialog, true) {
            return true;
        }
    }
    false
}

fn ensure_vkbd(vkbd: &mut Option<VirtualKeyboard>) -> Option<&VirtualKeyboard> {
    if vkbd.is_none() {
        match VirtualKeyboard::open() {
            Ok(kb) => *vkbd = Some(kb),
            Err(err) => {
                log::warn(&err);
                return None;
            }
        }
    }
    vkbd.as_ref()
}

fn inject_via_gnome_and_uinput(
    proxy: &Proxy<'_>,
    vkbd: &mut Option<VirtualKeyboard>,
    text: &str,
    for_terminal: bool,
    skip_enter: bool,
) -> bool {
    let Some(kb) = ensure_vkbd(vkbd) else {
        return false;
    };

    let prev_text = proxy.call::<_, _, String>("GetClipboard", &()).ok();
    let mode = if for_terminal {
        "terminal"
    } else if skip_enter {
        "folder-picker, no-enter"
    } else {
        "dialog"
    };
    log::info(&format!(
        "Wayland injecting path via GNOME clipboard + uinput ({mode}): {text}"
    ));

    if for_terminal {
        if let Err(err) = proxy.call::<_, _, ()>("SetClipboard", &(text,)) {
            log::warn(&format!("GNOME SetClipboard failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(40));
        if let Err(err) = kb.inject_terminal_paste() {
            log::warn(&format!("Wayland uinput injection failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(160));
    } else if skip_enter {
        if let Err(err) = proxy.call::<_, _, ()>("SetClipboard", &(text,)) {
            log::warn(&format!("GNOME SetClipboard failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(35));
        if let Err(err) = kb.fill_location_without_enter() {
            log::warn(&format!("Wayland uinput folder-picker fill failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(140));
    } else {
        // Probe & preserve existing plain filename in Save dialogs before focusing & replacing location.
        let mut orig_filename: Option<String> = None;
        if proxy
            .call::<_, _, ()>("SetClipboard", &(CLIPBOARD_PROBE_SENTINEL,))
            .is_ok()
        {
            std::thread::sleep(Duration::from_millis(30));
            if kb.focus_and_copy_location().is_ok() {
                if let Ok(copied) = proxy.call::<_, _, String>("GetClipboard", &()) {
                    if is_plain_save_filename(&copied) {
                        log::debug(&format!("Captured existing Save filename: {copied}"));
                        orig_filename = Some(copied);
                    }
                }
            }
        } else {
            let _ = kb.send_key_chord(&[crate::linux::uinput::KEY_LEFTCTRL], crate::linux::uinput::KEY_L);
            std::thread::sleep(Duration::from_millis(90));
        }

        if let Err(err) = proxy.call::<_, _, ()>("SetClipboard", &(text,)) {
            log::warn(&format!("GNOME SetClipboard failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(35));

        if let Err(err) = kb.paste_and_enter_dialog() {
            log::warn(&format!("Wayland uinput dialog injection failed: {err}"));
            return false;
        }

        if let Some(fname) = orig_filename {
            std::thread::sleep(Duration::from_millis(40));
            if proxy.call::<_, _, ()>("SetClipboard", &(&fname,)).is_ok() {
                std::thread::sleep(Duration::from_millis(30));
                if let Err(err) = kb.paste_text_only() {
                    log::debug(&format!("Wayland filename restore skipped: {err}"));
                } else {
                    log::debug(&format!("Restored Save filename: {fname}"));
                }
            }
        }
        std::thread::sleep(Duration::from_millis(140));
    }

    if let Some(old) = prev_text {
        let _ = proxy.call::<_, _, ()>("SetClipboard", &(old,));
        std::thread::sleep(Duration::from_millis(20));
    }
    log::info(&format!("Wayland injection finished ({mode})."));
    true
}

fn handle_trigger(
    proxy: &Proxy<'_>,
    vkbd: &mut Option<VirtualKeyboard>,
    state: &Arc<LinuxSharedState>,
) {
    if state.paused.load(Ordering::Acquire)
        || state.is_switching.load(Ordering::Acquire)
        || state.recording_hotkey.load(Ordering::Acquire)
    {
        log::debug("Wayland trigger ignored (paused, switching, or recording).");
        return;
    }

    // Brief wait so physical hotkey modifiers (e.g. Alt+G) are released before uinput sends Ctrl+L / Ctrl+V.
    std::thread::sleep(Duration::from_millis(200));

    let Some(active) = get_focused_window(proxy) else {
        log::debug("Wayland trigger ignored: no focused window reported by GNOME Shell.");
        return;
    };

    let is_dialog_target = is_linux_file_dialog(
        &active.instance,
        &active.class,
        "",
        &active.title,
        active.is_dialog,
        active.transient_for_id.is_some(),
    );
    let is_term_target =
        !is_dialog_target && is_linux_terminal_class(&active.instance, &active.class);

    log::info(&format!(
        "Wayland trigger: win=0x{:x} class=({}/{}) title='{}' is_dialog={} transient={:?} -> dialog={is_dialog_target}, term={is_term_target}",
        active.id, active.instance, active.class, active.title, active.is_dialog, active.transient_for_id
    ));

    if !is_dialog_target && !is_term_target {
        return;
    }

    let Some(path) = find_topmost_fm_path(proxy) else {
        log::warn("Wayland trigger matched target window, but no file manager path could be resolved.");
        return;
    };

    state.is_switching.store(true, Ordering::Release);
    if is_term_target {
        let cmd = build_posix_cd_command(&path);
        let ok = inject_via_gnome_and_uinput(proxy, vkbd, &cmd, true, false);
        log::info(&format!("Wayland hotkey terminal jump -> cmd='{cmd}' ok={ok}"));
    } else {
        let path_str = format_dialog_path(&path);
        let folder_picker_auto_enter = state
            .config
            .read()
            .map(|c| c.app.folder_picker_auto_enter)
            .unwrap_or(true);
        let skip_enter = !folder_picker_auto_enter
            && is_gtk_folder_picker_dialog(&active.instance, &active.class, "", &active.title);
        let ok = inject_via_gnome_and_uinput(proxy, vkbd, &path_str, false, skip_enter);
        log::info(&format!(
            "Wayland hotkey dialog jump -> path='{path_str}' skip_enter={skip_enter} ok={ok}"
        ));
    }
    state.mark_switch_finished();
    state.is_switching.store(false, Ordering::Release);
}

fn handle_focus_changed(
    proxy: &Proxy<'_>,
    vkbd: &mut Option<VirtualKeyboard>,
    state: &Arc<LinuxSharedState>,
    pending_fm_id: &mut Option<u64>,
    win: GnomeWindowInfo,
) {
    if win.is_dock {
        return;
    }
    if win.is_desktop {
        log::debug(&format!(
            "Wayland active window 0x{:x} is desktop; clearing pending_fm",
            win.id
        ));
        *pending_fm_id = None;
        return;
    }

    let fm_kind = classify_file_manager(&win.instance, &win.class);
    let is_dlg_target = is_linux_file_dialog(
        &win.instance,
        &win.class,
        "",
        &win.title,
        win.is_dialog,
        win.transient_for_id.is_some(),
    );

    log::debug(&format!(
        "Wayland focus: win=0x{:x} class=({}/{}) title='{}' is_dialog={} transient={:?} fm_kind={fm_kind:?} is_file_dialog={is_dlg_target} pending_fm={pending_fm_id:?}",
        win.id, win.instance, win.class, win.title, win.is_dialog, win.transient_for_id
    ));

    let Ok(cfg_guard) = state.config.read() else {
        return;
    };
    let click_to_switch = cfg_guard.app.click_to_switch;
    let folder_picker_auto_enter = cfg_guard.app.folder_picker_auto_enter;
    drop(cfg_guard);

    if is_dlg_target {
        let Some(fm_id) = pending_fm_id.take() else {
            log::debug("Wayland return-to-dialog skipped: no pending_fm");
            return;
        };
        if state.paused.load(Ordering::Acquire)
            || state.is_switching.load(Ordering::Acquire)
            || state.is_in_cooldown()
            || !click_to_switch
        {
            log::debug("Wayland return-to-dialog skipped: paused/switching/cooldown/disabled");
            return;
        }

        state.is_switching.store(true, Ordering::Release);
        std::thread::sleep(Duration::from_millis(120));

        let still_focused = get_focused_window(proxy)
            .map(|cur| cur.id == win.id)
            .unwrap_or(false);
        if still_focused {
            if let Some(path) = find_fm_path_by_id(proxy, fm_id) {
                let path_str = format_dialog_path(&path);
                let skip_enter = !folder_picker_auto_enter
                    && is_gtk_folder_picker_dialog(&win.instance, &win.class, "", &win.title);
                let ok = inject_via_gnome_and_uinput(proxy, vkbd, &path_str, false, skip_enter);
                log::info(&format!(
                    "Wayland return-to-dialog sync -> win=0x{:x} path='{path_str}' skip_enter={skip_enter} ok={ok}",
                    win.id
                ));
            } else {
                log::warn(&format!(
                    "Wayland return-to-dialog failed: could not resolve path for fm_id=0x{fm_id:x}"
                ));
            }
        } else {
            log::debug("Wayland return-to-dialog aborted: dialog lost focus");
        }
        state.mark_switch_finished();
        state.is_switching.store(false, Ordering::Release);
        return;
    }

    if fm_kind.is_some() {
        if state.paused.load(Ordering::Acquire)
            || state.is_switching.load(Ordering::Acquire)
            || !click_to_switch
        {
            *pending_fm_id = None;
        } else {
            *pending_fm_id = Some(win.id);
        }
        return;
    }

    if pending_fm_id.is_some() && has_transient_file_dialog(proxy, win.id) {
        log::debug(&format!(
            "Wayland active window 0x{:x} owns a transient file dialog; preserving pending_fm={pending_fm_id:?}",
            win.id
        ));
        return;
    }

    *pending_fm_id = None;
}

/// Runs the FolderHop GNOME Wayland event loop (`GNOME Shell extension` + `gsettings` shortcut + `/dev/uinput`).
pub fn run_wayland_gnome_loop(state: Arc<LinuxSharedState>) -> Result<(), String> {
    if let Err(err) = ensure_gnome_extension_installed() {
        log::warn(&format!("GNOME extension setup error: {err}"));
    }

    let mut current_gen = state.config_generation.load(Ordering::Acquire);
    if let Ok(cfg) = state.config.read() {
        if let Err(err) = sync_gnome_shortcut(&cfg.hotkey) {
            log::warn(&format!("GNOME shortcut sync error: {err}"));
        }
    }

    let mut vkbd = match VirtualKeyboard::open() {
        Ok(kb) => Some(kb),
        Err(err) => {
            let needs_auth = err.contains("无权限")
                || err.contains("Permission denied")
                || err.contains("不存在");
            if needs_auth {
                log::info("Attempting one-time /dev/uinput setup via pkexec...");
                if !log::is_verbose() {
                    eprintln!("[FolderHop] 正在请求系统管理员权限 (pkexec) 配置 /dev/uinput 虚拟键盘...");
                }
                match request_uinput_setup_via_pkexec() {
                    Ok(()) => match VirtualKeyboard::open() {
                        Ok(kb) => {
                            log::info("VirtualKeyboard (/dev/uinput) ready immediately after pkexec.");
                            Some(kb)
                        }
                        Err(retry_err) => {
                            let msg = format!(
                                "已完成 /dev/uinput 授权配置（input 用户组权限将在注销重登后生效）: {retry_err}"
                            );
                            log::info(&msg);
                            if !log::is_verbose() {
                                eprintln!("[FolderHop] {msg}");
                            }
                            None
                        }
                    },
                    Err(pk_err) => {
                        log::warn(&format!("pkexec setup skipped/failed: {pk_err}"));
                        log::warn(&err);
                        if !log::is_verbose() {
                            eprintln!("[FolderHop] {err}");
                        }
                        notify_desktop(
                            "FolderHop 需要一次性键盘模拟权限",
                            "请查看终端输出或 ~/.config/folderhop/folderhop.log 中的 /dev/uinput 授权命令，执行后注销重登。",
                        );
                        None
                    }
                }
            } else {
                log::warn(&err);
                if !log::is_verbose() {
                    eprintln!("[FolderHop] {err}");
                }
                None
            }
        }
    };

    let conn = Connection::session().map_err(|e| format!("无法连接 Session D-Bus: {e}"))?;
    let proxy = make_proxy(&conn)?;

    let mut warned_bridge_missing = false;
    while !state.should_exit.load(Ordering::Acquire) {
        let desired_gen = state.config_generation.load(Ordering::Acquire);
        if desired_gen != current_gen {
            current_gen = desired_gen;
            if let Ok(cfg) = state.config.read() {
                if let Err(err) = sync_gnome_shortcut(&cfg.hotkey) {
                    log::warn(&format!("GNOME shortcut sync error: {err}"));
                }
            }
        }

        if ping_ok(&proxy) {
            break;
        }
        if !warned_bridge_missing {
            warned_bridge_missing = true;
            let msg = format!(
                "GNOME 扩展 ({EXT_UUID}) 已自动安装，但尚未被当前 GNOME Shell 加载。首次使用请注销桌面并重新登录一次以激活扩展（FolderHop 正在后台等待上线）..."
            );
            log::warn(&msg);
            if !log::is_verbose() {
                eprintln!("[FolderHop] {msg}");
            }
            notify_desktop(
                "FolderHop GNOME 扩展首次安装完成",
                "请注销桌面并重新登录一次以启用扩展（同时使快捷键和输入权限生效）。",
            );
        }
        std::thread::sleep(Duration::from_millis(500));
    }

    if state.should_exit.load(Ordering::Acquire) {
        return Ok(());
    }

    log::info("Connected to GNOME Shell bridge extension (org.folderhop.GnomeBridge).");

    let (focus_tx, focus_rx) = mpsc::channel::<GnomeWindowInfo>();
    let sig_state = Arc::clone(&state);
    std::thread::Builder::new()
        .name("folderhop-gnome-signals".to_string())
        .spawn(move || {
            let Ok(sig_conn) = Connection::session() else {
                log::warn("Wayland signal thread failed to connect to Session D-Bus.");
                return;
            };
            let Ok(sig_proxy) = make_proxy(&sig_conn) else {
                return;
            };
            let Ok(signals) = sig_proxy.receive_signal("FocusChanged") else {
                log::warn("Wayland signal thread failed to subscribe to FocusChanged.");
                return;
            };
            for msg in signals {
                if sig_state.should_exit.load(Ordering::Acquire) {
                    break;
                }
                let body = msg.body();
                if let Ok(payload) = body.deserialize::<String>() {
                    if let Some(info) = parse_gnome_window_line(&payload) {
                        if focus_tx.send(info).is_err() {
                            break;
                        }
                    }
                }
            }
        })
        .ok();

    let mut pending_fm_id: Option<u64> = None;

    while !state.should_exit.load(Ordering::Acquire) {
        let desired_gen = state.config_generation.load(Ordering::Acquire);
        if desired_gen != current_gen {
            current_gen = desired_gen;
            if let Ok(cfg) = state.config.read() {
                if let Err(err) = sync_gnome_shortcut(&cfg.hotkey) {
                    log::warn(&format!("GNOME shortcut sync error: {err}"));
                }
            }
        }

        if state.take_pending_trigger() {
            handle_trigger(&proxy, &mut vkbd, &state);
        }

        while let Ok(win) = focus_rx.try_recv() {
            handle_focus_changed(&proxy, &mut vkbd, &state, &mut pending_fm_id, win);
        }

        std::thread::sleep(Duration::from_millis(15));
    }

    Ok(())
}

fn notify_desktop(summary: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", "FolderHop", summary, body])
        .spawn();
}
