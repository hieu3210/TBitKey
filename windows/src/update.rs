//! Update check helpers (platform-neutral, so they are tested everywhere).
//! Release builds bake in `TBITKEY_UPDATE_FEED`, a GitHub "latest release" API URL.

/// The update feed, or `None` for local builds without one.
pub fn feed() -> Option<&'static str> {
    option_env!("TBITKEY_UPDATE_FEED").filter(|s| !s.is_empty())
}

/// `true` if version `a` is newer than `b` (dotted numbers; `1.0.0-beta` < `1.0.0`).
pub fn is_newer(a: &str, b: &str) -> bool {
    fn parts(v: &str) -> ([u64; 3], bool) {
        let (main, pre) = match v.split_once('-') {
            Some((m, _)) => (m, true),
            None => (v, false),
        };
        let mut n = [0; 3];
        for (slot, p) in n.iter_mut().zip(main.split('.')) {
            *slot = p.parse().unwrap_or(0);
        }
        (n, pre)
    }
    let (x, x_pre) = parts(a);
    let (y, y_pre) = parts(b);
    match x.cmp(&y) {
        std::cmp::Ordering::Equal => y_pre && !x_pre,
        o => o.is_gt(),
    }
}

/// `(version, page_url)` from a GitHub release JSON (`tag_name`, `html_url`).
pub fn parse_release(json: &[u8]) -> Option<(String, String)> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let tag = v.get("tag_name")?.as_str()?;
    let url = v.get("html_url")?.as_str()?;
    if !url.starts_with("https://") {
        return None;
    }
    Some((tag.trim_start_matches('v').to_string(), url.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("1.0.0", "1.0.0-beta"));
        assert!(!is_newer("1.0.0-beta", "1.0.0"));
        assert!(is_newer("1.10", "1.9.9"));
        assert!(is_newer("0.1.1", "0.1"));
    }

    #[test]
    fn parses_release() {
        let j = br#"{"tag_name":"v1.2.3","html_url":"https://github.com/o/r/releases/tag/v1.2.3","x":1}"#;
        assert_eq!(
            parse_release(j),
            Some((
                "1.2.3".into(),
                "https://github.com/o/r/releases/tag/v1.2.3".into()
            ))
        );
        assert_eq!(parse_release(b"{}"), None);
        assert_eq!(
            parse_release(br#"{"tag_name":"1","html_url":"file:///x"}"#),
            None
        );
    }
}
