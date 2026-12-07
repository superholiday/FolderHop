use std::time::{Duration, Instant};

use arboard::Clipboard;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt, KeyButMask, Window};
use x11rb::protocol::xtest::ConnectionExt as XTestExt;
use x11rb::rust_connection::RustConnection;

use crate::linux::log;
use crate::linux_logic::{is_plain_save_filename, vk_to_x11_keysym, CLIPBOARD_PROBE_SENTINEL};

pub struct X11Atoms {
    pub net_active_window: Atom,
    pub net_client_list_stacking: Atom,
    pub net_wm_name: Atom,
    pub utf8_string: Atom,
    pub net_wm_pid: Atom,
    pub net_wm_window_type: Atom,
    pub net_wm_window_type_dialog: Atom,
    pub net_wm_window_type_desktop: Atom,
    pub net_wm_window_type_dock: Atom,
    pub wm_transient_for: Atom,
    pub wm_window_role: Atom,
}

impl X11Atoms {
    pub fn intern(conn: &RustConnection) -> Result<Self, String> {
        let get = |name: &[u8]| -> Result<Atom, String> {
            conn.intern_atom(false, name)
                .map_err(|e| format!("intern_atom error: {e}"))?
                .reply()
                .map(|r| r.atom)
                .map_err(|e| format!("intern_atom reply error: {e}"))
        };

        Ok(Self {
            net_active_window: get(b"_NET_ACTIVE_WINDOW")?,
            net_client_list_stacking: get(b"_NET_CLIENT_LIST_STACKING")?,
            net_wm_name: get(b"_NET_WM_NAME")?,
            utf8_string: get(b"UTF8_STRING")?,
            net_wm_pid: get(b"_NET_WM_PID")?,
            net_wm_window_type: get(b"_NET_WM_WINDOW_TYPE")?,
            net_wm_window_type_dialog: get(b"_NET_WM_WINDOW_TYPE_DIALOG")?,
            net_wm_window_type_desktop: get(b"_NET_WM_WINDOW_TYPE_DESKTOP")?,
            net_wm_window_type_dock: get(b"_NET_WM_WINDOW_TYPE_DOCK")?,
            wm_transient_for: AtomEnum::WM_TRANSIENT_FOR.into(),
            wm_window_role: get(b"WM_WINDOW_ROLE")?,
        })
    }
}

pub fn get_active_window(conn: &RustConnection, root: Window, atoms: &X11Atoms) -> Option<Window> {
    let reply = conn
        .get_property(false, root, atoms.net_active_window, AtomEnum::WINDOW, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    let win = reply.value32()?.next()?;
    if win == 0 {
        None
    } else {
        Some(win)
    }
}

pub fn get_client_list_stacking(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
) -> Vec<Window> {
    let Ok(cookie) = conn.get_property(
        false,
        root,
        atoms.net_client_list_stacking,
        AtomEnum::WINDOW,
        0,
        4096,
    ) else {
        return Vec::new();
    };
    let Ok(reply) = cookie.reply() else {
        return Vec::new();
    };
    reply
        .value32()
        .map(|it| it.collect())
        .unwrap_or_default()
}

pub fn get_wm_class(conn: &RustConnection, win: Window) -> (String, String) {
    let Ok(cookie) = conn.get_property(false, win, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 256)
    else {
        return (String::new(), String::new());
    };
    let Ok(reply) = cookie.reply() else {
        return (String::new(), String::new());
    };
    let parts: Vec<&[u8]> = reply.value.split(|&b| b == 0).collect();
    let inst = parts
        .first()
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    let cls = parts
        .get(1)
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();
    (inst, cls)
}

pub fn get_window_title(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> String {
    if let Ok(cookie) =
        conn.get_property(false, win, atoms.net_wm_name, atoms.utf8_string, 0, 1024)
    {
        if let Ok(reply) = cookie.reply() {
            if !reply.value.is_empty() {
                return String::from_utf8_lossy(&reply.value).into_owned();
            }
        }
    }

    if let Ok(cookie) =
        conn.get_property(false, win, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 1024)
    {
        if let Ok(reply) = cookie.reply() {
            if !reply.value.is_empty() {
                return String::from_utf8_lossy(&reply.value).into_owned();
            }
        }
    }

    String::new()
}

pub fn get_window_pid(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> Option<u32> {
    let reply = conn
        .get_property(false, win, atoms.net_wm_pid, AtomEnum::CARDINAL, 0, 1)
        .ok()?
        .reply()
        .ok()?;
    let pid = reply.value32()?.next();
    pid
}

pub fn get_window_types(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> Vec<Atom> {
    let Ok(cookie) = conn.get_property(
        false,
        win,
        atoms.net_wm_window_type,
        AtomEnum::ATOM,
        0,
        32,
    ) else {
        return Vec::new();
    };
    let Ok(reply) = cookie.reply() else {
        return Vec::new();
    };
    reply
        .value32()
        .map(|it| it.collect())
        .unwrap_or_default()
}

pub fn get_transient_parent(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> Option<Window> {
    let Ok(cookie) =
        conn.get_property(false, win, atoms.wm_transient_for, AtomEnum::WINDOW, 0, 1)
    else {
        return None;
    };
    let Ok(reply) = cookie.reply() else {
        return None;
    };
    reply
        .value32()
        .and_then(|mut it| it.next())
        .filter(|&parent| parent != 0)
}

pub fn has_transient_parent(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> bool {
    get_transient_parent(conn, win, atoms).is_some()
}

pub fn get_window_role(conn: &RustConnection, win: Window, atoms: &X11Atoms) -> String {
    let Ok(cookie) =
        conn.get_property(false, win, atoms.wm_window_role, AtomEnum::STRING, 0, 256)
    else {
        return String::new();
    };
    let Ok(reply) = cookie.reply() else {
        return String::new();
    };
    if reply.value.is_empty() {
        return String::new();
    }
    String::from_utf8_lossy(&reply.value)
        .trim_end_matches('\0')
        .trim()
        .to_string()
}

pub fn is_window_still_active(
    conn: &RustConnection,
    root: Window,
    atoms: &X11Atoms,
    win: Window,
) -> bool {
    get_active_window(conn, root, atoms) == Some(win)
}

pub fn check_xtest_available(conn: &RustConnection) -> Result<(u8, u16), String> {
    let reply = conn
        .xtest_get_version(2, 2)
        .map_err(|e| format!("xtest_get_version send error: {e}"))?
        .reply()
        .map_err(|e| format!("xtest_get_version reply error: {e}"))?;
    Ok((reply.major_version, reply.minor_version))
}

/// Resolves an X11 KeySym into a KeyCode using the server's current keyboard mapping.
pub fn keysym_to_keycode(conn: &RustConnection, keysym: u32) -> Option<u8> {
    let min_kc = conn.setup().min_keycode;
    let max_kc = conn.setup().max_keycode;
    let count = max_kc.saturating_sub(min_kc).saturating_add(1);
    let mapping = conn.get_keyboard_mapping(min_kc, count).ok()?.reply().ok()?;
    let per = mapping.keysyms_per_keycode as usize;
    if per == 0 {
        return None;
    }

    for (idx, chunk) in mapping.keysyms.chunks(per).enumerate() {
        if chunk.iter().take(2).any(|&ks| ks == keysym) {
            return Some(min_kc + idx as u8);
        }
    }
    for (idx, chunk) in mapping.keysyms.chunks(per).enumerate() {
        if chunk.iter().any(|&ks| ks == keysym) {
            return Some(min_kc + idx as u8);
        }
    }
    None
}

pub fn vk_to_keycode(conn: &RustConnection, vk: u32) -> Option<u8> {
    let ks = vk_to_x11_keysym(vk)?;
    keysym_to_keycode(conn, ks)
}

/// Waits briefly until physical keyboard modifier keys are released so subsequent XTest events
/// are not combined with held `Ctrl`/`Alt`/`Shift`/`Super`.
pub fn wait_for_modifiers_release(conn: &RustConnection, max_wait_ms: u64) {
    let mod_keycodes: Vec<u8> = [
        0xFFE3, // Control_L
        0xFFE4, // Control_R
        0xFFE9, // Alt_L
        0xFFEA, // Alt_R
        0xFFE1, // Shift_L
        0xFFE2, // Shift_R
        0xFFEB, // Super_L
        0xFFEC, // Super_R
    ]
    .into_iter()
    .filter_map(|ks| keysym_to_keycode(conn, ks))
    .collect();

    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    while Instant::now() < deadline {
        if let Ok(cookie) = conn.query_keymap() {
            if let Ok(reply) = cookie.reply() {
                let any_down = mod_keycodes.iter().any(|&kc| {
                    let byte = (kc / 8) as usize;
                    let bit = 1u8 << (kc % 8);
                    byte < reply.keys.len() && (reply.keys[byte] & bit) != 0
                });
                if !any_down {
                    return;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(12));
    }

    // Force-release any stuck modifiers via XTest as a safety fallback.
    for kc in mod_keycodes {
        let _ = conn.xtest_fake_input(3, kc, 0, x11rb::NONE, 0, 0, 0); // KeyRelease = 3
    }
    let _ = conn.flush();
}

/// Polls pointer button state until primary mouse buttons are released (so return-to-dialog
/// injection doesn't fire mid-drag/click), returning `false` on timeout.
pub fn wait_for_mouse_release(conn: &RustConnection, root: Window, max_wait_ms: u64) -> bool {
    let buttons_mask =
        u16::from(KeyButMask::BUTTON1 | KeyButMask::BUTTON2 | KeyButMask::BUTTON3);
    let deadline = Instant::now() + Duration::from_millis(max_wait_ms);
    while Instant::now() < deadline {
        if let Ok(cookie) = conn.query_pointer(root) {
            if let Ok(reply) = cookie.reply() {
                if (u16::from(reply.mask) & buttons_mask) == 0 {
                    return true;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(12));
    }
    false
}

pub fn send_key_chord(conn: &RustConnection, mod_keysyms: &[u32], key_keysym: u32) -> bool {
    let Some(main_kc) = keysym_to_keycode(conn, key_keysym) else {
        log::warn(&format!("keysym_to_keycode returned None for 0x{key_keysym:x}"));
        return false;
    };
    let mod_kcs: Vec<u8> = mod_keysyms
        .iter()
        .filter_map(|&ks| keysym_to_keycode(conn, ks))
        .collect();

    log::debug(&format!(
        "send_key_chord: mods={mod_kcs:?}, main_kc={main_kc} (keysym=0x{key_keysym:x})"
    ));

    let fake = |event_type: u8, kc: u8| {
        if let Err(err) = conn.xtest_fake_input(event_type, kc, 0, x11rb::NONE, 0, 0, 0) {
            log::warn(&format!("xtest_fake_input(type={event_type}, kc={kc}) error: {err}"));
        }
    };

    for &kc in &mod_kcs {
        fake(2, kc); // KeyPress
    }
    if !mod_kcs.is_empty() {
        let _ = conn.flush();
        std::thread::sleep(Duration::from_millis(12));
    }

    fake(2, main_kc);
    let _ = conn.flush();
    std::thread::sleep(Duration::from_millis(12));

    fake(3, main_kc); // KeyRelease
    let _ = conn.flush();
    if !mod_kcs.is_empty() {
        std::thread::sleep(Duration::from_millis(12));
    }

    for &kc in mod_kcs.iter().rev() {
        fake(3, kc);
    }
    let _ = conn.flush();
    true
}

pub fn send_key(conn: &RustConnection, keysym: u32) -> bool {
    send_key_chord(conn, &[], keysym)
}

/// Pastes `text` into the focused X11 window using `Ctrl+L -> Ctrl+A -> Ctrl+V -> Delete -> Return -> Tab -> Shift+Tab`
/// (Open/Save dialogs, preserving any existing Save filename), `Ctrl+L -> Ctrl+A -> Ctrl+V -> Delete` when
/// `skip_enter` is true (GTK folder-picker dialogs), or `Ctrl+Shift+V -> Return` (terminals),
/// preserving and restoring any previous clipboard text.
pub fn inject_via_clipboard_paste(
    conn: &RustConnection,
    text: &str,
    for_terminal: bool,
    skip_enter: bool,
) -> bool {
    let mut cb = match Clipboard::new() {
        Ok(cb) => cb,
        Err(err) => {
            log::warn(&format!("Clipboard::new() failed: {err}"));
            return false;
        }
    };
    let prev_text = cb.get_text().ok();

    const XK_CONTROL_L: u32 = 0xFFE3;
    const XK_SHIFT_L: u32 = 0xFFE1;
    const XK_TAB: u32 = 0xFF09;
    const XK_RETURN: u32 = 0xFF0D;
    const XK_DELETE: u32 = 0xFFFF;
    const XK_C: u32 = b'c' as u32;
    const XK_L: u32 = b'l' as u32;
    const XK_A: u32 = b'a' as u32;
    const XK_V: u32 = b'v' as u32;

    let mode = if for_terminal {
        "terminal"
    } else if skip_enter {
        "folder-picker, no-enter"
    } else {
        "dialog"
    };
    log::info(&format!("Injecting path via clipboard ({mode}): {text}"));

    if for_terminal {
        if let Err(err) = cb.set_text(text.to_string()) {
            log::warn(&format!("Clipboard::set_text() failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(40));
        send_key_chord(conn, &[XK_CONTROL_L, XK_SHIFT_L], XK_V);
        std::thread::sleep(Duration::from_millis(60));
        send_key(conn, XK_RETURN);
        std::thread::sleep(Duration::from_millis(160));
    } else if skip_enter {
        if let Err(err) = cb.set_text(text.to_string()) {
            log::warn(&format!("Clipboard::set_text() failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(35));
        send_key_chord(conn, &[XK_CONTROL_L], XK_L);
        std::thread::sleep(Duration::from_millis(90));
        send_key_chord(conn, &[XK_CONTROL_L], XK_A);
        std::thread::sleep(Duration::from_millis(35));
        send_key_chord(conn, &[XK_CONTROL_L], XK_V);
        std::thread::sleep(Duration::from_millis(120));
        send_key(conn, XK_DELETE);
        std::thread::sleep(Duration::from_millis(25));
        std::thread::sleep(Duration::from_millis(140));
    } else {
        // Focus location/name box (`Ctrl+L`) and probe whether a plain Save filename is present.
        let mut orig_filename: Option<String> = None;
        if cb.set_text(CLIPBOARD_PROBE_SENTINEL.to_string()).is_ok() {
            std::thread::sleep(Duration::from_millis(30));
            send_key_chord(conn, &[XK_CONTROL_L], XK_L);
            std::thread::sleep(Duration::from_millis(90));
            send_key_chord(conn, &[XK_CONTROL_L], XK_A);
            std::thread::sleep(Duration::from_millis(35));
            send_key_chord(conn, &[XK_CONTROL_L], XK_C);
            std::thread::sleep(Duration::from_millis(55));
            if let Ok(copied) = cb.get_text() {
                if is_plain_save_filename(&copied) {
                    log::debug(&format!("Captured existing Save filename: {copied}"));
                    orig_filename = Some(copied);
                }
            }
        } else {
            send_key_chord(conn, &[XK_CONTROL_L], XK_L);
            std::thread::sleep(Duration::from_millis(90));
        }

        if let Err(err) = cb.set_text(text.to_string()) {
            log::warn(&format!("Clipboard::set_text() failed: {err}"));
            return false;
        }
        std::thread::sleep(Duration::from_millis(35));

        send_key_chord(conn, &[XK_CONTROL_L], XK_A);
        std::thread::sleep(Duration::from_millis(25));
        send_key_chord(conn, &[XK_CONTROL_L], XK_V);
        std::thread::sleep(Duration::from_millis(130));
        send_key(conn, XK_DELETE);
        std::thread::sleep(Duration::from_millis(25));
        send_key(conn, XK_RETURN);
        std::thread::sleep(Duration::from_millis(95));
        send_key(conn, XK_TAB);
        std::thread::sleep(Duration::from_millis(25));
        send_key_chord(conn, &[XK_SHIFT_L], XK_TAB);
        std::thread::sleep(Duration::from_millis(25));

        if let Some(fname) = orig_filename {
            std::thread::sleep(Duration::from_millis(40));
            if cb.set_text(fname.clone()).is_ok() {
                std::thread::sleep(Duration::from_millis(30));
                send_key_chord(conn, &[XK_CONTROL_L], XK_A);
                std::thread::sleep(Duration::from_millis(25));
                send_key_chord(conn, &[XK_CONTROL_L], XK_V);
                std::thread::sleep(Duration::from_millis(40));
                log::debug(&format!("Restored Save filename: {fname}"));
            }
        }
        std::thread::sleep(Duration::from_millis(140));
    }

    // Restore any previous clipboard text.
    if let Some(old) = prev_text {
        let _ = cb.set_text(old);
        std::thread::sleep(Duration::from_millis(20));
    }
    log::info(&format!("Clipboard injection finished ({mode})."));
    true
}
