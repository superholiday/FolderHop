use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use zbus::blocking::Connection;

use crate::config::{self, AppConfig, HotkeySpec};
use crate::i18n;
use crate::linux::log;
use crate::linux::uinput::{
    request_uinput_setup_via_pkexec, udev_setup_command_hint, VirtualKeyboard,
};
use crate::linux_logic::{
    add_gnome_custom_keybinding_path, format_gnome_accel, format_gvariant_string,
    parse_gnome_shell_major,
};

pub const EXT_UUID: &str = "folderhop@folderhop.dev";
pub const DBUS_DEST: &str = "org.gnome.Shell";
pub const DBUS_PATH: &str = "/org/folderhop/GnomeBridge";
pub const DBUS_IFACE: &str = "org.folderhop.GnomeBridge";
pub const KEYBINDING_SLOT: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/folderhop/";

const METADATA_LEGACY_JSON: &str = r#"{
  "uuid": "folderhop@folderhop.dev",
  "name": "FolderHop GNOME Bridge",
  "description": "Window focus & clipboard bridge for FolderHop on GNOME Wayland (3.36-44).",
  "shell-version": ["3.36", "3.38", "40", "41", "42", "43", "44"]
}
"#;

const METADATA_ESM_JSON: &str = r#"{
  "uuid": "folderhop@folderhop.dev",
  "name": "FolderHop GNOME Bridge",
  "description": "Window focus & clipboard bridge for FolderHop on GNOME Wayland (45+).",
  "shell-version": ["45", "46", "47", "48", "49"]
}
"#;

const EXTENSION_LEGACY_JS: &str = r#"const { Gio, GLib, Meta, St } = imports.gi;

const IFACE_XML = `
<node>
  <interface name="org.folderhop.GnomeBridge">
    <method name="Ping">
      <arg type="s" direction="out"/>
    </method>
    <method name="GetFocusedWindow">
      <arg type="s" direction="out"/>
    </method>
    <method name="ListWindowsStacking">
      <arg type="s" direction="out"/>
    </method>
    <method name="GetClipboard">
      <arg type="s" direction="out"/>
    </method>
    <method name="SetClipboard">
      <arg type="s" direction="in"/>
    </method>
    <signal name="FocusChanged">
      <arg type="s"/>
    </signal>
  </interface>
</node>`;

function cleanField(val) {
    if (!val)
        return '';
    return String(val).replace(/[\x1f\r\n]/g, ' ');
}

function serializeWindow(win) {
    if (!win)
        return '';
    let id = 0;
    try { id = win.get_id(); } catch (_e) { return ''; }
    let inst = '';
    try { inst = cleanField(win.get_wm_class_instance()); } catch (_e) {}
    let cls = '';
    try { cls = cleanField(win.get_wm_class()); } catch (_e) {}
    let title = '';
    try { title = cleanField(win.get_title()); } catch (_e) {}
    let pid = 0;
    try { pid = win.get_pid() || 0; } catch (_e) {}

    let wt = null;
    try { wt = win.get_window_type(); } catch (_e) {}
    const isDialog = (wt === Meta.WindowType.DIALOG || wt === Meta.WindowType.MODAL_DIALOG) ? 1 : 0;
    const isDesktop = (wt === Meta.WindowType.DESKTOP) ? 1 : 0;
    const isDock = (wt === Meta.WindowType.DOCK) ? 1 : 0;

    let transientId = 0;
    try {
        const parent = win.get_transient_for();
        if (parent)
            transientId = parent.get_id() || 0;
    } catch (_e) {}

    return [id, inst, cls, title, pid, isDialog, isDesktop, isDock, transientId].join('\x1f');
}

class BridgeService {
    Ping() {
        return '1';
    }

    GetFocusedWindow() {
        return serializeWindow(global.display.get_focus_window());
    }

    ListWindowsStacking() {
        let windows = global.get_window_actors()
            .map(a => a.get_meta_window())
            .filter(w => Boolean(w));
        try {
            windows = global.display.sort_windows_by_stacking(windows);
        } catch (_e) {}
        return windows.map(serializeWindow).filter(s => s.length > 0).join('\n');
    }

    GetClipboardAsync(_params, invocation) {
        try {
            St.Clipboard.get_default().get_text(St.ClipboardType.CLIPBOARD, (_cb, text) => {
                invocation.return_value(new GLib.Variant('(s)', [text || '']));
            });
        } catch (_e) {
            invocation.return_value(new GLib.Variant('(s)', ['']));
        }
    }

    SetClipboard(text) {
        St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, text || '');
    }
}

let _dbus = null;
let _focusId = 0;

function init() {}

function enable() {
    const impl = new BridgeService();
    _dbus = Gio.DBusExportedObject.wrapJSObject(IFACE_XML, impl);
    _dbus.export(Gio.DBus.session, '/org/folderhop/GnomeBridge');

    _focusId = global.display.connect('notify::focus-window', () => {
        if (!_dbus)
            return;
        const payload = serializeWindow(global.display.get_focus_window());
        if (payload)
            _dbus.emit_signal('FocusChanged', new GLib.Variant('(s)', [payload]));
    });
}

function disable() {
    if (_focusId) {
        global.display.disconnect(_focusId);
        _focusId = 0;
    }
    if (_dbus) {
        _dbus.unexport();
        _dbus = null;
    }
}
"#;

const EXTENSION_ESM_JS: &str = r#"import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import Meta from 'gi://Meta';
import St from 'gi://St';
import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js';

const IFACE_XML = `
<node>
  <interface name="org.folderhop.GnomeBridge">
    <method name="Ping">
      <arg type="s" direction="out"/>
    </method>
    <method name="GetFocusedWindow">
      <arg type="s" direction="out"/>
    </method>
    <method name="ListWindowsStacking">
      <arg type="s" direction="out"/>
    </method>
    <method name="GetClipboard">
      <arg type="s" direction="out"/>
    </method>
    <method name="SetClipboard">
      <arg type="s" direction="in"/>
    </method>
    <signal name="FocusChanged">
      <arg type="s"/>
    </signal>
  </interface>
</node>`;

function cleanField(val) {
    if (!val)
        return '';
    return String(val).replace(/[\x1f\r\n]/g, ' ');
}

function serializeWindow(win) {
    if (!win)
        return '';
    let id = 0;
    try { id = win.get_id(); } catch (_e) { return ''; }
    let inst = '';
    try { inst = cleanField(win.get_wm_class_instance()); } catch (_e) {}
    let cls = '';
    try { cls = cleanField(win.get_wm_class()); } catch (_e) {}
    let title = '';
    try { title = cleanField(win.get_title()); } catch (_e) {}
    let pid = 0;
    try { pid = win.get_pid() || 0; } catch (_e) {}

    let wt = null;
    try { wt = win.get_window_type(); } catch (_e) {}
    const isDialog = (wt === Meta.WindowType.DIALOG || wt === Meta.WindowType.MODAL_DIALOG) ? 1 : 0;
    const isDesktop = (wt === Meta.WindowType.DESKTOP) ? 1 : 0;
    const isDock = (wt === Meta.WindowType.DOCK) ? 1 : 0;

    let transientId = 0;
    try {
        const parent = win.get_transient_for();
        if (parent)
            transientId = parent.get_id() || 0;
    } catch (_e) {}

    return [id, inst, cls, title, pid, isDialog, isDesktop, isDock, transientId].join('\x1f');
}

class BridgeService {
    Ping() {
        return '1';
    }

    GetFocusedWindow() {
        return serializeWindow(global.display.get_focus_window());
    }

    ListWindowsStacking() {
        let windows = global.get_window_actors()
            .map(a => a.get_meta_window())
            .filter(w => Boolean(w));
        try {
            windows = global.display.sort_windows_by_stacking(windows);
        } catch (_e) {}
        return windows.map(serializeWindow).filter(s => s.length > 0).join('\n');
    }

    GetClipboardAsync(_params, invocation) {
        try {
            St.Clipboard.get_default().get_text(St.ClipboardType.CLIPBOARD, (_cb, text) => {
                invocation.return_value(new GLib.Variant('(s)', [text || '']));
            });
        } catch (_e) {
            invocation.return_value(new GLib.Variant('(s)', ['']));
        }
    }

    SetClipboard(text) {
        St.Clipboard.get_default().set_text(St.ClipboardType.CLIPBOARD, text || '');
    }
}

export default class FolderHopExtension extends Extension {
    enable() {
        const impl = new BridgeService();
        this._dbus = Gio.DBusExportedObject.wrapJSObject(IFACE_XML, impl);
        this._dbus.export(Gio.DBus.session, '/org/folderhop/GnomeBridge');

        this._focusId = global.display.connect('notify::focus-window', () => {
            if (!this._dbus)
                return;
            const payload = serializeWindow(global.display.get_focus_window());
            if (payload)
                this._dbus.emit_signal('FocusChanged', new GLib.Variant('(s)', [payload]));
        });
    }

    disable() {
        if (this._focusId) {
            global.display.disconnect(this._focusId);
            this._focusId = 0;
        }
        if (this._dbus) {
            this._dbus.unexport();
            this._dbus = null;
        }
    }
}
"#;

pub fn extension_dir() -> PathBuf {
    let data_home = std::env::var("XDG_DATA_HOME")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            Path::new(&home).join(".local").join("share")
        });
    data_home.join("gnome-shell").join("extensions").join(EXT_UUID)
}

fn detect_gnome_major() -> Option<u32> {
    let out = Command::new("gnome-shell").arg("--version").output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    parse_gnome_shell_major(&stdout)
}

fn write_if_changed(path: &Path, content: &str) -> Result<bool, String> {
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return Ok(false);
        }
    }
    fs::write(path, content).map_err(|e| format!("写入 {} 失败: {e}", path.display()))?;
    Ok(true)
}

/// Installs/updates the embedded GNOME Shell bridge extension and enables it.
/// Returns `Ok(true)` if files were newly created or updated.
pub fn ensure_gnome_extension_installed() -> Result<bool, String> {
    let major = detect_gnome_major();
    let use_esm = major.map(|m| m >= 45).unwrap_or(false);
    let (meta_json, ext_js) = if use_esm {
        (METADATA_ESM_JSON, EXTENSION_ESM_JS)
    } else {
        (METADATA_LEGACY_JSON, EXTENSION_LEGACY_JS)
    };

    let dir = extension_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("创建扩展目录 {} 失败: {e}", dir.display()))?;

    let mut changed = false;
    changed |= write_if_changed(&dir.join("metadata.json"), meta_json)?;
    changed |= write_if_changed(&dir.join("extension.js"), ext_js)?;

    log::info(&format!(
        "GNOME extension ({}) ready at {} (major={major:?}, esm={use_esm}, updated={changed})",
        EXT_UUID,
        dir.display()
    ));

    if let Ok(out) = Command::new("gnome-extensions")
        .args(["enable", EXT_UUID])
        .output()
    {
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            log::debug(&format!(
                "gnome-extensions enable returned {}: {}",
                out.status,
                stderr.trim()
            ));
        }
    } else if let Ok(out) = Command::new("gnome-shell-extension-tool")
        .args(["-e", EXT_UUID])
        .output()
    {
        if !out.status.success() {
            log::debug("gnome-shell-extension-tool -e returned non-zero");
        }
    }

    // Also pre-register in `org.gnome.shell enabled-extensions` so GNOME Shell activates
    // the newly copied extension immediately after the next session login.
    if let Ok(cur_ext) = run_gsettings(&["get", "org.gnome.shell", "enabled-extensions"]) {
        let next_ext = add_gnome_custom_keybinding_path(&cur_ext, EXT_UUID);
        if next_ext != cur_ext {
            if let Err(err) =
                run_gsettings(&["set", "org.gnome.shell", "enabled-extensions", &next_ext])
            {
                log::debug(&format!("Pre-enabling GNOME extension in gsettings failed: {err}"));
            } else {
                log::info(&format!(
                    "Pre-registered {EXT_UUID} in org.gnome.shell enabled-extensions."
                ));
            }
        }
    }

    Ok(changed)
}

fn run_gsettings(args: &[&str]) -> Result<String, String> {
    let out = Command::new("gsettings")
        .args(args)
        .output()
        .map_err(|e| format!("执行 gsettings 失败: {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("gsettings {} 失败: {}", args.join(" "), stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Binds `spec` in GNOME's custom keyboard shortcuts to invoke `<current_exe> --trigger`.
pub fn sync_gnome_shortcut(spec: &HotkeySpec) -> Result<(), String> {
    let accel = format_gnome_accel(spec)
        .ok_or_else(|| format!("当前热键 vk=0x{:x} 暂不支持自动映射到 GNOME 快捷键", spec.vk))?;
    let exe = std::env::current_exe().map_err(|e| format!("获取当前程序路径失败: {e}"))?;
    let trigger_cmd = format!("\"{}\" --trigger", exe.display());

    const MEDIA_KEYS_SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys";
    const CUSTOM_SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";

    let current_list = run_gsettings(&["get", MEDIA_KEYS_SCHEMA, "custom-keybindings"])?;
    let next_list = add_gnome_custom_keybinding_path(&current_list, KEYBINDING_SLOT);
    if next_list != current_list {
        run_gsettings(&["set", MEDIA_KEYS_SCHEMA, "custom-keybindings", &next_list])?;
    }

    let custom_rel = format!("{CUSTOM_SCHEMA}:{KEYBINDING_SLOT}");
    run_gsettings(&["set", &custom_rel, "name", &format_gvariant_string("FolderHop Jump")])?;
    run_gsettings(&["set", &custom_rel, "command", &format_gvariant_string(&trigger_cmd)])?;
    run_gsettings(&["set", &custom_rel, "binding", &format_gvariant_string(&accel)])?;

    log::info(&format!(
        "Synced GNOME shortcut: binding='{accel}', command='{trigger_cmd}'"
    ));
    Ok(())
}

pub fn ping_bridge() -> Result<(), String> {
    let conn = Connection::session().map_err(|e| format!("连接 Session D-Bus 失败: {e}"))?;
    let proxy = zbus::blocking::Proxy::new(&conn, DBUS_DEST, DBUS_PATH, DBUS_IFACE)
        .map_err(|e| format!("创建 D-Bus 代理失败: {e}"))?;
    let reply: String = proxy
        .call("Ping", &())
        .map_err(|e| format!("调用 {DBUS_IFACE}.Ping 失败: {e}"))?;
    if reply.trim() == "1" {
        Ok(())
    } else {
        Err(format!("意外的 Ping 返回值: {reply}"))
    }
}

/// Interactive CLI helper for `--setup-wayland`.
pub fn run_setup_wayland_cli() {
    println!("FolderHop Wayland (GNOME) 环境检查与配置：");

    match ensure_gnome_extension_installed() {
        Ok(updated) => println!(
            "  [OK] GNOME Shell 扩展已就绪: {} (本次{})",
            extension_dir().display(),
            if updated { "已写入/更新" } else { "已是最新" }
        ),
        Err(e) => println!("  [ERR] 安装 GNOME 扩展失败: {e}"),
    }

    let sys_lang = i18n::detect_system_lang();
    let cfg_path = config::config_path();
    let runtime_cfg = config::load_or_create(&cfg_path, sys_lang)
        .map(|(_, rt)| rt)
        .unwrap_or_else(|_| config::validate_config(&AppConfig::default(), sys_lang).unwrap());

    match sync_gnome_shortcut(&runtime_cfg.hotkey) {
        Ok(()) => println!(
            "  [OK] GNOME 系统快捷键已绑定为: {}",
            runtime_cfg.app.hotkey
        ),
        Err(e) => println!("  [ERR] 绑定 GNOME 系统快捷键失败: {e}"),
    }

    match VirtualKeyboard::open() {
        Ok(_vk) => println!("  [OK] /dev/uinput 虚拟键盘权限正常。"),
        Err(e) => {
            println!("  [WARN] /dev/uinput 暂不可用：{e}");
            println!("  正在尝试通过系统密码框 (pkexec) 请求一次性授权...");
            match request_uinput_setup_via_pkexec() {
                Ok(()) => match VirtualKeyboard::open() {
                    Ok(_vk) => println!("  [OK] /dev/uinput 授权成功并可立即使用！"),
                    Err(_) => println!("  [OK] udev 规则与 input 组权限已写入，注销重登后即可生效。"),
                },
                Err(pk_err) => {
                    println!("  [WARN] pkexec 自动授权未完成: {pk_err}");
                    println!("  可改用手动命令授权后注销重新登录：");
                    println!("    {}", udev_setup_command_hint());
                }
            }
        }
    }

    match ping_bridge() {
        Ok(()) => println!("  [OK] GNOME Shell 桥接扩展已在线响应。"),
        Err(e) => {
            println!("  [WARN] GNOME Shell 桥接扩展尚未激活 ({e})。");
            println!("  首次安装/更新扩展或修改 udev/input 组权限后，请在桌面**注销并重新登录**使 GNOME Shell 加载扩展。");
        }
    }
}
