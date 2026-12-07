use std::sync::atomic::Ordering;
use std::sync::Arc;

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, MenuItem, StandardItem, SubMenu};
use ksni::{Icon, ToolTip, Tray};

use crate::autostart;
use crate::config;
use crate::i18n::{self, fmt1, Lang, LangSetting};
use crate::linux::{log, LinuxSharedState};
use crate::settings_ui::load_embedded_icon;

#[derive(Clone)]
pub struct LinuxTrayHandle {
    handle: Option<Handle<FolderHopTray>>,
}

impl LinuxTrayHandle {
    pub fn refresh(&self) {
        if let Some(h) = &self.handle {
            h.update(|_| {});
        }
    }

    pub fn shutdown(self) {
        if let Some(h) = self.handle {
            h.shutdown();
        }
    }
}

struct FolderHopTray {
    state: Arc<LinuxSharedState>,
    icon_argb: Vec<Icon>,
}

impl FolderHopTray {
    fn active_lang(&self) -> Lang {
        self.state
            .config
            .read()
            .map(|c| c.lang)
            .unwrap_or_else(|_| i18n::detect_system_lang())
    }

    fn apply_language(&self, setting: LangSetting) {
        let resolved = setting.resolve();
        let updated_app = {
            let mut guard = self.state.config.write().unwrap();
            guard.lang_setting = setting;
            guard.lang = resolved;
            guard.app.language = setting.as_config_str().to_string();
            guard.app.clone()
        };
        self.state.config_generation.fetch_add(1, Ordering::AcqRel);
        let _ = config::save_config(&config::config_path(), &updated_app, resolved);
    }
}

impl Tray for FolderHopTray {
    fn id(&self) -> String {
        "folderhop".to_string()
    }

    fn title(&self) -> String {
        "FolderHop".to_string()
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        self.icon_argb.clone()
    }

    fn tool_tip(&self) -> ToolTip {
        let paused = self.state.paused.load(Ordering::Acquire);
        let (hotkey, lang) = self
            .state
            .config
            .read()
            .map(|c| (c.app.hotkey.clone(), c.lang))
            .unwrap_or_else(|_| ("Alt+G".to_string(), i18n::detect_system_lang()));
        let strs = i18n::strings(lang);
        let tpl = if paused {
            &strs.tooltip_paused
        } else {
            &strs.tooltip_running
        };
        let desc = fmt1(tpl, "{hotkey}", &hotkey);
        ToolTip {
            title: "FolderHop".to_string(),
            description: desc,
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        open_settings_subprocess();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let paused = self.state.paused.load(Ordering::Acquire);
        let (click_switch, hotkey_label, lang_setting, lang) = self
            .state
            .config
            .read()
            .map(|c| {
                (
                    c.app.click_to_switch,
                    c.app.hotkey.clone(),
                    c.lang_setting,
                    c.lang,
                )
            })
            .unwrap_or_else(|_| {
                (
                    true,
                    "Alt+G".to_string(),
                    LangSetting::Auto,
                    i18n::detect_system_lang(),
                )
            });
        let strs = i18n::strings(lang);
        let autostart_on = autostart::is_autostart_enabled();

        let mut lang_submenu: Vec<MenuItem<Self>> = Vec::with_capacity(Lang::ALL.len() + 2);
        lang_submenu.push(
            CheckmarkItem {
                label: strs.menu_lang_auto.clone(),
                checked: lang_setting == LangSetting::Auto,
                activate: Box::new(|this: &mut Self| {
                    this.apply_language(LangSetting::Auto);
                }),
                ..Default::default()
            }
            .into(),
        );
        lang_submenu.push(MenuItem::Separator);
        for &item_lang in Lang::ALL {
            lang_submenu.push(
                CheckmarkItem {
                    label: item_lang.native_name().to_string(),
                    checked: lang_setting == LangSetting::Fixed(item_lang),
                    activate: Box::new(move |this: &mut Self| {
                        this.apply_language(LangSetting::Fixed(item_lang));
                    }),
                    ..Default::default()
                }
                .into(),
            );
        }

        vec![
            StandardItem {
                label: format!("FolderHop v{} ({hotkey_label})", env!("CARGO_PKG_VERSION")),
                enabled: false,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: strs.menu_settings.clone(),
                activate: Box::new(|_| open_settings_subprocess()),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            CheckmarkItem {
                label: if paused {
                    strs.menu_resume.clone()
                } else {
                    strs.menu_pause.clone()
                },
                checked: paused,
                activate: Box::new(|this: &mut Self| {
                    this.state.paused.fetch_xor(true, Ordering::AcqRel);
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: strs.menu_return_sync.clone(),
                checked: click_switch,
                activate: Box::new(|this: &mut Self| {
                    let lang = this.active_lang();
                    let updated_app = {
                        let mut guard = this.state.config.write().unwrap();
                        guard.app.click_to_switch = !guard.app.click_to_switch;
                        guard.app.clone()
                    };
                    let _ = config::save_config(&config::config_path(), &updated_app, lang);
                }),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: strs.menu_autostart.clone(),
                checked: autostart_on,
                activate: Box::new(|this: &mut Self| {
                    let target = !autostart::is_autostart_enabled();
                    let _ = autostart::set_autostart(target, this.active_lang());
                }),
                ..Default::default()
            }
            .into(),
            SubMenu {
                label: strs.menu_language.clone(),
                submenu: lang_submenu,
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: strs.menu_exit.clone(),
                activate: Box::new(|this: &mut Self| {
                    this.state.should_exit.store(true, Ordering::Release);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn spawn_tray(state: Arc<LinuxSharedState>) -> LinuxTrayHandle {
    let icon_argb = load_embedded_icon()
        .map(|ic| {
            let mut data = ic.rgba;
            for px in data.chunks_exact_mut(4) {
                px.rotate_right(1); // RGBA -> ARGB for StatusNotifierItem
            }
            vec![Icon {
                width: ic.width as i32,
                height: ic.height as i32,
                data,
            }]
        })
        .unwrap_or_default();

    let tray = FolderHopTray { state, icon_argb };
    let handle = match tray.assume_sni_available(true).spawn() {
        Ok(h) => {
            log::info("Tray icon spawned via StatusNotifierItem.");
            Some(h)
        }
        Err(err) => {
            log::warn(&format!("Failed to spawn SNI tray icon: {err:?}"));
            None
        }
    };
    LinuxTrayHandle { handle }
}

fn open_settings_subprocess() {
    match std::env::current_exe() {
        Ok(exe) => {
            log::info(&format!("Launching settings subprocess: {} --settings", exe.display()));
            if let Err(err) = std::process::Command::new(exe).arg("--settings").spawn() {
                log::warn(&format!("Failed to spawn settings subprocess: {err}"));
            }
        }
        Err(err) => {
            log::warn(&format!("Failed to resolve current_exe for settings: {err}"));
        }
    }
}
