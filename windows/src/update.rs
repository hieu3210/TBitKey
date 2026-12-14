//! Update helpers (platform-neutral, so they are tested everywhere).
//! Release builds bake in `TBITKEY_UPDATE_FEED`, the GitHub releases API URL of the repo.

/// The update feed, or `None` for local builds without one.
pub fn feed() -> Option<&'static str> {
    option_env!("TBITKEY_UPDATE_FEED").filter(|s| !s.is_empty())
}

/// The release *list* URL: older builds baked in `.../releases/latest`, which
/// never returns pre-releases.
pub fn list_url(feed: &str) -> String {
    let f = feed.trim_end_matches('/');
    let f = f.strip_suffix("/latest").unwrap_or(f);
    format!("{f}?per_page=20")
}

/// `true` if version `a` is newer than `b` (dotted numbers; `1.0.0-beta` < `1.0.0`,
/// `1.0.0-rc.1` < `1.0.0-rc.2`).
pub fn is_newer(a: &str, b: &str) -> bool {
    fn parts(v: &str) -> ([u64; 3], Option<&str>) {
        let (main, pre) = match v.split_once('-') {
            Some((m, p)) => (m, Some(p)),
            None => (v, None),
        };
        let mut n = [0; 3];
        for (slot, p) in n.iter_mut().zip(main.split('.')) {
            *slot = p.parse().unwrap_or(0);
        }
        (n, pre)
    }
    fn pre_cmp(a: &str, b: &str) -> std::cmp::Ordering {
        let mut x = a.split('.');
        let mut y = b.split('.');
        loop {
            match (x.next(), y.next()) {
                (None, None) => return std::cmp::Ordering::Equal,
                (None, Some(_)) => return std::cmp::Ordering::Less,
                (Some(_), None) => return std::cmp::Ordering::Greater,
                (Some(p), Some(q)) => {
                    let o = match (p.parse::<u64>(), q.parse::<u64>()) {
                        (Ok(m), Ok(n)) => m.cmp(&n),
                        _ => p.cmp(q),
                    };
                    if o.is_ne() {
                        return o;
                    }
                }
            }
        }
    }
    let (x, x_pre) = parts(a);
    let (y, y_pre) = parts(b);
    match x.cmp(&y) {
        std::cmp::Ordering::Equal => match (x_pre, y_pre) {
            (None, Some(_)) => true,
            (Some(p), Some(q)) => pre_cmp(p, q).is_gt(),
            _ => false,
        },
        o => o.is_gt(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub page: String,
    pub prerelease: bool,
    pub assets: Vec<Asset>,
}

impl Release {
    /// The asset whose name ends with `suffix` (e.g. `-windows-x64.msi`).
    pub fn asset(&self, suffix: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name.ends_with(suffix))
    }
}

fn parse_one(v: &serde_json::Value) -> Option<Release> {
    if v.get("draft").and_then(|d| d.as_bool()).unwrap_or(false) {
        return None;
    }
    let tag = v.get("tag_name")?.as_str()?;
    let page = v.get("html_url")?.as_str()?;
    if !page.starts_with("https://") {
        return None;
    }
    let assets = v
        .get("assets")
        .and_then(|a| a.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|a| {
                    let url = a.get("browser_download_url")?.as_str()?;
                    let name = a.get("name")?.as_str()?;
                    url.starts_with("https://").then(|| Asset {
                        name: name.to_string(),
                        url: url.to_string(),
                        size: a.get("size").and_then(|s| s.as_u64()).unwrap_or(0),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Release {
        version: tag.trim_start_matches('v').to_string(),
        page: page.to_string(),
        prerelease: v
            .get("prerelease")
            .and_then(|p| p.as_bool())
            .unwrap_or(false),
        assets,
    })
}

/// Releases from a GitHub API response: a list, or a single release object.
pub fn parse_releases(json: &[u8]) -> Vec<Release> {
    match serde_json::from_slice::<serde_json::Value>(json) {
        Ok(serde_json::Value::Array(list)) => list.iter().filter_map(parse_one).collect(),
        Ok(v) => parse_one(&v).into_iter().collect(),
        Err(_) => Vec::new(),
    }
}

/// The newest release newer than `current`. Pre-releases are offered only to
/// users who already run one.
pub fn pick(releases: &[Release], current: &str) -> Option<Release> {
    let wants_pre = current.contains('-');
    releases
        .iter()
        .filter(|r| wants_pre || !r.prerelease)
        .filter(|r| is_newer(&r.version, current))
        .fold(None::<&Release>, |best, r| match best {
            Some(b) if !is_newer(&r.version, &b.version) => Some(b),
            _ => Some(r),
        })
        .cloned()
}

/// The lowercase SHA-256 of `name` in a `sha256sum`-style list.
pub fn checksum_for(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let mut it = line.split_whitespace();
        let hash = it.next()?;
        let file = it.next()?.trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

/// Lowercase hex SHA-256 of `data`.
pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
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
        assert!(is_newer("1.0.0-rc.2", "1.0.0-rc.1"));
        assert!(is_newer("1.0.0-rc.10", "1.0.0-rc.9"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0-rc.1"));
        assert!(is_newer("1.0.0-rc.1", "0.1.2"));
        assert!(is_newer("1.0.0", "1.0.0-rc.9"));
        assert!(!is_newer("1.0.0-rc.9", "1.0.0"));
    }

    #[test]
    fn list_url_from_feed() {
        let base = "https://api.github.com/repos/o/r/releases";
        assert_eq!(list_url(base), format!("{base}?per_page=20"));
        assert_eq!(
            list_url(&format!("{base}/latest")),
            format!("{base}?per_page=20")
        );
    }

    const LIST: &[u8] = br#"[
      {"tag_name":"v1.1.0-rc.1","html_url":"https://github.com/o/r/releases/tag/v1.1.0-rc.1","prerelease":true,"draft":false,
       "assets":[{"name":"TBitKey-1.1.0-rc.1-windows-x64.msi","browser_download_url":"https://github.com/o/r/releases/download/v1.1.0-rc.1/TBitKey-1.1.0-rc.1-windows-x64.msi","size":5}]},
      {"tag_name":"v2.0.0","html_url":"https://github.com/o/r/releases/tag/v2.0.0","draft":true,"assets":[]},
      {"tag_name":"v1.0.0","html_url":"https://github.com/o/r/releases/tag/v1.0.0","prerelease":false,
       "assets":[{"name":"SHA256SUMS.txt","browser_download_url":"https://github.com/o/r/releases/download/v1.0.0/SHA256SUMS.txt","size":3},
                 {"name":"evil","browser_download_url":"http://x/evil","size":1}]},
      {"tag_name":"v0.1.2","html_url":"https://github.com/o/r/releases/tag/v0.1.2","assets":[]}
    ]"#;

    #[test]
    fn parses_and_picks() {
        let all = parse_releases(LIST);
        assert_eq!(all.len(), 3); // draft skipped
        assert_eq!(all[1].assets.len(), 1); // http asset skipped
        assert!(all[0].asset("-windows-x64.msi").is_some());

        // A release build is offered only releases.
        assert_eq!(pick(&all, "0.1.2").unwrap().version, "1.0.0");
        assert_eq!(pick(&all, "1.0.0"), None);
        // A pre-release build is offered the newest of either.
        assert_eq!(pick(&all, "1.0.0-rc.1").unwrap().version, "1.1.0-rc.1");
        assert_eq!(pick(&all, "1.1.0-rc.1"), None);

        // A single object (the old /latest feed) still parses.
        let one =
            br#"{"tag_name":"v1.2.3","html_url":"https://github.com/o/r/releases/tag/v1.2.3"}"#;
        assert_eq!(parse_releases(one)[0].version, "1.2.3");
        assert!(parse_releases(b"{}").is_empty());
        assert!(parse_releases(br#"{"tag_name":"1","html_url":"file:///x"}"#).is_empty());
    }

    #[test]
    fn reads_checksums() {
        let h = "a".repeat(64);
        let sums = format!(
            "{h}  TBitKey-1.0.0-macOS.dmg\n{}  *TBitKey.zip\n",
            "B".repeat(64)
        );
        assert_eq!(checksum_for(&sums, "TBitKey-1.0.0-macOS.dmg"), Some(h));
        assert_eq!(checksum_for(&sums, "TBitKey.zip"), Some("b".repeat(64)));
        assert_eq!(checksum_for(&sums, "other"), None);
        assert_eq!(checksum_for("xyz  f", "f"), None);
    }

    #[test]
    fn hashes() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
