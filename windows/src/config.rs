//! Settings file shared with the macOS app (see `shared/config-schema.json`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use tbitkey_core::{Charset, Config as EngineConfig, InputMethod};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub version: u32,
    pub enabled: bool,
    pub input_method: String,
    pub charset: String,
    pub modern_tone: bool,
    pub spell_check: bool,
    pub telex_brackets: bool,
    pub browser_fix: bool,
    pub macro_enabled: bool,
    pub emoji_enabled: bool,
    #[serde(rename = "wToU")]
    pub w_to_u: bool,
    pub auto_english_fullscreen: bool,
    pub language: String,
    pub hotkey: String,
    pub launch_at_login: bool,
    pub check_updates: bool,
    pub remember_per_app: bool,
    pub excluded_apps: Vec<String>,
    pub app_states: BTreeMap<String, bool>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: 1,
            enabled: true,
            input_method: "telex".into(),
            charset: "unicode".into(),
            modern_tone: false,
            spell_check: true,
            telex_brackets: false,
            browser_fix: true,
            macro_enabled: true,
            emoji_enabled: false,
            w_to_u: true,
            auto_english_fullscreen: true,
            language: "system".into(),
            hotkey: "ctrl+shift".into(),
            launch_at_login: false,
            check_updates: true,
            remember_per_app: true,
            excluded_apps: Vec::new(),
            app_states: BTreeMap::new(),
        }
    }
}

pub const DEFAULT_MACROS: &str =
    "vn\tViệt Nam\nhn\tHà Nội\nhcm\tThành phố Hồ Chí Minh\nko\tkhông\n";

impl Settings {
    pub fn dir() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("TBitKey")
    }

    pub fn path() -> PathBuf {
        Self::dir().join("config.json")
    }

    pub fn macros_path() -> PathBuf {
        Self::dir().join("macros.txt")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(Self::dir());
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = Self::path().with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(tmp, Self::path());
            }
        }
    }

    pub fn emoji_path() -> PathBuf {
        Self::dir().join("emoji.txt")
    }

    /// The user's emoji codes, or the built-in list if they never edited it.
    pub fn load_emoji() -> String {
        std::fs::read_to_string(Self::emoji_path())
            .unwrap_or_else(|_| tbitkey_core::emoji::DEFAULTS.to_owned())
    }

    pub fn load_macros() -> String {
        std::fs::read_to_string(Self::macros_path()).unwrap_or_else(|_| {
            let _ = std::fs::create_dir_all(Self::dir());
            let _ = std::fs::write(Self::macros_path(), DEFAULT_MACROS);
            DEFAULT_MACROS.to_owned()
        })
    }

    pub fn method(&self) -> InputMethod {
        InputMethod::parse(&self.input_method).unwrap_or_default()
    }

    pub fn charset(&self) -> Charset {
        Charset::parse(&self.charset).unwrap_or_default()
    }

    pub fn engine_config(&self) -> EngineConfig {
        EngineConfig {
            input_method: self.method(),
            charset: self.charset(),
            modern_tone: self.modern_tone,
            spell_check: self.spell_check,
            telex_brackets: self.telex_brackets,
            macro_enabled: self.macro_enabled,
            emoji_enabled: self.emoji_enabled,
            w_to_u: self.w_to_u,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_macos_style_file() {
        let json = r#"{"version":1,"enabled":false,"inputMethod":"vni","charset":"tcvn3",
            "hotkey":"alt+z","excludedApps":["com.apple.Terminal"],"appStates":{"a":true},"extra":1}"#;
        let s: Settings = serde_json::from_str(json).unwrap();
        assert!(!s.enabled);
        assert_eq!(s.method(), InputMethod::Vni);
        assert_eq!(s.charset(), Charset::Tcvn3);
        assert!(s.spell_check); // default for missing field
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}
