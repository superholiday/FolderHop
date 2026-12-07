use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Allow, ConnectionExt, EventMask, GrabMode, KeyButMask, KeyPressEvent, ModMask, Window,
};
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

use crate::config::{BypassModifier, HotkeySpec};
use crate::linux::file_manager::{get_file_manager_path_for_window, get_topmost_file_manager_path};
use crate::linux::log;
use crate::linux::x11_util::{
    check_xtest_available, get_active_window, get_client_list_stacking, get_transient_parent,
    get_window_role, get_window_title, get_window_types, get_wm_class, has_transient_parent,
    inject_via_clipboard_paste, is_window_still_active, vk_to_keycode, wait_for_modifiers_release,
    wait_for_mouse_release, X11Atoms,
};
use crate::linux::LinuxSharedState;
use crate::linux_logic::{
    build_posix_cd_command, classify_file_manager, format_dialog_path,
    is_gtk_folder_picker_dialog, is_linux_file_dialog, is_linux_terminal_class,
};

struct GrabbedKey {
    keycode: u8,
    mods: u16,
}

pub fn run_x11_event_loop(state: Arc<LinuxSharedState>) -> Result<(), String> {
    let (conn, screen_num) =
        x11rb::connect(None).map_err(|e| format!("无法连接到 X11 显示服务器: {e}"))?;
    let root = conn.setup().roots[screen_num].root;
    let atoms = X11Atoms::intern(&conn)?;

    match check_xtest_available(&conn) {
        Ok((maj, min)) => log::info(&format!("X11 connected: root=0x{root:x}, XTest={maj}.{min}")),
        Err(err) => log::warn(&format!("X11 connected: root=0x{root:x}, XTest unavailable: {err}")),
    }

    conn.change_window_attributes(
        root,
        &x11rb::protocol::xproto::ChangeWindowAttributesAux::new()
            .event_mask(EventMask::PROPERTY_CHANGE),
    )
    .map_err(|e| format!("监听 X11 根窗口事件失败: {e}"))?;
    let _ = conn.flush();

    let mut current_gen = 0u64;
    let mut active_grab: Option<GrabbedKey> = None;

    while !state.should_exit.load(Ordering::Acquire) {
        let desired_gen = state.config_generation.load(Ordering::Acquire);
        if desired_gen != current_gen {
            current_gen = desired_gen;
            if let Some(old) = active_grab.take() {
                ungrab_hotkey(&conn, root, &old);
            }
            if let Ok(cfg) = state.config.read() {
                active_grab = grab_hotkey(&conn, root, &cfg.hotkey);
            }
        }

        match conn.poll_for_event() {
            Ok(Some(event)) => match event {
                Event::PropertyNotify(ev) if ev.atom == atoms.net_active_window => {
                    handle_active_window_change(&conn, root, &atoms, &state);
                }
                Event::KeyPress(ev) => {
                    handle_key_press(&conn, root, &atoms, &state, &ev);
                }
                Event::Error(err) => {
                    log::warn(&format!("X11 error event: {err:?}"));
                }
                _ => {}
            },
            Ok(None) => {
                std::thread::sleep(Duration::from_millis(12));
            }
            Err(e) => {
                return Err(format!("X11 事件循环中断: {e}"));
            }
        }
    }

    if let Some(old) = active_grab.take() {
        ungrab_hotkey(&conn, root, &old);
    }
    Ok(())
}

fn build_mod_mask(spec: &HotkeySpec) -> u16 {
    let mut mask = 0u16;
    if spec.ctrl {
        mask |= u16::from(ModMask::CONTROL);
    }
    if spec.alt {
        mask |= u16::from(ModMask::M1);
    }
    if spec.shift {
        mask |= u16::from(ModMask::SHIFT);
    }
    if spec.win {
        mask |= u16::from(ModMask::M4);
    }
    mask
}

fn lock_variants() -> [u16; 4] {
    [
        0,
        u16::from(ModMask::LOCK),               // CapsLock
        u16::from(ModMask::M2),                 // NumLock
        u16::from(ModMask::LOCK | ModMask::M2), // CapsLock + NumLock
    ]
}

fn grab_hotkey(conn: &RustConnection, root: Window, spec: &HotkeySpec) -> Option<GrabbedKey> {
    let Some(keycode) = vk_to_keycode(conn, spec.vk) else {
        log::warn(&format!(
            "grab_hotkey failed: vk=0x{:x} could not be mapped to an X11 keycode",
            spec.vk
        ));
        return None;
    };
    let mods = build_mod_mask(spec);
    log::info(&format!(
        "grab_hotkey: vk=0x{:x}, keycode={keycode}, mods=0x{mods:x} (ctrl={}, alt={}, shift={}, win={})",
        spec.vk, spec.ctrl, spec.alt, spec.shift, spec.win
    ));

    let mut succeeded = 0usize;
    for extra in lock_variants() {
        let mask = mods | extra;
        match conn.grab_key(
            false,
            root,
            ModMask::from(mask),
            keycode,
            GrabMode::ASYNC,
            GrabMode::SYNC,
        ) {
            Ok(cookie) => {
                if let Err(err) = cookie.check() {
                    log::warn(&format!(
                        "grab_key failed for keycode={keycode}, mod_mask=0x{mask:x}: {err:?}"
                    ));
                } else {
                    succeeded += 1;
                }
            }
            Err(err) => {
                log::warn(&format!(
                    "grab_key send failed for keycode={keycode}, mod_mask=0x{mask:x}: {err}"
                ));
            }
        }
    }
    let _ = conn.flush();
    log::info(&format!(
        "grab_hotkey summary: {succeeded}/4 lock variants grabbed on root=0x{root:x}"
    ));
    Some(GrabbedKey { keycode, mods })
}

fn ungrab_hotkey(conn: &RustConnection, root: Window, grabbed: &GrabbedKey) {
    for extra in lock_variants() {
        let _ = conn.ungrab_key(grabbed.keycode, root, ModMask::from(grabbed.mods | extra));
    }
    let _ = conn.flush();
}

fn is_x11_bypass_down(conn: &RustConnection, root: Window, bypass: BypassModifier) -> bool {
    if bypass == BypassModifier::None {
        return false;
    }
    let Ok(cookie) = conn.query_pointer(root) else {
        return false;
    };
    let Ok(reply) = cookie.reply() else {
        return false;
    };
    let state = u16::from(reply.mask);
    match bypass {
        BypassModifier::Shift => (state & u16::from(KeyButMask::SHIFT)) != 0,
        BypassModifier::Alt => (state & u16::from(KeyButMask::MOD1)) != 0,
        BypassModifier::Ctrl => (state & u16::from(KeyButMask::CONTROL)) != 0,
        BypassModifier::None => false,
    }
}

fn handle_active_window_change(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
    state: &Arc<LinuxSharedState>,
) {
    let Some(active) = get_active_window(conn, root, atoms) else {
        return;
    };
    let types = get_window_types(conn, active, atoms);
    if types.contains(&atoms.net_wm_window_type_dock) {
        return;
    }
    if types.contains(&atoms.net_wm_window_type_desktop) {
        log::debug(&format!("Active window 0x{active:x} is desktop; clearing pending_fm"));
        state.set_pending_file_manager(0);
        return;
    }

    let (inst, cls) = get_wm_class(conn, active);
    let role = get_window_role(conn, active, atoms);
    let title = get_window_title(conn, active, atoms);
    let is_dialog = types.contains(&atoms.net_wm_window_type_dialog);
    let has_parent = has_transient_parent(conn, active, atoms);
    let fm_kind = classify_file_manager(&inst, &cls);
    let is_dlg_target = is_linux_file_dialog(&inst, &cls, &role, &title, is_dialog, has_parent);

    log::debug(&format!(
        "Active change: win=0x{active:x} class=({inst}/{cls}) role='{role}' title='{title}' is_dialog={is_dialog} has_parent={has_parent} fm_kind={fm_kind:?} is_file_dialog={is_dlg_target} pending_fm=0x{:x}",
        state.peek_pending_file_manager()
    ));

    let Ok(cfg_guard) = state.config.read() else {
        return;
    };
    let click_to_switch = cfg_guard.app.click_to_switch;
    let bypass = cfg_guard.bypass_modifier;
    let folder_picker_auto_enter = cfg_guard.app.folder_picker_auto_enter;
    drop(cfg_guard);

    if is_dlg_target {
        let fm_win = state.take_pending_file_manager();
        if fm_win == 0 {
            log::debug("Return-to-dialog skipped: no pending_fm");
            return;
        }
        if state.paused.load(Ordering::Acquire) {
            log::debug("Return-to-dialog skipped: paused");
            return;
        }
        if state.is_switching.load(Ordering::Acquire) {
            log::debug("Return-to-dialog skipped: already switching");
            return;
        }
        if state.is_in_cooldown() {
            log::debug("Return-to-dialog skipped: in cooldown");
            return;
        }
        if !click_to_switch {
            log::debug("Return-to-dialog skipped: click_to_switch disabled");
            return;
        }
        if is_x11_bypass_down(conn, root, bypass) {
            log::debug("Return-to-dialog skipped: bypass modifier held");
            return;
        }

        state.is_switching.store(true, Ordering::Release);
        if !wait_for_mouse_release(conn, root, 450) {
            log::debug("Return-to-dialog aborted: mouse button still held");
            state.mark_switch_finished();
            state.is_switching.store(false, Ordering::Release);
            return;
        }
        std::thread::sleep(Duration::from_millis(40));
        if is_window_still_active(conn, root, atoms, active) {
            if let Some(path) = get_file_manager_path_for_window(conn, atoms, fm_win) {
                let path_str = format_dialog_path(&path);
                let skip_enter = !folder_picker_auto_enter
                    && is_gtk_folder_picker_dialog(&inst, &cls, &role, &title);
                let ok = inject_via_clipboard_paste(conn, &path_str, false, skip_enter);
                log::info(&format!(
                    "Return-to-dialog sync -> win=0x{active:x} path='{path_str}' skip_enter={skip_enter} ok={ok}"
                ));
            } else {
                log::warn(&format!(
                    "Return-to-dialog failed: could not resolve path for fm_win=0x{fm_win:x}"
                ));
            }
        } else {
            log::debug("Return-to-dialog aborted: dialog no longer active");
        }
        state.mark_switch_finished();
        state.is_switching.store(false, Ordering::Release);
        return;
    }

    if fm_kind.is_some() {
        if state.paused.load(Ordering::Acquire)
            || state.is_switching.load(Ordering::Acquire)
            || !click_to_switch
            || is_x11_bypass_down(conn, root, bypass)
        {
            state.set_pending_file_manager(0);
        } else {
            state.set_pending_file_manager(active);
        }
        return;
    }

    if state.peek_pending_file_manager() != 0
        && has_transient_file_dialog(conn, root, atoms, active)
    {
        log::debug(&format!(
            "Active window 0x{active:x} owns a transient file dialog; preserving pending_fm=0x{:x}",
            state.peek_pending_file_manager()
        ));
        return;
    }

    state.set_pending_file_manager(0);
}

fn has_transient_file_dialog(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
    owner: Window,
) -> bool {
    let stacking = get_client_list_stacking(conn, root, atoms);
    for &win in stacking.iter().rev() {
        if win == owner {
            continue;
        }
        if get_transient_parent(conn, win, atoms) != Some(owner) {
            continue;
        }
        let (inst, cls) = get_wm_class(conn, win);
        let role = get_window_role(conn, win, atoms);
        let title = get_window_title(conn, win, atoms);
        let types = get_window_types(conn, win, atoms);
        let is_dialog = types.contains(&atoms.net_wm_window_type_dialog);
        if is_linux_file_dialog(&inst, &cls, &role, &title, is_dialog, true) {
            return true;
        }
    }
    false
}

fn handle_key_press(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
    state: &Arc<LinuxSharedState>,
    ev: &KeyPressEvent,
) {
    let replay = || {
        let _ = conn.allow_events(Allow::REPLAY_KEYBOARD, ev.time);
        let _ = conn.flush();
    };

    if state.paused.load(Ordering::Acquire)
        || state.is_switching.load(Ordering::Acquire)
        || state.recording_hotkey.load(Ordering::Acquire)
    {
        log::debug(&format!(
            "KeyPress keycode={} state={:?} replayed (paused={}, switching={}, recording={})",
            ev.detail,
            ev.state,
            state.paused.load(Ordering::Acquire),
            state.is_switching.load(Ordering::Acquire),
            state.recording_hotkey.load(Ordering::Acquire),
        ));
        replay();
        return;
    }

    let Some(active) = get_active_window(conn, root, atoms) else {
        log::debug(&format!(
            "KeyPress keycode={} state={:?} replayed (no active window)",
            ev.detail, ev.state
        ));
        replay();
        return;
    };

    let (inst, cls) = get_wm_class(conn, active);
    let role = get_window_role(conn, active, atoms);
    let title = get_window_title(conn, active, atoms);
    let types = get_window_types(conn, active, atoms);
    let is_dialog = types.contains(&atoms.net_wm_window_type_dialog);
    let has_parent = has_transient_parent(conn, active, atoms);

    let is_dialog_target = is_linux_file_dialog(&inst, &cls, &role, &title, is_dialog, has_parent);
    let is_term_target = !is_dialog_target && is_linux_terminal_class(&inst, &cls);

    log::info(&format!(
        "KeyPress keycode={} state={:?} active=0x{active:x} class=({inst}/{cls}) role='{role}' title='{title}' is_dialog={is_dialog} has_parent={has_parent} -> dialog={is_dialog_target}, term={is_term_target}",
        ev.detail, ev.state
    ));

    if !is_dialog_target && !is_term_target {
        log::debug("KeyPress replayed (active window is neither file dialog nor terminal).");
        replay();
        return;
    }

    // Swallow hotkey and release passive grab cleanly before injecting path/command.
    let _ = conn.allow_events(Allow::ASYNC_KEYBOARD, ev.time);
    let _ = conn.flush();

    let Some(path) = get_topmost_file_manager_path(conn, root, atoms) else {
        log::warn("Hotkey matched target window, but no file manager path could be resolved.");
        return;
    };

    state.is_switching.store(true, Ordering::Release);
    wait_for_modifiers_release(conn, 250);

    if is_window_still_active(conn, root, atoms, active) {
        if is_term_target {
            let cmd = build_posix_cd_command(&path);
            let ok = inject_via_clipboard_paste(conn, &cmd, true, false);
            log::info(&format!("Hotkey terminal jump -> cmd='{cmd}' ok={ok}"));
        } else {
            let path_str = format_dialog_path(&path);
            let folder_picker_auto_enter = state
                .config
                .read()
                .map(|c| c.app.folder_picker_auto_enter)
                .unwrap_or(true);
            let skip_enter = !folder_picker_auto_enter
                && is_gtk_folder_picker_dialog(&inst, &cls, &role, &title);
            let ok = inject_via_clipboard_paste(conn, &path_str, false, skip_enter);
            log::info(&format!(
                "Hotkey dialog jump -> path='{path_str}' skip_enter={skip_enter} ok={ok}"
            ));
        }
    } else {
        log::debug("Hotkey jump aborted: target window lost focus before injection.");
    }

    state.mark_switch_finished();
    state.is_switching.store(false, Ordering::Release);
}
