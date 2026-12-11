//! Bilingual strings, compiled in from `shared/i18n`.

use std::collections::HashMap;
use std::sync::OnceLock;

const VI: &str = include_str!("../../shared/i18n/vi.json");
const EN: &str = include_str!("../../shared/i18n/en.json");

fn tables() -> &'static (HashMap<String, String>, HashMap<String, String>) {
    static T: OnceLock<(HashMap<String, String>, HashMap<String, String>)> = OnceLock::new();
    T.get_or_init(|| {
        (
            serde_json::from_str(VI).expect("vi.json"),
            serde_json::from_str(EN).expect("en.json"),
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
}

impl Lang {
    /// `pref` is "system", "vi" or "en"; `system_is_vi` comes from the OS locale.
    pub fn resolve(pref: &str, system_is_vi: bool) -> Lang {
        match pref {
            "vi" => Lang::Vi,
            "en" => Lang::En,
            _ if system_is_vi => Lang::Vi,
            _ => Lang::En,
        }
    }

    pub fn t(self, key: &str) -> String {
        let (vi, en) = tables();
        let table = if self == Lang::Vi { vi } else { en };
        table
            .get(key)
            .or_else(|| en.get(key))
            .cloned()
            .unwrap_or_else(|| key.to_owned())
    }

    pub fn t1(self, key: &str, arg: &str) -> String {
        self.t(key).replace("%@", arg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_keys_in_both_languages() {
        let (vi, en) = tables();
        let mut a: Vec<_> = vi.keys().collect();
        let mut b: Vec<_> = en.keys().collect();
        a.sort();
        b.sort();
        assert_eq!(a, b);
        assert_eq!(Lang::Vi.t("menu.quit"), "Thoát TBitKey");
        assert_eq!(Lang::En.t1("about.version", "1.0"), "Version 1.0");
    }
}
