pub mod autostart;
pub mod config;
pub mod i18n;
pub mod linux_logic;
pub mod log;
#[cfg(feature = "egui-ui")]
pub mod settings_ui;
#[cfg(all(windows, not(feature = "egui-ui")))]
#[path = "settings_ui_win32.rs"]
pub mod settings_ui;

#[cfg(windows)]
pub mod dialog;
#[cfg(windows)]
pub mod explorer;
#[cfg(windows)]
pub mod hook;
#[cfg(windows)]
pub mod terminal;
#[cfg(windows)]
pub mod tray;
#[cfg(windows)]
pub mod winutil;

#[cfg(target_os = "linux")]
pub mod linux;
