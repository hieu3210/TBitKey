//! Word lists for English detection: common English words, and the
//! Vietnamese syllables in real use.
//!
//! Both lists are sorted text, one entry per line, searched in place (no
//! allocation, no start-up cost). See `core/data/README.md` for their sources.

use crate::letter::{compose_case, Tone};
use crate::syllable::Syllable;

/// Lowercase English words (SCOWL size 35 and tech words).
static ENGLISH: &str = include_str!("../data/english.txt");

/// Lowercase English names (SCOWL size 50) that are no common word.
static NAMES: &str = include_str!("../data/names.txt");

/// Lowercase English acronyms of 3 to 6 letters (SCOWL size 50).
static ACRONYMS: &str = include_str!("../data/acronyms.txt");

/// Vietnamese syllables from hunspell-vi, as the letters without tone mark
/// followed by the tone number ("hoa1" = hoà, "viêt5" = việt).
static VIETNAMESE: &str = include_str!("../data/vietnamese.txt");

/// Is `word` (ASCII letters, any case) a common English word?
pub fn is_english_word(word: &str) -> bool {
    contains(ENGLISH, word)
}

/// Is `word` (ASCII letters, any case) an English name ("Jessica")?
pub fn is_english_name(word: &str) -> bool {
    contains(NAMES, word)
}

/// Is `word` (ASCII letters, any case) an English acronym ("NASA")?
pub fn is_english_acronym(word: &str) -> bool {
    contains(ACRONYMS, word)
}

fn contains(list: &str, word: &str) -> bool {
    let Some(key) = lower_ascii(word) else {
        return false;
    };
    let at = lower_bound(list, key.as_bytes());
    line_at(list, at) == key.as_bytes()
}

/// Does some English word or name start with `prefix` (ASCII letters, any
/// case)?
pub fn is_english_prefix(prefix: &str) -> bool {
    let Some(key) = lower_ascii(prefix) else {
        return false;
    };
    [ENGLISH, NAMES]
        .iter()
        .any(|list| line_at(list, lower_bound(list, key.as_bytes())).starts_with(key.as_bytes()))
}

/// Is the syllable one that Vietnamese really uses (not only a possible
/// spelling: "dơn" and "bóa" are possible, but no word)?
pub fn is_vietnamese_syllable(syl: &Syllable) -> bool {
    let mut key = String::with_capacity(syl.chars.len() * 2 + 1);
    for c in &syl.chars {
        key.push(compose_case(c.base, c.mark, Tone::None, false));
    }
    key.push(char::from(b'0' + syl.tone as u8));
    let at = lower_bound(VIETNAMESE, key.as_bytes());
    line_at(VIETNAMESE, at) == key.as_bytes()
}

fn lower_ascii(word: &str) -> Option<String> {
    if word.is_empty() || word.len() > 32 || !word.bytes().all(|b| b.is_ascii_alphabetic()) {
        return None;
    }
    Some(word.to_ascii_lowercase())
}

/// Byte offset of the first line that is not less than `key`.
fn lower_bound(list: &str, key: &[u8]) -> usize {
    let bytes = list.as_bytes();
    let (mut lo, mut hi) = (0, bytes.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let start = bytes[..mid]
            .iter()
            .rposition(|&b| b == b'\n')
            .map_or(0, |i| i + 1);
        let start = start.max(lo);
        let end = bytes[start..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(bytes.len(), |i| start + i);
        if trim_cr(&bytes[start..end]) < key {
            lo = end + 1;
        } else {
            hi = start;
        }
    }
    lo.min(bytes.len())
}

fn line_at(list: &str, at: usize) -> &[u8] {
    let bytes = &list.as_bytes()[at..];
    let end = bytes
        .iter()
        .position(|&b| b == b'\n')
        .unwrap_or(bytes.len());
    trim_cr(&bytes[..end])
}

/// A line without the `\r` of a CRLF checkout.
fn trim_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_sorted() {
        for list in [ENGLISH, NAMES, ACRONYMS, VIETNAMESE] {
            let lines: Vec<&str> = list.lines().collect();
            assert!(lines.windows(2).all(|w| w[0].as_bytes() < w[1].as_bytes()));
            assert!(
                !list.contains('\r'),
                "word lists must be LF (.gitattributes)"
            );
        }
    }

    #[test]
    fn english_lookup() {
        for w in ["the", "download", "Coffee", "TASK", "zoom", "zymurgy"] {
            assert_eq!(is_english_word(w), w != "zymurgy", "{w}");
        }
        assert!(is_english_name("Jessica"));
        assert!(!is_english_name("coffee"));
        assert!(is_english_prefix("Mississ"));
        assert!(!is_english_word("dowwnload"));
        assert!(!is_english_word("tassk"));
        assert!(!is_english_word(""));
        assert!(!is_english_word("café"));
        assert!(is_english_prefix("coffe"));
        assert!(is_english_prefix("downl"));
        assert!(!is_english_prefix("dowwn"));
    }

    #[test]
    fn crlf_lists_still_work() {
        let list = "apple\r\nbanana\r\ncherry\r\n";
        assert!(contains(list, "banana"));
        assert!(contains(list, "Cherry"));
        assert!(!contains(list, "banan"));
        assert!(!contains(list, "date"));
    }

    #[test]
    fn every_word_is_found() {
        for list in [ENGLISH, NAMES, ACRONYMS, VIETNAMESE] {
            for line in list.lines() {
                let at = lower_bound(list, line.as_bytes());
                assert_eq!(line_at(list, at), line.as_bytes(), "{line}");
            }
        }
    }
}
