use serde::Deserialize;
use std::sync::OnceLock;
#[cfg(windows)]
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// All built-in UI languages supported by FolderHop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lang {
    ZhCn,
    ZhTw,
    En,
    Ja,
    Ko,
    Fr,
    De,
    Es,
    Pt,
    It,
    Ru,
    Uk,
    Pl,
    Nl,
    Tr,
    Vi,
    Th,
    Id,
    Ar,
    Hi,
}

impl Lang {
    pub const ALL: &'static [Lang] = &[
        Lang::ZhCn,
        Lang::ZhTw,
        Lang::En,
        Lang::Ja,
        Lang::Ko,
        Lang::Fr,
        Lang::De,
        Lang::Es,
        Lang::Pt,
        Lang::It,
        Lang::Ru,
        Lang::Uk,
        Lang::Pl,
        Lang::Nl,
        Lang::Tr,
        Lang::Vi,
        Lang::Th,
        Lang::Id,
        Lang::Ar,
        Lang::Hi,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Es => "es",
            Lang::Pt => "pt",
            Lang::It => "it",
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::Pl => "pl",
            Lang::Nl => "nl",
            Lang::Tr => "tr",
            Lang::Vi => "vi",
            Lang::Th => "th",
            Lang::Id => "id",
            Lang::Ar => "ar",
            Lang::Hi => "hi",
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::Fr => "Français",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Pt => "Português",
            Lang::It => "Italiano",
            Lang::Ru => "Русский",
            Lang::Uk => "Українська",
            Lang::Pl => "Polski",
            Lang::Nl => "Nederlands",
            Lang::Tr => "Türkçe",
            Lang::Vi => "Tiếng Việt",
            Lang::Th => "ไทย",
            Lang::Id => "Bahasa Indonesia",
            Lang::Ar => "العربية",
            Lang::Hi => "हिन्दी",
        }
    }

    const fn index(self) -> usize {
        match self {
            Lang::ZhCn => 0,
            Lang::ZhTw => 1,
            Lang::En => 2,
            Lang::Ja => 3,
            Lang::Ko => 4,
            Lang::Fr => 5,
            Lang::De => 6,
            Lang::Es => 7,
            Lang::Pt => 8,
            Lang::It => 9,
            Lang::Ru => 10,
            Lang::Uk => 11,
            Lang::Pl => 12,
            Lang::Nl => 13,
            Lang::Tr => 14,
            Lang::Vi => 15,
            Lang::Th => 16,
            Lang::Id => 17,
            Lang::Ar => 18,
            Lang::Hi => 19,
        }
    }

    /// Maps a Win32 `LANGID` to the closest built-in `Lang` (falls back to `Lang::En`).
    pub const fn from_win_lang_id(lang_id: u16) -> Lang {
        let primary = lang_id & 0x03FF;
        let sub = (lang_id >> 10) & 0x3F;
        match primary {
            0x04 => match sub {
                // Traditional Chinese: TW (0x01), HK (0x03), MO (0x05)
                0x01 | 0x03 | 0x05 => Lang::ZhTw,
                // Simplified Chinese: CN (0x02), SG (0x04), neutral/others
                _ => Lang::ZhCn,
            },
            0x09 => Lang::En,
            0x11 => Lang::Ja,
            0x12 => Lang::Ko,
            0x0C => Lang::Fr,
            0x07 => Lang::De,
            0x0A => Lang::Es,
            0x16 => Lang::Pt,
            0x10 => Lang::It,
            0x19 => Lang::Ru,
            0x22 => Lang::Uk,
            0x15 => Lang::Pl,
            0x13 => Lang::Nl,
            0x1F => Lang::Tr,
            0x2A => Lang::Vi,
            0x1E => Lang::Th,
            0x21 => Lang::Id,
            0x01 => Lang::Ar,
            0x39 => Lang::Hi,
            _ => Lang::En,
        }
    }

    /// Maps a POSIX locale string (e.g. `"zh_CN.UTF-8"`, `"zh_TW.utf8"`, `"en_US.UTF-8"`)
    /// to the closest built-in `Lang` (falls back to `Lang::En`).
    pub fn from_posix_locale(locale: &str) -> Lang {
        let base = locale
            .trim()
            .split(['.', '@'])
            .next()
            .unwrap_or("")
            .replace('_', "-")
            .to_ascii_lowercase();
        if base.is_empty() || base == "c" || base == "posix" {
            return Lang::En;
        }
        if base.starts_with("zh-tw")
            || base.starts_with("zh-hk")
            || base.starts_with("zh-mo")
            || base.starts_with("zh-hant")
        {
            return Lang::ZhTw;
        }
        if base.starts_with("zh") {
            return Lang::ZhCn;
        }
        match base.split('-').next().unwrap_or("") {
            "en" => Lang::En,
            "ja" => Lang::Ja,
            "ko" => Lang::Ko,
            "fr" => Lang::Fr,
            "de" => Lang::De,
            "es" => Lang::Es,
            "pt" => Lang::Pt,
            "it" => Lang::It,
            "ru" => Lang::Ru,
            "uk" => Lang::Uk,
            "pl" => Lang::Pl,
            "nl" => Lang::Nl,
            "tr" => Lang::Tr,
            "vi" => Lang::Vi,
            "th" => Lang::Th,
            "id" => Lang::Id,
            "ar" => Lang::Ar,
            "hi" => Lang::Hi,
            _ => Lang::En,
        }
    }
}

/// Configured language mode (`"auto"` or a fixed built-in language).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangSetting {
    Auto,
    Fixed(Lang),
}

impl LangSetting {
    pub fn resolve(self) -> Lang {
        match self {
            LangSetting::Auto => detect_system_lang(),
            LangSetting::Fixed(lang) => lang,
        }
    }

    pub const fn as_config_str(self) -> &'static str {
        match self {
            LangSetting::Auto => "auto",
            LangSetting::Fixed(lang) => lang.code(),
        }
    }
}

/// Detects the current OS user UI display language.
pub fn detect_system_lang() -> Lang {
    #[cfg(windows)]
    {
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        return Lang::from_win_lang_id(lang_id);
    }
    #[cfg(not(windows))]
    {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = std::env::var(var) {
                let trimmed = val.trim();
                if !trimmed.is_empty() && trimmed != "C" && trimmed != "POSIX" {
                    return Lang::from_posix_locale(trimmed);
                }
            }
        }
        Lang::En
    }
}

/// Parses a `language` config string (case-insensitive, accepts `_` or `-` and regional codes).
pub fn parse_lang_setting(s: &str, err_lang: Lang) -> Result<LangSetting, String> {
    let norm = s.trim().replace('_', "-").to_ascii_lowercase();
    if norm.is_empty() || norm == "auto" {
        return Ok(LangSetting::Auto);
    }

    let fixed = match norm.as_str() {
        "zh-cn" | "zh-sg" | "zh-hans" | "zh-hans-cn" | "zh-hans-sg" | "zh" => Lang::ZhCn,
        "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant" | "zh-hant-tw" | "zh-hant-hk" | "zh-hant-mo" => {
            Lang::ZhTw
        }
        "en" => Lang::En,
        "ja" => Lang::Ja,
        "ko" => Lang::Ko,
        "fr" => Lang::Fr,
        "de" => Lang::De,
        "es" => Lang::Es,
        "pt" => Lang::Pt,
        "it" => Lang::It,
        "ru" => Lang::Ru,
        "uk" => Lang::Uk,
        "pl" => Lang::Pl,
        "nl" => Lang::Nl,
        "tr" => Lang::Tr,
        "vi" => Lang::Vi,
        "th" => Lang::Th,
        "id" => Lang::Id,
        "ar" => Lang::Ar,
        "hi" => Lang::Hi,
        _ => match norm.split('-').next().unwrap_or("") {
            "en" if norm.starts_with("en-") => Lang::En,
            "ja" if norm.starts_with("ja-") => Lang::Ja,
            "ko" if norm.starts_with("ko-") => Lang::Ko,
            "fr" if norm.starts_with("fr-") => Lang::Fr,
            "de" if norm.starts_with("de-") => Lang::De,
            "es" if norm.starts_with("es-") => Lang::Es,
            "pt" if norm.starts_with("pt-") => Lang::Pt,
            "it" if norm.starts_with("it-") => Lang::It,
            "ru" if norm.starts_with("ru-") => Lang::Ru,
            "uk" if norm.starts_with("uk-") => Lang::Uk,
            "pl" if norm.starts_with("pl-") => Lang::Pl,
            "nl" if norm.starts_with("nl-") => Lang::Nl,
            "tr" if norm.starts_with("tr-") => Lang::Tr,
            "vi" if norm.starts_with("vi-") => Lang::Vi,
            "th" if norm.starts_with("th-") => Lang::Th,
            "id" if norm.starts_with("id-") => Lang::Id,
            "ar" if norm.starts_with("ar-") => Lang::Ar,
            "hi" if norm.starts_with("hi-") => Lang::Hi,
            _ => {
                let tpl = &strings(err_lang).err_lang_invalid;
                return Err(fmt1(tpl, "{value}", s.trim()));
            }
        },
    };

    Ok(LangSetting::Fixed(fixed))
}

/// Complete localized string table embedded from `locales/*.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strings {
    pub tooltip_running: String,
    pub tooltip_paused: String,

    pub menu_pause: String,
    pub menu_resume: String,
    pub menu_return_sync: String,
    pub menu_autostart: String,
    pub menu_language: String,
    pub menu_lang_auto: String,
    pub menu_open_config: String,
    pub menu_reload_config: String,
    pub menu_exit: String,

    pub balloon_paused: String,
    pub balloon_resumed: String,
    pub balloon_save_config_failed: String,
    pub balloon_autostart_failed: String,
    pub balloon_autostart_enabled: String,
    pub balloon_autostart_disabled: String,
    pub balloon_config_reloaded_title: String,
    pub balloon_config_reloaded_body: String,
    pub balloon_config_reload_failed: String,

    pub err_mutex_create: String,
    pub err_config_title: String,
    pub err_config_fallback: String,
    pub err_startup_failed_title: String,
    pub err_install_kbd_hook: String,
    pub err_install_event_hook: String,
    pub err_tray_module_handle: String,
    pub err_tray_register_class: String,
    pub err_tray_create_window: String,

    pub err_config_create_dir: String,
    pub err_config_write: String,
    pub err_config_read: String,
    pub err_config_syntax: String,
    pub err_hotkey_empty: String,
    pub err_hotkey_invalid_format: String,
    pub err_hotkey_multiple_keys: String,
    pub err_hotkey_unknown_key: String,
    pub err_hotkey_missing_key: String,
    pub err_hotkey_missing_modifier: String,
    pub err_bypass_invalid: String,
    pub err_lang_invalid: String,

    pub err_autostart_exe_path: String,
    pub err_autostart_write_xml: String,
    pub err_autostart_create_task: String,
    pub err_autostart_delete_task: String,
    pub err_autostart_spawn_schtasks: String,

    pub cfg_comment_header_1: String,
    pub cfg_comment_header_2: String,
    pub cfg_comment_hotkey: String,
    pub cfg_comment_click_to_switch: String,
    pub cfg_comment_bypass_modifier: String,
    pub cfg_comment_folder_picker_auto_enter: String,
    pub cfg_comment_language: String,

    pub menu_settings: String,
    pub settings_title: String,
    pub settings_subtitle: String,
    pub settings_section_shortcut: String,
    pub settings_hotkey_label: String,
    pub settings_hotkey_hint: String,
    pub settings_hotkey_recording: String,
    pub settings_hotkey_reset: String,
    pub settings_section_sync: String,
    pub settings_bypass_label: String,
    pub settings_bypass_none: String,
    pub settings_folder_picker_auto_enter: String,
    pub settings_section_general: String,
    pub settings_language_label: String,
    pub settings_open_config_dir: String,
    pub settings_btn_defaults: String,
    pub settings_btn_cancel: String,
    pub settings_btn_save: String,
}

fn load_locale(raw: &str, name: &str) -> Strings {
    toml::from_str(raw).unwrap_or_else(|e| panic!("Invalid embedded locale {name}: {e}"))
}

static LOCALES: OnceLock<[Strings; 20]> = OnceLock::new();

/// Returns the embedded localized string table for `lang`.
pub fn strings(lang: Lang) -> &'static Strings {
    let all = LOCALES.get_or_init(|| {
        [
            load_locale(include_str!("../locales/zh-CN.toml"), "zh-CN.toml"),
            load_locale(include_str!("../locales/zh-TW.toml"), "zh-TW.toml"),
            load_locale(include_str!("../locales/en.toml"), "en.toml"),
            load_locale(include_str!("../locales/ja.toml"), "ja.toml"),
            load_locale(include_str!("../locales/ko.toml"), "ko.toml"),
            load_locale(include_str!("../locales/fr.toml"), "fr.toml"),
            load_locale(include_str!("../locales/de.toml"), "de.toml"),
            load_locale(include_str!("../locales/es.toml"), "es.toml"),
            load_locale(include_str!("../locales/pt.toml"), "pt.toml"),
            load_locale(include_str!("../locales/it.toml"), "it.toml"),
            load_locale(include_str!("../locales/ru.toml"), "ru.toml"),
            load_locale(include_str!("../locales/uk.toml"), "uk.toml"),
            load_locale(include_str!("../locales/pl.toml"), "pl.toml"),
            load_locale(include_str!("../locales/nl.toml"), "nl.toml"),
            load_locale(include_str!("../locales/tr.toml"), "tr.toml"),
            load_locale(include_str!("../locales/vi.toml"), "vi.toml"),
            load_locale(include_str!("../locales/th.toml"), "th.toml"),
            load_locale(include_str!("../locales/id.toml"), "id.toml"),
            load_locale(include_str!("../locales/ar.toml"), "ar.toml"),
            load_locale(include_str!("../locales/hi.toml"), "hi.toml"),
        ]
    });
    &all[lang.index()]
}

/// Replaces one placeholder in a localized template string.
pub fn fmt1(tpl: &str, key: &str, val: &str) -> String {
    tpl.replace(key, val)
}

/// Replaces two placeholders in a localized template string.
pub fn fmt2(tpl: &str, k1: &str, v1: &str, k2: &str, v2: &str) -> String {
    tpl.replace(k1, v1).replace(k2, v2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_locales_parse_and_have_valid_placeholders() {
        for &lang in Lang::ALL {
            let s = strings(lang);
            let required_non_empty = [
                &s.tooltip_running,
                &s.tooltip_paused,
                &s.menu_pause,
                &s.menu_resume,
                &s.menu_return_sync,
                &s.menu_autostart,
                &s.menu_language,
                &s.menu_lang_auto,
                &s.menu_open_config,
                &s.menu_reload_config,
                &s.menu_exit,
                &s.balloon_paused,
                &s.balloon_resumed,
                &s.balloon_save_config_failed,
                &s.balloon_autostart_failed,
                &s.balloon_autostart_enabled,
                &s.balloon_autostart_disabled,
                &s.balloon_config_reloaded_title,
                &s.balloon_config_reloaded_body,
                &s.balloon_config_reload_failed,
                &s.err_mutex_create,
                &s.err_config_title,
                &s.err_config_fallback,
                &s.err_startup_failed_title,
                &s.err_install_kbd_hook,
                &s.err_install_event_hook,
                &s.err_tray_module_handle,
                &s.err_tray_register_class,
                &s.err_tray_create_window,
                &s.err_config_create_dir,
                &s.err_config_write,
                &s.err_config_read,
                &s.err_config_syntax,
                &s.err_hotkey_empty,
                &s.err_hotkey_invalid_format,
                &s.err_hotkey_multiple_keys,
                &s.err_hotkey_unknown_key,
                &s.err_hotkey_missing_key,
                &s.err_hotkey_missing_modifier,
                &s.err_bypass_invalid,
                &s.err_lang_invalid,
                &s.err_autostart_exe_path,
                &s.err_autostart_write_xml,
                &s.err_autostart_create_task,
                &s.err_autostart_delete_task,
                &s.err_autostart_spawn_schtasks,
                &s.cfg_comment_header_1,
                &s.cfg_comment_header_2,
                &s.cfg_comment_hotkey,
                &s.cfg_comment_click_to_switch,
                &s.cfg_comment_bypass_modifier,
                &s.cfg_comment_language,
                &s.menu_settings,
                &s.settings_title,
                &s.settings_subtitle,
                &s.settings_section_shortcut,
                &s.settings_hotkey_label,
                &s.settings_hotkey_hint,
                &s.settings_hotkey_recording,
                &s.settings_hotkey_reset,
                &s.settings_section_sync,
                &s.settings_bypass_label,
                &s.settings_bypass_none,
                &s.settings_section_general,
                &s.settings_language_label,
                &s.settings_open_config_dir,
                &s.settings_btn_defaults,
                &s.settings_btn_cancel,
                &s.settings_btn_save,
            ];
            for item in required_non_empty {
                assert!(!item.trim().is_empty(), "Empty string in locale {:?}", lang);
            }

            assert!(s.tooltip_running.contains("{hotkey}"), "{:?}", lang);
            assert!(s.tooltip_paused.contains("{hotkey}"), "{:?}", lang);
            assert!(s.balloon_config_reloaded_body.contains("{hotkey}"), "{:?}", lang);
            assert!(s.balloon_config_reloaded_body.contains("{bypass}"), "{:?}", lang);
            assert!(s.err_config_fallback.contains("{err}"), "{:?}", lang);
            assert!(s.err_install_kbd_hook.contains("{err}"), "{:?}", lang);
            assert!(s.err_tray_module_handle.contains("{err}"), "{:?}", lang);
            assert!(s.err_tray_create_window.contains("{err}"), "{:?}", lang);
            assert!(s.err_config_create_dir.contains("{err}"), "{:?}", lang);
            assert!(s.err_config_write.contains("{err}"), "{:?}", lang);
            assert!(s.err_config_read.contains("{err}"), "{:?}", lang);
            assert!(s.err_config_syntax.contains("{err}"), "{:?}", lang);
            assert!(s.err_hotkey_invalid_format.contains("{value}"), "{:?}", lang);
            assert!(s.err_hotkey_multiple_keys.contains("{value}"), "{:?}", lang);
            assert!(s.err_hotkey_unknown_key.contains("{token}"), "{:?}", lang);
            assert!(s.err_hotkey_unknown_key.contains("{value}"), "{:?}", lang);
            assert!(s.err_hotkey_missing_key.contains("{value}"), "{:?}", lang);
            assert!(s.err_hotkey_missing_modifier.contains("{value}"), "{:?}", lang);
            assert!(s.err_bypass_invalid.contains("{value}"), "{:?}", lang);
            assert!(s.err_lang_invalid.contains("{value}"), "{:?}", lang);
            assert!(s.err_autostart_exe_path.contains("{err}"), "{:?}", lang);
            assert!(s.err_autostart_write_xml.contains("{err}"), "{:?}", lang);
            assert!(s.err_autostart_create_task.contains("{detail}"), "{:?}", lang);
            assert!(s.err_autostart_delete_task.contains("{detail}"), "{:?}", lang);
            assert!(s.err_autostart_spawn_schtasks.contains("{err}"), "{:?}", lang);
        }
    }

    #[test]
    fn win_lang_id_mapping() {
        assert_eq!(Lang::from_win_lang_id(0x0804), Lang::ZhCn);
        assert_eq!(Lang::from_win_lang_id(0x1004), Lang::ZhCn);
        assert_eq!(Lang::from_win_lang_id(0x0404), Lang::ZhTw);
        assert_eq!(Lang::from_win_lang_id(0x0C04), Lang::ZhTw);
        assert_eq!(Lang::from_win_lang_id(0x1404), Lang::ZhTw);
        assert_eq!(Lang::from_win_lang_id(0x0409), Lang::En);
        assert_eq!(Lang::from_win_lang_id(0x0411), Lang::Ja);
        assert_eq!(Lang::from_win_lang_id(0x0412), Lang::Ko);
        assert_eq!(Lang::from_win_lang_id(0x040C), Lang::Fr);
        assert_eq!(Lang::from_win_lang_id(0x0407), Lang::De);
        assert_eq!(Lang::from_win_lang_id(0x0C0A), Lang::Es);
        assert_eq!(Lang::from_win_lang_id(0x0416), Lang::Pt);
        assert_eq!(Lang::from_win_lang_id(0x0410), Lang::It);
        assert_eq!(Lang::from_win_lang_id(0x0419), Lang::Ru);
        assert_eq!(Lang::from_win_lang_id(0x0422), Lang::Uk);
        assert_eq!(Lang::from_win_lang_id(0x0415), Lang::Pl);
        assert_eq!(Lang::from_win_lang_id(0x0413), Lang::Nl);
        assert_eq!(Lang::from_win_lang_id(0x041F), Lang::Tr);
        assert_eq!(Lang::from_win_lang_id(0x042A), Lang::Vi);
        assert_eq!(Lang::from_win_lang_id(0x041E), Lang::Th);
        assert_eq!(Lang::from_win_lang_id(0x0421), Lang::Id);
        assert_eq!(Lang::from_win_lang_id(0x0401), Lang::Ar);
        assert_eq!(Lang::from_win_lang_id(0x0439), Lang::Hi);
        assert_eq!(Lang::from_win_lang_id(0x041D), Lang::En); // Swedish -> En fallback
    }

    #[test]
    fn parse_lang_setting_variants() {
        assert_eq!(parse_lang_setting("auto", Lang::En).unwrap(), LangSetting::Auto);
        assert_eq!(parse_lang_setting("", Lang::En).unwrap(), LangSetting::Auto);
        for &lang in Lang::ALL {
            assert_eq!(
                parse_lang_setting(lang.code(), Lang::En).unwrap(),
                LangSetting::Fixed(lang)
            );
        }
        assert_eq!(
            parse_lang_setting("zh_hk", Lang::En).unwrap(),
            LangSetting::Fixed(Lang::ZhTw)
        );
        assert_eq!(
            parse_lang_setting("zh_Hans", Lang::En).unwrap(),
            LangSetting::Fixed(Lang::ZhCn)
        );
        assert_eq!(
            parse_lang_setting("pt-BR", Lang::En).unwrap(),
            LangSetting::Fixed(Lang::Pt)
        );
        assert_eq!(
            parse_lang_setting("en_US", Lang::En).unwrap(),
            LangSetting::Fixed(Lang::En)
        );
        assert!(parse_lang_setting("xx-unknown", Lang::En).is_err());
    }

    #[test]
    fn posix_locale_mapping() {
        assert_eq!(Lang::from_posix_locale("zh_CN.UTF-8"), Lang::ZhCn);
        assert_eq!(Lang::from_posix_locale("zh_SG.utf8"), Lang::ZhCn);
        assert_eq!(Lang::from_posix_locale("zh_TW.UTF-8"), Lang::ZhTw);
        assert_eq!(Lang::from_posix_locale("zh_HK.UTF-8"), Lang::ZhTw);
        assert_eq!(Lang::from_posix_locale("en_US.UTF-8"), Lang::En);
        assert_eq!(Lang::from_posix_locale("ja_JP.UTF-8"), Lang::Ja);
        assert_eq!(Lang::from_posix_locale("ko_KR.UTF-8"), Lang::Ko);
        assert_eq!(Lang::from_posix_locale("fr_FR.UTF-8"), Lang::Fr);
        assert_eq!(Lang::from_posix_locale("de_DE.UTF-8"), Lang::De);
        assert_eq!(Lang::from_posix_locale("uk_UA.UTF-8"), Lang::Uk);
        assert_eq!(Lang::from_posix_locale("ru_RU.UTF-8"), Lang::Ru);
        assert_eq!(Lang::from_posix_locale("C"), Lang::En);
        assert_eq!(Lang::from_posix_locale("POSIX"), Lang::En);
    }
}
