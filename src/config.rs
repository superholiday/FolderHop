use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::{self, fmt1, fmt2, Lang, LangSetting};

/// Persisted TOML configuration for FolderHop.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AppConfig {
    /// Global jump hotkey (when a file dialog or terminal is focused).
    pub hotkey: String,
    /// Whether returning from Explorer to a file dialog automatically syncs the dialog path.
    pub click_to_switch: bool,
    /// Modifier key held to temporarily skip auto-sync ("Shift", "Alt", "Ctrl", "None").
    pub bypass_modifier: String,
    /// Auto-press Enter in Linux GTK folder-picker dialogs after pasting path.
    pub folder_picker_auto_enter: bool,
    /// UI language ("auto" or a built-in language code like "zh-CN", "en", "ja").
    pub language: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        #[cfg(target_os = "linux")]
        let default_hotkey = "Alt+G".to_string();
        #[cfg(not(target_os = "linux"))]
        let default_hotkey = "Ctrl+G".to_string();

        Self {
            hotkey: default_hotkey,
            click_to_switch: true,
            bypass_modifier: "Shift".to_string(),
            folder_picker_auto_enter: true,
            language: "auto".to_string(),
        }
    }
}

/// Parsed hotkey combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub vk: u32,
}

/// Modifier key used to bypass auto-sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BypassModifier {
    Shift,
    Alt,
    Ctrl,
    None,
}

/// Validated runtime configuration derived from `AppConfig`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeConfig {
    pub app: AppConfig,
    pub hotkey: HotkeySpec,
    pub bypass_modifier: BypassModifier,
    pub lang_setting: LangSetting,
    pub lang: Lang,
}

/// Returns the path to `config.toml`:
/// - Windows: next to the running executable
/// - Linux/Unix: `$XDG_CONFIG_HOME/folderhop/config.toml` or `~/.config/folderhop/config.toml`
pub fn config_path() -> PathBuf {
    #[cfg(windows)]
    {
        match std::env::current_exe() {
            Ok(exe) => exe
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join("config.toml"),
            Err(_) => PathBuf::from("config.toml"),
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            let trimmed = xdg.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed).join("folderhop").join("config.toml");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let trimmed = home.trim();
            if !trimmed.is_empty() {
                return PathBuf::from(trimmed)
                    .join(".config")
                    .join("folderhop")
                    .join("config.toml");
            }
        }
        PathBuf::from("config.toml")
    }
}

/// Formats `AppConfig` as a clean, human-commented TOML document in `lang`.
pub fn render_config_toml(cfg: &AppConfig, lang: Lang) -> String {
    let s = i18n::strings(lang);
    let hotkey = cfg.hotkey.replace('"', "\\\"");
    let bypass = cfg.bypass_modifier.replace('"', "\\\"");
    let language = cfg.language.replace('"', "\\\"");
    format!(
        "# {}\r\n\
         # {}\r\n\
         \r\n\
         # {}\r\n\
         hotkey = \"{hotkey}\"\r\n\
         \r\n\
         # {}\r\n\
         click_to_switch = {}\r\n\
         \r\n\
         # {}\r\n\
         bypass_modifier = \"{bypass}\"\r\n\
         \r\n\
         # {}\r\n\
         folder_picker_auto_enter = {}\r\n\
         \r\n\
         # {}\r\n\
         language = \"{language}\"\r\n",
        s.cfg_comment_header_1,
        s.cfg_comment_header_2,
        s.cfg_comment_hotkey,
        s.cfg_comment_click_to_switch,
        cfg.click_to_switch,
        s.cfg_comment_bypass_modifier,
        s.cfg_comment_folder_picker_auto_enter,
        cfg.folder_picker_auto_enter,
        s.cfg_comment_language
    )
}

/// Saves `AppConfig` to disk with localized comments preserved.
pub fn save_config(path: &Path, cfg: &AppConfig, lang: Lang) -> Result<(), String> {
    let s = i18n::strings(lang);
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| fmt1(&s.err_config_create_dir, "{err}", &e.to_string()))?;
        }
    }
    let content = render_config_toml(cfg, lang);
    fs::write(path, content).map_err(|e| fmt1(&s.err_config_write, "{err}", &e.to_string()))
}

/// Loads `config.toml`, creating a default file if it does not yet exist.
pub fn load_or_create(path: &Path, fallback_lang: Lang) -> Result<(AppConfig, RuntimeConfig), String> {
    if !path.exists() {
        let default_cfg = AppConfig::default();
        // Best-effort creation; even if directory is read-only, we can still run with defaults.
        let _ = save_config(path, &default_cfg, fallback_lang);
        let runtime = validate_config(&default_cfg, fallback_lang)?;
        return Ok((default_cfg, runtime));
    }

    let s = i18n::strings(fallback_lang);
    let raw = fs::read_to_string(path)
        .map_err(|e| fmt1(&s.err_config_read, "{err}", &e.to_string()))?;
    let cfg: AppConfig =
        toml::from_str(&raw).map_err(|e| fmt1(&s.err_config_syntax, "{err}", &e.to_string()))?;
    let runtime = validate_config(&cfg, fallback_lang)?;
    Ok((cfg, runtime))
}

/// Validates and compiles `AppConfig` into `RuntimeConfig`.
pub fn validate_config(cfg: &AppConfig, fallback_lang: Lang) -> Result<RuntimeConfig, String> {
    let lang_setting = i18n::parse_lang_setting(&cfg.language, fallback_lang)?;
    let lang = match lang_setting {
        LangSetting::Auto => fallback_lang,
        LangSetting::Fixed(fixed) => fixed,
    };
    let hotkey = parse_hotkey(&cfg.hotkey, lang)?;
    let bypass_modifier = parse_bypass_modifier(&cfg.bypass_modifier, lang)?;
    Ok(RuntimeConfig {
        app: cfg.clone(),
        hotkey,
        bypass_modifier,
        lang_setting,
        lang,
    })
}

/// Parses a hotkey string such as `"Ctrl+G"` or `"Ctrl+Shift+Space"`.
pub fn parse_hotkey(s: &str, lang: Lang) -> Result<HotkeySpec, String> {
    let strs = i18n::strings(lang);
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(strs.err_hotkey_empty.clone());
    }

    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;
    let mut win = false;
    let mut key_vk: Option<u32> = None;

    for part in trimmed.split('+') {
        let token = part.trim();
        if token.is_empty() {
            return Err(fmt1(&strs.err_hotkey_invalid_format, "{value}", s));
        }
        let lower = token.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" | "menu" => alt = true,
            "shift" => shift = true,
            "win" | "meta" | "super" | "windows" => win = true,
            _ => {
                if key_vk.is_some() {
                    return Err(fmt1(&strs.err_hotkey_multiple_keys, "{value}", s));
                }
                key_vk = Some(parse_key_token(&lower).ok_or_else(|| {
                    fmt2(&strs.err_hotkey_unknown_key, "{token}", token, "{value}", s)
                })?);
            }
        }
    }

    let vk = key_vk.ok_or_else(|| fmt1(&strs.err_hotkey_missing_key, "{value}", s))?;
    if !(ctrl || alt || shift || win) {
        return Err(fmt1(&strs.err_hotkey_missing_modifier, "{value}", s));
    }

    Ok(HotkeySpec {
        ctrl,
        alt,
        shift,
        win,
        vk,
    })
}

fn parse_key_token(lower: &str) -> Option<u32> {
    if lower.len() == 1 {
        let b = lower.as_bytes()[0];
        if b.is_ascii_lowercase() {
            return Some((b.to_ascii_uppercase()) as u32);
        }
        if b.is_ascii_digit() {
            return Some(b as u32);
        }
    }

    if let Some(num_str) = lower.strip_prefix('f') {
        if let Ok(n) = num_str.parse::<u32>() {
            if (1..=24).contains(&n) {
                return Some(0x70 + (n - 1)); // VK_F1..VK_F24
            }
        }
    }

    match lower {
        "space" => Some(0x20),
        "tab" => Some(0x09),
        "enter" | "return" => Some(0x0D),
        "esc" | "escape" => Some(0x1B),
        "~" | "`" | "backtick" | "grave" => Some(0xC0), // VK_OEM_3
        _ => None,
    }
}

/// Parses the bypass modifier name (`"Shift"`, `"Alt"`, `"Ctrl"`, `"None"`).
pub fn parse_bypass_modifier(s: &str, lang: Lang) -> Result<BypassModifier, String> {
    let strs = i18n::strings(lang);
    match s.trim().to_ascii_lowercase().as_str() {
        "shift" => Ok(BypassModifier::Shift),
        "alt" | "menu" => Ok(BypassModifier::Alt),
        "ctrl" | "control" => Ok(BypassModifier::Ctrl),
        "none" | "" => Ok(BypassModifier::None),
        other => Err(fmt1(&strs.err_bypass_invalid, "{value}", other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_standard_hotkeys() {
        assert_eq!(
            parse_hotkey("Ctrl+G", Lang::En).unwrap(),
            HotkeySpec {
                ctrl: true,
                alt: false,
                shift: false,
                win: false,
                vk: b'G' as u32,
            }
        );
        assert_eq!(
            parse_hotkey("  ctrl + shift + f12 ", Lang::En).unwrap(),
            HotkeySpec {
                ctrl: true,
                alt: false,
                shift: true,
                win: false,
                vk: 0x7B,
            }
        );
        assert_eq!(
            parse_hotkey("Alt+Space", Lang::En).unwrap(),
            HotkeySpec {
                ctrl: false,
                alt: true,
                shift: false,
                win: false,
                vk: 0x20,
            }
        );
        assert_eq!(
            parse_hotkey("Win+`", Lang::En).unwrap(),
            HotkeySpec {
                ctrl: false,
                alt: false,
                shift: false,
                win: true,
                vk: 0xC0,
            }
        );
    }

    #[test]
    fn reject_invalid_hotkeys() {
        assert!(parse_hotkey("", Lang::En).is_err());
        assert!(parse_hotkey("G", Lang::En).is_err());
        assert!(parse_hotkey("Ctrl+", Lang::En).is_err());
        assert!(parse_hotkey("Ctrl+G+H", Lang::En).is_err());
        assert!(parse_hotkey("Ctrl+UnknownKey", Lang::En).is_err());
    }

    #[test]
    fn parse_bypass_modifiers() {
        assert_eq!(
            parse_bypass_modifier("Shift", Lang::En).unwrap(),
            BypassModifier::Shift
        );
        assert_eq!(
            parse_bypass_modifier("alt", Lang::En).unwrap(),
            BypassModifier::Alt
        );
        assert_eq!(
            parse_bypass_modifier("Control", Lang::En).unwrap(),
            BypassModifier::Ctrl
        );
        assert_eq!(
            parse_bypass_modifier("none", Lang::En).unwrap(),
            BypassModifier::None
        );
        assert!(parse_bypass_modifier("Win", Lang::En).is_err());
    }

    #[test]
    fn load_or_create_roundtrip() {
        let dir = std::env::temp_dir().join(format!(
            "folderhop_cfg_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("config.toml");

        let (cfg, rt) = load_or_create(&path, Lang::ZhCn).unwrap();
        assert_eq!(cfg, AppConfig::default());
        assert!(cfg.folder_picker_auto_enter);
        assert_eq!(rt.hotkey.vk, b'G' as u32);
        assert_eq!(rt.lang_setting, LangSetting::Auto);
        assert_eq!(rt.lang, Lang::ZhCn);
        assert!(path.exists());

        let mut modified = cfg.clone();
        modified.click_to_switch = false;
        modified.folder_picker_auto_enter = false;
        modified.hotkey = "Alt+Q".to_string();
        modified.language = "ja".to_string();
        save_config(&path, &modified, Lang::Ja).unwrap();

        let (reloaded, rt2) = load_or_create(&path, Lang::ZhCn).unwrap();
        assert_eq!(reloaded, modified);
        assert!(!rt2.app.click_to_switch);
        assert!(!rt2.app.folder_picker_auto_enter);
        assert!(rt2.hotkey.alt && rt2.hotkey.vk == b'Q' as u32);
        assert_eq!(rt2.lang_setting, LangSetting::Fixed(Lang::Ja));
        assert_eq!(rt2.lang, Lang::Ja);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_folder_picker_auto_enter_defaults_to_true() {
        let legacy_toml = r#"
hotkey = "Alt+G"
click_to_switch = true
bypass_modifier = "Shift"
language = "auto"
"#;
        let parsed: AppConfig = toml::from_str(legacy_toml).unwrap();
        assert!(parsed.folder_picker_auto_enter);
    }
}
