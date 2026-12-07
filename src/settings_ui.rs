use std::path::Path;
use std::sync::Arc;

use eframe::egui;

use crate::autostart;
use crate::config::{self, AppConfig};
use crate::i18n::{self, Lang, LangSetting};

#[cfg(windows)]
use windows::core::PCWSTR;
#[cfg(windows)]
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND};
#[cfg(windows)]
use windows::Win32::System::Threading::CreateMutexW;
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LWIN, VK_RWIN};
#[cfg(windows)]
use windows::Win32::UI::Shell::ShellExecuteW;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[cfg(windows)]
use crate::tray::{WM_APP_RELOAD_CONFIG, WM_APP_SET_RECORDING};
#[cfg(windows)]
use crate::winutil::{
    find_existing_settings_window, force_foreground, is_key_down, is_windows_dark_theme,
    notify_daemon_message, to_wide,
};

const EMBEDDED_ICO: &[u8] = include_bytes!("../assets/folderhop.ico");

/// Launches the FolderHop settings UI (single-instance).
pub fn run_settings_window() {
    #[cfg(windows)]
    let mutex_handle = {
        let mutex_name = to_wide(r"Global\FolderHop_Settings_Mutex");
        let mutex = unsafe { CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) };
        let Ok(h) = mutex else {
            return;
        };
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            if let Some(existing) = find_existing_settings_window() {
                force_foreground(existing);
            }
            unsafe {
                let _ = CloseHandle(h);
            }
            return;
        }
        h
    };

    #[cfg(target_os = "linux")]
    let linux_sock_path = {
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        let path = linux_settings_socket_path();
        if let Ok(mut stream) = UnixStream::connect(&path) {
            let _ = stream.write_all(b"RAISE\n");
            return;
        }
        let _ = std::fs::remove_file(&path);
        path
    };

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
    let initial_title = i18n::strings(runtime_cfg.lang).settings_title.clone();

    #[cfg(target_os = "linux")]
    let (init_h, min_h) = (545.0, 500.0);
    #[cfg(not(target_os = "linux"))]
    let (init_h, min_h) = (515.0, 470.0);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(&initial_title)
        .with_inner_size([520.0, init_h])
        .with_min_inner_size([460.0, min_h])
        .with_resizable(false)
        .with_maximize_button(false);

    if let Some(icon) = load_embedded_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    #[cfg(windows)]
    let renderer = eframe::Renderer::Wgpu;
    #[cfg(not(windows))]
    let renderer = eframe::Renderer::Glow;

    let options = eframe::NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };

    let dark_mode = is_system_dark_theme();
    #[cfg(target_os = "linux")]
    let sock_for_creator = linux_sock_path.clone();

    let _ = eframe::run_native(
        &initial_title,
        options,
        Box::new(move |cc| {
            configure_system_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, dark_mode);
            #[cfg(target_os = "linux")]
            spawn_linux_raise_listener(sock_for_creator, cc.egui_ctx.clone());
            Ok(Box::new(SettingsApp::new(
                cc,
                app_cfg,
                runtime_cfg.lang_setting,
                initial_autostart,
            )))
        }),
    );

    #[cfg(target_os = "linux")]
    let _ = std::fs::remove_file(&linux_sock_path);

    #[cfg(windows)]
    unsafe {
        let _ = CloseHandle(mutex_handle);
    }
}

struct SettingsApp {
    hotkey: String,
    click_to_switch: bool,
    bypass_modifier: String,
    folder_picker_auto_enter: bool,
    lang_setting: LangSetting,
    autostart: bool,
    initial_autostart: bool,
    recording: bool,
    error_msg: Option<String>,
    last_title_lang: Lang,
    header_logo: Option<egui::TextureHandle>,
}

impl SettingsApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        app: AppConfig,
        lang_setting: LangSetting,
        autostart: bool,
    ) -> Self {
        let lang = lang_setting.resolve();
        let header_logo = decode_ico_to_rgba_for_size(EMBEDDED_ICO, 64).map(|icon| {
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            cc.egui_ctx
                .load_texture("folderhop_header_logo", img, egui::TextureOptions::LINEAR)
        });
        Self {
            hotkey: app.hotkey,
            click_to_switch: app.click_to_switch,
            bypass_modifier: normalize_bypass_choice(&app.bypass_modifier),
            folder_picker_auto_enter: app.folder_picker_auto_enter,
            lang_setting,
            autostart,
            initial_autostart: autostart,
            recording: false,
            error_msg: None,
            last_title_lang: lang,
            header_logo,
        }
    }

    fn preview_lang(&self) -> Lang {
        self.lang_setting.resolve()
    }

    fn start_recording(&mut self) {
        self.recording = true;
        self.error_msg = None;
        notify_recording(true);
    }

    fn stop_recording(&mut self) {
        if self.recording {
            self.recording = false;
            notify_recording(false);
        }
    }

    fn handle_recording_input(&mut self, ctx: &egui::Context, preview_lang: Lang) {
        if !self.recording {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = ev
            else {
                continue;
            };

            let win_down = is_super_down(modifiers);
            let ctrl = modifiers.ctrl;
            let alt = modifiers.alt;
            let shift = modifiers.shift;

            if key == egui::Key::Escape && !ctrl && !alt && !shift && !win_down {
                self.stop_recording();
                self.error_msg = None;
                return;
            }

            let Some(key_token) = egui_key_to_token(key) else {
                continue;
            };

            let candidate = format_recorded_hotkey(ctrl, alt, shift, win_down, key_token);
            match config::parse_hotkey(&candidate, preview_lang) {
                Ok(_) => {
                    self.hotkey = candidate;
                    self.error_msg = None;
                    self.stop_recording();
                }
                Err(err) => {
                    self.error_msg = Some(err);
                }
            }
            return;
        }
    }

    fn save_and_close(&mut self, ctx: &egui::Context) {
        let target_lang = self.preview_lang();
        let cfg = AppConfig {
            hotkey: self.hotkey.trim().to_string(),
            click_to_switch: self.click_to_switch,
            bypass_modifier: self.bypass_modifier.clone(),
            folder_picker_auto_enter: self.folder_picker_auto_enter,
            language: self.lang_setting.as_config_str().to_string(),
        };

        if let Err(e) = config::validate_config(&cfg, target_lang) {
            self.error_msg = Some(e);
            return;
        }

        let cfg_path = config::config_path();
        if let Err(e) = config::save_config(&cfg_path, &cfg, target_lang) {
            self.error_msg = Some(e);
            return;
        }

        if self.autostart != self.initial_autostart {
            if let Err(e) = autostart::set_autostart(self.autostart, target_lang) {
                self.error_msg = Some(e);
                return;
            }
            self.initial_autostart = self.autostart;
        }

        self.stop_recording();
        notify_reload();
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl Drop for SettingsApp {
    fn drop(&mut self) {
        self.stop_recording();
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let lang = self.preview_lang();
        let strs = i18n::strings(lang);

        if lang != self.last_title_lang {
            self.last_title_lang = lang;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(strs.settings_title.clone()));
        }

        self.handle_recording_input(ctx, lang);

        let dark = ctx.style().visuals.dark_mode;
        let subtle_text = if dark {
            egui::Color32::from_rgb(165, 173, 186)
        } else {
            egui::Color32::from_rgb(95, 103, 115)
        };
        let accent = if dark {
            egui::Color32::from_rgb(245, 178, 52)
        } else {
            egui::Color32::from_rgb(208, 128, 14)
        };
        let card_fill = if dark {
            egui::Color32::from_rgb(36, 40, 48)
        } else {
            egui::Color32::from_rgb(255, 255, 255)
        };
        let card_stroke = if dark {
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(56, 62, 74))
        } else {
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(225, 229, 235))
        };

        egui::TopBottomPanel::bottom("footer_bar")
            .frame(
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(18.0, 12.0))
                    .fill(ctx.style().visuals.window_fill),
            )
            .show(ctx, |ui| {
                ui.separator();
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(&strs.settings_open_config_dir)
                                    .size(12.5)
                                    .color(subtle_text),
                            )
                            .frame(false),
                        )
                        .clicked()
                    {
                        open_config_folder();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            egui::RichText::new(&strs.settings_btn_save)
                                .strong()
                                .color(egui::Color32::WHITE),
                        )
                        .fill(if dark {
                            egui::Color32::from_rgb(37, 99, 235)
                        } else {
                            egui::Color32::from_rgb(29, 78, 216)
                        })
                        .min_size(egui::vec2(76.0, 30.0));

                        if ui.add(save_btn).clicked() {
                            self.save_and_close(ctx);
                        }

                        if ui
                            .add(
                                egui::Button::new(&strs.settings_btn_cancel)
                                    .min_size(egui::vec2(72.0, 30.0)),
                            )
                            .clicked()
                        {
                            self.stop_recording();
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        if ui
                            .add(
                                egui::Button::new(&strs.settings_btn_defaults)
                                    .min_size(egui::vec2(78.0, 30.0)),
                            )
                            .clicked()
                        {
                            self.stop_recording();
                            let def = AppConfig::default();
                            self.hotkey = def.hotkey;
                            self.click_to_switch = def.click_to_switch;
                            self.bypass_modifier = def.bypass_modifier;
                            self.folder_picker_auto_enter = def.folder_picker_auto_enter;
                            self.lang_setting = LangSetting::Auto;
                            self.error_msg = None;
                        }
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .inner_margin(egui::Margin::symmetric(18.0, 14.0))
                    .fill(ctx.style().visuals.window_fill),
            )
            .show(ctx, |ui| {
                // Header
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.header_logo {
                        ui.image((tex.id(), egui::vec2(34.0, 34.0)));
                        ui.add_space(4.0);
                    }
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("FolderHop")
                                    .size(20.0)
                                    .strong()
                                    .color(accent),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                                    .size(12.5)
                                    .color(subtle_text),
                            );
                        });
                        ui.label(
                            egui::RichText::new(&strs.settings_subtitle)
                                .size(12.5)
                                .color(subtle_text),
                        );
                    });
                });
                ui.add_space(12.0);

                // Card 1: Shortcut
                section_card(ui, &strs.settings_section_shortcut, card_fill, card_stroke, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(&strs.settings_hotkey_label);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(&strs.settings_hotkey_reset).clicked() {
                                self.stop_recording();
                                self.hotkey = "Ctrl+G".to_string();
                                self.error_msg = None;
                            }

                            let btn_text = if self.recording {
                                strs.settings_hotkey_recording.clone()
                            } else {
                                format!("{}   ({})", self.hotkey, strs.settings_hotkey_hint)
                            };
                            let mut btn = egui::Button::new(
                                egui::RichText::new(btn_text).strong(),
                            )
                            .min_size(egui::vec2(170.0, 28.0));

                            if self.recording {
                                btn = btn.stroke(egui::Stroke::new(1.5_f32, accent));
                            }

                            if ui.add(btn).clicked() {
                                if self.recording {
                                    self.stop_recording();
                                } else {
                                    self.start_recording();
                                }
                            }
                        });
                    });
                });

                ui.add_space(10.0);

                // Card 2: Auto-Sync
                section_card(ui, &strs.settings_section_sync, card_fill, card_stroke, |ui| {
                    ui.checkbox(&mut self.click_to_switch, &strs.menu_return_sync);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(&strs.settings_bypass_label);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let selected_label = bypass_display_label(
                                &self.bypass_modifier,
                                &strs.settings_bypass_none,
                            );
                            egui::ComboBox::from_id_salt("bypass_modifier_combo")
                                .selected_text(selected_label)
                                .width(150.0)
                                .show_ui(ui, |ui| {
                                    for val in ["Shift", "Alt", "Ctrl", "None"] {
                                        let label =
                                            bypass_display_label(val, &strs.settings_bypass_none);
                                        ui.selectable_value(
                                            &mut self.bypass_modifier,
                                            val.to_string(),
                                            label,
                                        );
                                    }
                                });
                        });
                    });
                    #[cfg(target_os = "linux")]
                    {
                        ui.add_space(6.0);
                        ui.checkbox(
                            &mut self.folder_picker_auto_enter,
                            &strs.settings_folder_picker_auto_enter,
                        );
                    }
                });

                ui.add_space(10.0);

                // Card 3: General & System
                section_card(ui, &strs.settings_section_general, card_fill, card_stroke, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(&strs.settings_language_label);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let current_lang_label = match self.lang_setting {
                                LangSetting::Auto => strs.menu_lang_auto.clone(),
                                LangSetting::Fixed(l) => l.native_name().to_string(),
                            };
                            egui::ComboBox::from_id_salt("language_combo")
                                .selected_text(current_lang_label)
                                .width(190.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(
                                        &mut self.lang_setting,
                                        LangSetting::Auto,
                                        &strs.menu_lang_auto,
                                    );
                                    ui.separator();
                                    for &item in Lang::ALL {
                                        ui.selectable_value(
                                            &mut self.lang_setting,
                                            LangSetting::Fixed(item),
                                            item.native_name(),
                                        );
                                    }
                                });
                        });
                    });
                    ui.add_space(6.0);
                    ui.checkbox(&mut self.autostart, &strs.menu_autostart);
                });

                if let Some(err) = &self.error_msg {
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new(err)
                            .size(12.5)
                            .color(egui::Color32::from_rgb(220, 68, 68)),
                    );
                }
            });
    }
}

fn section_card(
    ui: &mut egui::Ui,
    title: &str,
    fill: egui::Color32,
    stroke: egui::Stroke,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).size(13.0).strong());
            ui.add_space(8.0);
            add_contents(ui);
        });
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

fn bypass_display_label<'a>(val: &'a str, none_label: &'a str) -> &'a str {
    if val.eq_ignore_ascii_case("None") {
        none_label
    } else {
        val
    }
}

fn open_config_folder() {
    let cfg = config::config_path();
    let dir = cfg.parent().unwrap_or_else(|| Path::new("."));
    #[cfg(windows)]
    {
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
    #[cfg(not(windows))]
    {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

fn notify_recording(active: bool) {
    #[cfg(windows)]
    notify_daemon_message(WM_APP_SET_RECORDING, usize::from(active));
    #[cfg(target_os = "linux")]
    crate::linux::notify_daemon_ipc(if active { "REC:1\n" } else { "REC:0\n" });
    #[cfg(not(any(windows, target_os = "linux")))]
    let _ = active;
}

fn notify_reload() {
    #[cfg(windows)]
    notify_daemon_message(WM_APP_RELOAD_CONFIG, 0);
    #[cfg(target_os = "linux")]
    crate::linux::notify_daemon_ipc("RELOAD\n");
}

fn is_super_down(modifiers: egui::Modifiers) -> bool {
    #[cfg(windows)]
    {
        let _ = modifiers;
        is_key_down(VK_LWIN.0) || is_key_down(VK_RWIN.0)
    }
    #[cfg(not(windows))]
    {
        modifiers.mac_cmd
    }
}

fn is_system_dark_theme() -> bool {
    #[cfg(windows)]
    {
        is_windows_dark_theme()
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(theme) = std::env::var("GTK_THEME") {
            if theme.to_ascii_lowercase().contains("dark") {
                return true;
            }
        }
        for (schema, key) in [
            ("org.ukui.style", "style-name"),
            ("com.deepin.dde.appearance", "gtk-theme"),
            ("org.gnome.desktop.interface", "color-scheme"),
        ] {
            if let Ok(out) = std::process::Command::new("gsettings")
                .args(["get", schema, key])
                .output()
            {
                if out.status.success() {
                    let s = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                    if s.contains("dark") || s.contains("black") {
                        return true;
                    }
                }
            }
        }
        false
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        false
    }
}

#[cfg(target_os = "linux")]
fn linux_settings_socket_path() -> std::path::PathBuf {
    if let Ok(rt) = std::env::var("XDG_RUNTIME_DIR") {
        let trimmed = rt.trim();
        if !trimmed.is_empty() {
            return Path::new(trimmed).join("folderhop-settings.sock");
        }
    }
    std::path::PathBuf::from("/tmp/folderhop-settings.sock")
}

#[cfg(target_os = "linux")]
fn spawn_linux_raise_listener(sock_path: std::path::PathBuf, ctx: egui::Context) {
    use std::io::Read;
    use std::os::unix::net::UnixListener;

    let Ok(listener) = UnixListener::bind(&sock_path) else {
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else {
                break;
            };
            let mut buf = [0u8; 64];
            if let Ok(n) = s.read(&mut buf) {
                let msg = String::from_utf8_lossy(&buf[..n]);
                if msg.contains("RAISE") {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint();
                }
            }
        }
    });
}

fn egui_key_to_token(key: egui::Key) -> Option<&'static str> {
    use egui::Key;
    match key {
        Key::A => Some("A"),
        Key::B => Some("B"),
        Key::C => Some("C"),
        Key::D => Some("D"),
        Key::E => Some("E"),
        Key::F => Some("F"),
        Key::G => Some("G"),
        Key::H => Some("H"),
        Key::I => Some("I"),
        Key::J => Some("J"),
        Key::K => Some("K"),
        Key::L => Some("L"),
        Key::M => Some("M"),
        Key::N => Some("N"),
        Key::O => Some("O"),
        Key::P => Some("P"),
        Key::Q => Some("Q"),
        Key::R => Some("R"),
        Key::S => Some("S"),
        Key::T => Some("T"),
        Key::U => Some("U"),
        Key::V => Some("V"),
        Key::W => Some("W"),
        Key::X => Some("X"),
        Key::Y => Some("Y"),
        Key::Z => Some("Z"),
        Key::Num0 => Some("0"),
        Key::Num1 => Some("1"),
        Key::Num2 => Some("2"),
        Key::Num3 => Some("3"),
        Key::Num4 => Some("4"),
        Key::Num5 => Some("5"),
        Key::Num6 => Some("6"),
        Key::Num7 => Some("7"),
        Key::Num8 => Some("8"),
        Key::Num9 => Some("9"),
        Key::F1 => Some("F1"),
        Key::F2 => Some("F2"),
        Key::F3 => Some("F3"),
        Key::F4 => Some("F4"),
        Key::F5 => Some("F5"),
        Key::F6 => Some("F6"),
        Key::F7 => Some("F7"),
        Key::F8 => Some("F8"),
        Key::F9 => Some("F9"),
        Key::F10 => Some("F10"),
        Key::F11 => Some("F11"),
        Key::F12 => Some("F12"),
        Key::F13 => Some("F13"),
        Key::F14 => Some("F14"),
        Key::F15 => Some("F15"),
        Key::F16 => Some("F16"),
        Key::F17 => Some("F17"),
        Key::F18 => Some("F18"),
        Key::F19 => Some("F19"),
        Key::F20 => Some("F20"),
        Key::F21 => Some("F21"),
        Key::F22 => Some("F22"),
        Key::F23 => Some("F23"),
        Key::F24 => Some("F24"),
        Key::Space => Some("Space"),
        Key::Tab => Some("Tab"),
        Key::Enter => Some("Enter"),
        Key::Backtick => Some("`"),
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

fn configure_system_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    #[cfg(windows)]
    let candidates: &[(&str, &str)] = &[
        ("win_segoeui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("win_msyh", r"C:\Windows\Fonts\msyh.ttc"),
        ("win_yugoth", r"C:\Windows\Fonts\YuGothR.ttc"),
        ("win_malgun", r"C:\Windows\Fonts\malgun.ttf"),
        ("win_leelaw", r"C:\Windows\Fonts\LeelawUI.ttf"),
        ("win_nirmala", r"C:\Windows\Fonts\Nirmala.ttf"),
        ("win_tahoma", r"C:\Windows\Fonts\tahoma.ttf"),
    ];
    #[cfg(not(windows))]
    let candidates: &[(&str, &str)] = &[
        ("linux_noto_sans", "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf"),
        ("linux_dejavu", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
        ("linux_liberation", "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"),
        ("linux_noto_cjk_ttc", "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"),
        ("linux_noto_cjk_sc", "/usr/share/fonts/truetype/noto/NotoSansSC-Regular.otf"),
        ("linux_wqy", "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc"),
        ("linux_noto_thai", "/usr/share/fonts/truetype/noto/NotoSansThai-Regular.ttf"),
        ("linux_noto_arabic", "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf"),
        ("linux_noto_devanagari", "/usr/share/fonts/truetype/noto/NotoSansDevanagari-Regular.ttf"),
    ];

    let mut loaded_names = Vec::new();
    for &(name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), egui::FontData::from_owned(bytes));
            loaded_names.push(name.to_owned());
        }
    }

    if !loaded_names.is_empty() {
        let family = fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default();
        let existing = std::mem::take(family);
        *family = loaded_names;
        family.extend(existing);
    }

    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context, dark: bool) {
    let mut visuals = if dark {
        let mut v = egui::Visuals::dark();
        v.window_fill = egui::Color32::from_rgb(24, 27, 33);
        v.panel_fill = v.window_fill;
        v
    } else {
        let mut v = egui::Visuals::light();
        v.window_fill = egui::Color32::from_rgb(244, 246, 249);
        v.panel_fill = v.window_fill;
        v
    };
    visuals.window_rounding = egui::Rounding::same(8.0);
    visuals.widgets.noninteractive.rounding = egui::Rounding::same(6.0);
    visuals.widgets.inactive.rounding = egui::Rounding::same(6.0);
    visuals.widgets.hovered.rounding = egui::Rounding::same(6.0);
    visuals.widgets.active.rounding = egui::Rounding::same(6.0);

    let mut style = (*ctx.style()).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}

/// Decodes the embedded multi-resolution `.ico` into `egui::IconData` (prefers 32x32).
pub fn load_embedded_icon() -> Option<egui::IconData> {
    decode_ico_to_rgba(EMBEDDED_ICO)
}

pub fn decode_ico_to_rgba(ico: &[u8]) -> Option<egui::IconData> {
    decode_ico_to_rgba_for_size(ico, 32)
}

pub fn decode_ico_to_rgba_for_size(ico: &[u8], target_size: u32) -> Option<egui::IconData> {
    if ico.len() < 6 {
        return None;
    }
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let ico_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if reserved != 0 || ico_type != 1 || count == 0 || ico.len() < 6 + count * 16 {
        return None;
    }

    let mut best: Option<(u32, usize, usize)> = None;
    for i in 0..count {
        let entry = &ico[6 + i * 16..6 + (i + 1) * 16];
        let w = if entry[0] == 0 { 256 } else { entry[0] as u32 };
        let bpp = u16::from_le_bytes([entry[6], entry[7]]);
        let size = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]) as usize;
        let offset = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]) as usize;
        if bpp != 32 || offset + size > ico.len() || size < 40 {
            continue;
        }
        if ico[offset..].starts_with(b"\x89PNG") {
            continue;
        }
        let dist = w.abs_diff(target_size);
        if best.map(|(bd, _, _)| dist < bd).unwrap_or(true) {
            best = Some((dist, offset, size));
        }
    }

    let (_dist, offset, size) = best?;
    let img = &ico[offset..offset + size];
    let header_size = u32::from_le_bytes([img[0], img[1], img[2], img[3]]) as usize;
    if header_size < 40 || img.len() < header_size {
        return None;
    }
    let width = i32::from_le_bytes([img[4], img[5], img[6], img[7]]) as u32;
    let total_height = i32::from_le_bytes([img[8], img[9], img[10], img[11]]) as u32;
    let bpp = u16::from_le_bytes([img[14], img[15]]);
    let height = total_height / 2;
    if bpp != 32 || width == 0 || height == 0 {
        return None;
    }

    let pixel_bytes = (width as usize) * (height as usize) * 4;
    if img.len() < header_size + pixel_bytes {
        return None;
    }

    let dib = &img[header_size..header_size + pixel_bytes];
    let mut rgba = vec![0u8; pixel_bytes];
    let row_bytes = (width as usize) * 4;
    for y in 0..height as usize {
        // DIB scanlines are bottom-up; convert to top-down RGBA.
        let src_row = &dib[(height as usize - 1 - y) * row_bytes..(height as usize - y) * row_bytes];
        let dst_row = &mut rgba[y * row_bytes..(y + 1) * row_bytes];
        for x in 0..width as usize {
            let s = x * 4;
            dst_row[s] = src_row[s + 2];
            dst_row[s + 1] = src_row[s + 1];
            dst_row[s + 2] = src_row[s];
            dst_row[s + 3] = src_row[s + 3];
        }
    }

    Some(egui::IconData {
        rgba,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_ico_decodes_to_rgba() {
        let icon32 = load_embedded_icon().expect("embedded folderhop.ico 32px must decode");
        assert_eq!(icon32.width, 32);
        assert_eq!(icon32.height, 32);
        assert_eq!(icon32.rgba.len(), 32 * 32 * 4);
        assert_eq!(icon32.rgba[3], 0, "top-left pixel should be transparent");

        let icon64 = decode_ico_to_rgba_for_size(EMBEDDED_ICO, 64)
            .expect("embedded folderhop.ico 64px must decode");
        assert_eq!(icon64.width, 64);
        assert_eq!(icon64.height, 64);
        assert_eq!(icon64.rgba.len(), 64 * 64 * 4);
        let center_idx = (32 * 64 + 32) * 4;
        assert!(
            icon64.rgba[center_idx + 3] > 200,
            "center pixel should be opaque"
        );
    }

    #[test]
    fn recorded_hotkey_formatting() {
        let cases = [
            (true, false, false, false, "G", "Ctrl+G"),
            (true, false, true, false, "F12", "Ctrl+Shift+F12"),
            (false, true, false, false, "Space", "Alt+Space"),
            (false, false, false, true, "`", "Win+`"),
        ];
        for (c, a, s, w, k, expected) in cases {
            let formatted = format_recorded_hotkey(c, a, s, w, k);
            assert_eq!(formatted, expected);
            assert!(config::parse_hotkey(&formatted, Lang::En).is_ok());
        }
    }
}
