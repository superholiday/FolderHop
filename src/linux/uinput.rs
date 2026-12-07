use std::ffi::CString;
use std::os::unix::io::RawFd;
use std::process::Command;
use std::time::Duration;

use crate::linux::log;

const EV_SYN: u16 = 0x00;
const SYN_REPORT: u16 = 0x00;
const EV_KEY: u16 = 0x01;

const BUS_USB: u16 = 0x03;

const UI_DEV_CREATE: libc::c_ulong = 0x5501;
const UI_DEV_DESTROY: libc::c_ulong = 0x5502;
const UI_SET_EVBIT: libc::c_ulong = 0x4004_5564;
const UI_SET_KEYBIT: libc::c_ulong = 0x4004_5565;
const UI_DEV_SETUP: libc::c_ulong = 0x405c_5503;

pub const KEY_TAB: u16 = 15;
pub const KEY_ENTER: u16 = 28;
pub const KEY_LEFTCTRL: u16 = 29;
pub const KEY_A: u16 = 30;
pub const KEY_L: u16 = 38;
pub const KEY_LEFTSHIFT: u16 = 42;
pub const KEY_C: u16 = 46;
pub const KEY_V: u16 = 47;
pub const KEY_LEFTALT: u16 = 56;
pub const KEY_DELETE: u16 = 111;

#[repr(C)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

#[repr(C)]
struct UinputSetup {
    id: InputId,
    name: [u8; 80],
    ff_effects_max: u32,
}

const _: () = assert!(std::mem::size_of::<UinputSetup>() == 92);

#[repr(C)]
struct InputEvent {
    time: libc::timeval,
    type_: u16,
    code: u16,
    value: i32,
}

pub fn udev_setup_command_hint() -> String {
    "echo 'KERNEL==\"uinput\", MODE=\"0660\", GROUP=\"input\", OPTIONS+=\"static_node=uinput\"' | sudo tee /etc/udev/rules.d/99-folderhop-uinput.rules && sudo usermod -aG input \"$USER\" && sudo udevadm control --reload-rules && sudo udevadm trigger /dev/uinput".to_string()
}

/// Runs a one-time GUI authorization via `pkexec` to load `uinput`, install the udev rule,
/// add the current user to the `input` group, and apply immediate ACL access via `setfacl` if available.
pub fn request_uinput_setup_via_pkexec() -> Result<(), String> {
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_default();
    let user = user.trim();
    if user.is_empty()
        || !user
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    {
        return Err("无法确定有效的当前用户名以写入 udev/input 组权限".to_string());
    }

    let script = format!(
        "modprobe uinput 2>/dev/null || true\n\
         printf 'KERNEL==\"uinput\", MODE=\"0660\", GROUP=\"input\", OPTIONS+=\"static_node=uinput\"\\n' > /etc/udev/rules.d/99-folderhop-uinput.rules\n\
         usermod -aG input '{user}'\n\
         udevadm control --reload-rules\n\
         udevadm trigger /dev/uinput 2>/dev/null || true\n\
         setfacl -m \"u:{user}:rw\" /dev/uinput 2>/dev/null || true\n"
    );

    let status = Command::new("pkexec")
        .args(["/bin/sh", "-c", &script])
        .status()
        .map_err(|e| format!("无法启动 pkexec ({e})"))?;

    if status.success() {
        log::info("pkexec uinput setup succeeded.");
        Ok(())
    } else {
        Err(format!("pkexec 授权失败或被用户取消 (status={status})"))
    }
}

pub struct VirtualKeyboard {
    fd: RawFd,
}

impl VirtualKeyboard {
    /// Opens `/dev/uinput` and registers a virtual keyboard capable of sending dialog/terminal shortcuts.
    pub fn open() -> Result<Self, String> {
        let dev = CString::new("/dev/uinput").unwrap();
        let fd = unsafe { libc::open(dev.as_ptr(), libc::O_WRONLY | libc::O_NONBLOCK) };
        if fd < 0 {
            let err = std::io::Error::last_os_error();
            let raw = err.raw_os_error().unwrap_or_default();
            if raw == libc::EACCES || raw == libc::EPERM {
                return Err(format!(
                    "无权限访问 /dev/uinput ({err})。请执行一次性授权命令后注销重登:\n  {}",
                    udev_setup_command_hint()
                ));
            }
            if raw == libc::ENOENT {
                return Err(format!(
                    "/dev/uinput 设备不存在 ({err})。请先加载内核模块: sudo modprobe uinput"
                ));
            }
            return Err(format!("打开 /dev/uinput 失败: {err}"));
        }

        let kb = Self { fd };
        kb.configure_device()?;
        Ok(kb)
    }

    fn configure_device(&self) -> Result<(), String> {
        unsafe {
            if libc::ioctl(self.fd, UI_SET_EVBIT, EV_KEY as libc::c_int) < 0 {
                return Err(format!(
                    "uinput UI_SET_EVBIT 失败: {}",
                    std::io::Error::last_os_error()
                ));
            }

            for key in [
                KEY_TAB,
                KEY_ENTER,
                KEY_LEFTCTRL,
                KEY_A,
                KEY_L,
                KEY_LEFTSHIFT,
                KEY_C,
                KEY_V,
                KEY_LEFTALT,
                KEY_DELETE,
            ] {
                if libc::ioctl(self.fd, UI_SET_KEYBIT, key as libc::c_int) < 0 {
                    return Err(format!(
                        "uinput UI_SET_KEYBIT({key}) 失败: {}",
                        std::io::Error::last_os_error()
                    ));
                }
            }

            let mut setup = UinputSetup {
                id: InputId {
                    bustype: BUS_USB,
                    vendor: 0x1234,
                    product: 0x5678,
                    version: 1,
                },
                name: [0u8; 80],
                ff_effects_max: 0,
            };
            let label = b"FolderHop Virtual Keyboard";
            setup.name[..label.len()].copy_from_slice(label);

            if libc::ioctl(self.fd, UI_DEV_SETUP, &setup as *const UinputSetup) < 0 {
                return Err(format!(
                    "uinput UI_DEV_SETUP 失败: {}",
                    std::io::Error::last_os_error()
                ));
            }

            if libc::ioctl(self.fd, UI_DEV_CREATE) < 0 {
                return Err(format!(
                    "uinput UI_DEV_CREATE 失败: {}",
                    std::io::Error::last_os_error()
                ));
            }
        }

        // Allow Mutter / libinput brief time to register the new input device before first keystroke.
        std::thread::sleep(Duration::from_millis(150));
        log::info("VirtualKeyboard (/dev/uinput) initialized.");
        Ok(())
    }

    fn emit(&self, type_: u16, code: u16, value: i32) -> Result<(), String> {
        let ev = InputEvent {
            time: libc::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_,
            code,
            value,
        };
        let ptr = &ev as *const InputEvent as *const libc::c_void;
        let size = std::mem::size_of::<InputEvent>();
        let written = unsafe { libc::write(self.fd, ptr, size) };
        if written as usize != size {
            return Err(format!(
                "uinput write(type={type_}, code={code}, val={value}) 失败: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }

    fn emit_syn(&self) -> Result<(), String> {
        self.emit(EV_SYN, SYN_REPORT, 0)
    }

    pub fn send_key_chord(&self, mods: &[u16], key: u16) -> Result<(), String> {
        for &m in mods {
            self.emit(EV_KEY, m, 1)?;
            self.emit_syn()?;
        }
        if !mods.is_empty() {
            std::thread::sleep(Duration::from_millis(12));
        }

        self.emit(EV_KEY, key, 1)?;
        self.emit_syn()?;
        std::thread::sleep(Duration::from_millis(12));

        self.emit(EV_KEY, key, 0)?;
        self.emit_syn()?;
        if !mods.is_empty() {
            std::thread::sleep(Duration::from_millis(12));
        }

        for &m in mods.iter().rev() {
            self.emit(EV_KEY, m, 0)?;
            self.emit_syn()?;
        }
        Ok(())
    }

    pub fn send_key(&self, key: u16) -> Result<(), String> {
        self.send_key_chord(&[], key)
    }

    /// Focuses the file dialog location/name entry (`Ctrl+L`) and copies its current text (`Ctrl+A -> Ctrl+C`).
    pub fn focus_and_copy_location(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_L)?;
        std::thread::sleep(Duration::from_millis(90));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_A)?;
        std::thread::sleep(Duration::from_millis(35));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_C)?;
        std::thread::sleep(Duration::from_millis(55));
        Ok(())
    }

    /// Pastes the directory path into an already-focused dialog entry, presses `Delete` (clearing any
    /// inline completion suffix), `Enter` (navigating), then `Tab -> Shift+Tab` to dismiss any
    /// lingering GTK3 autocomplete popup and return focus cleanly to the entry.
    pub fn paste_and_enter_dialog(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_A)?;
        std::thread::sleep(Duration::from_millis(25));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_V)?;
        std::thread::sleep(Duration::from_millis(120));
        self.send_key(KEY_DELETE)?;
        std::thread::sleep(Duration::from_millis(25));
        self.send_key(KEY_ENTER)?;
        std::thread::sleep(Duration::from_millis(95));
        self.send_key(KEY_TAB)?;
        std::thread::sleep(Duration::from_millis(25));
        self.send_key_chord(&[KEY_LEFTSHIFT], KEY_TAB)?;
        std::thread::sleep(Duration::from_millis(25));
        Ok(())
    }

    /// Fills a GTK folder-picker location bar (`Ctrl+L -> Ctrl+A -> Ctrl+V -> Delete`) without pressing `Enter`.
    pub fn fill_location_without_enter(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_L)?;
        std::thread::sleep(Duration::from_millis(90));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_A)?;
        std::thread::sleep(Duration::from_millis(35));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_V)?;
        std::thread::sleep(Duration::from_millis(120));
        self.send_key(KEY_DELETE)?;
        std::thread::sleep(Duration::from_millis(25));
        Ok(())
    }

    /// Replaces the currently focused box text (`Ctrl+A -> Ctrl+V`) without pressing `Enter`.
    pub fn paste_text_only(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_A)?;
        std::thread::sleep(Duration::from_millis(25));
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_V)?;
        std::thread::sleep(Duration::from_millis(40));
        Ok(())
    }

    /// Sends `Ctrl+L -> Ctrl+A -> Ctrl+V -> Delete -> Enter -> Tab -> Shift+Tab` into the focused Wayland file dialog.
    pub fn inject_dialog_paste(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL], KEY_L)?;
        std::thread::sleep(Duration::from_millis(90));
        self.paste_and_enter_dialog()
    }

    /// Sends `Ctrl+Shift+V -> Enter` into the focused Wayland terminal.
    pub fn inject_terminal_paste(&self) -> Result<(), String> {
        self.send_key_chord(&[KEY_LEFTCTRL, KEY_LEFTSHIFT], KEY_V)?;
        std::thread::sleep(Duration::from_millis(60));
        self.send_key(KEY_ENTER)?;
        Ok(())
    }
}

impl Drop for VirtualKeyboard {
    fn drop(&mut self) {
        unsafe {
            let _ = libc::ioctl(self.fd, UI_DEV_DESTROY);
            let _ = libc::close(self.fd);
        }
    }
}
