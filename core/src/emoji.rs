//! Emoji codes: typing a code such as `:)` or `:huhu:` and then Space inserts
//! the emoji. Codes are case-sensitive and must stand alone (whitespace before
//! and after them).
//!
//! The default list favours what people already type: the classic emoticons
//! Messenger and Facebook turn into emoji, and short `:name:` codes in the
//! style of Discord/Slack for the emoji young Vietnamese users reach for most
//! (😭 💀 🤡 🫠 🥹 🔥 …), including Vietnamese words without tones
//! (`:huhu:`, `:camon:`, `:chet:`). Emoticons Vietnamese users write as text
//! on purpose — `:))`, `=))`, `:v` — are left out so they stay text.

use std::collections::HashMap;

/// Built-in codes, one `code<TAB>emoji` per line (same format as the user file).
pub const DEFAULTS: &str = "\
:)\t🙂
:D\t😄
;)\t😉
:(\t🙁
:'(\t😢
:P\t😛
:p\t😛
:o\t😮
:O\t😮
:*\t😘
:3\t😺
:|\t😐
-_-\t😑
^^\t😊
^_^\t😊
T_T\t😭
>.<\t😣
B)\t😎
<3\t❤️
</3\t💔
(y)\t👍
:joy:\t😂
:rofl:\t🤣
:sob:\t😭
:skull:\t💀
:clown:\t🤡
:melt:\t🫠
:holdtears:\t🥹
:pleading:\t🥺
:smiletear:\t🥲
:upside:\t🙃
:eyeroll:\t🙄
:flushed:\t😳
:sweat:\t😅
:sigh:\t😮‍💨
:mindblown:\t🤯
:thinking:\t🤔
:shush:\t🤫
:peek:\t🫣
:salute:\t🫡
:cool:\t😎
:heart:\t❤️
:hearteyes:\t😍
:hearthands:\t🫶
:sparkles:\t✨
:fire:\t🔥
:100:\t💯
:eyes:\t👀
:pray:\t🙏
:clap:\t👏
:ok:\t👌
:like:\t👍
:muscle:\t💪
:party:\t🥳
:tada:\t🎉
:gift:\t🎁
:haha:\t😆
:hihi:\t🤭
:hehe:\t😁
:huhu:\t😭
:chet:\t💀
:thuong:\t🥰
:camon:\t🙏
:xinloi:\t🥺
:buon:\t😔
:tuc:\t😤
:gian:\t😡
:ngai:\t🫣
:ngu:\t😴
:doi:\t🤤
:vn:\t🇻🇳
:tet:\t🧧
:cafe:\t☕
:pho:\t🍜
:bia:\t🍻
";

#[derive(Clone, Debug, Default)]
pub struct EmojiTable {
    /// Code → emoji, in insertion order for display.
    entries: Vec<(String, String)>,
    index: HashMap<String, usize>,
}

impl EmojiTable {
    /// The built-in list.
    pub fn with_defaults() -> Self {
        let mut t = EmojiTable::default();
        t.load_text(DEFAULTS);
        t
    }

    fn valid_code(code: &str) -> bool {
        !code.is_empty() && code.chars().count() <= 24 && !code.chars().any(char::is_whitespace)
    }

    /// Adds or replaces a code; an empty emoji removes it.
    pub fn set(&mut self, code: &str, emoji: &str) {
        let code = code.trim();
        let emoji = emoji.trim();
        if !Self::valid_code(code) {
            return;
        }
        if emoji.is_empty() {
            self.remove(code);
            return;
        }
        match self.index.get(code) {
            Some(&i) => self.entries[i].1 = emoji.to_owned(),
            None => {
                self.index.insert(code.to_owned(), self.entries.len());
                self.entries.push((code.to_owned(), emoji.to_owned()));
            }
        }
    }

    pub fn remove(&mut self, code: &str) {
        let code = code.trim();
        if self.index.remove(code).is_some() {
            self.entries.retain(|(c, _)| c != code);
            self.index = self
                .entries
                .iter()
                .enumerate()
                .map(|(i, (c, _))| (c.clone(), i))
                .collect();
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.entries.iter().map(|(c, e)| (c, e))
    }

    /// The emoji for exactly `code` (case-sensitive).
    pub fn get(&self, code: &str) -> Option<&str> {
        self.index.get(code).map(|&i| self.entries[i].1.as_str())
    }

    /// Loads `code<TAB>emoji` lines (codes may contain `:`, so only Tab separates).
    /// Lines starting with `#` are comments. Returns the number of entries read.
    pub fn load_text(&mut self, text: &str) -> usize {
        let mut n = 0;
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split('\t');
            if let (Some(code), Some(emoji)) = (parts.next(), parts.next()) {
                if Self::valid_code(code.trim()) && !emoji.trim().is_empty() {
                    self.set(code, emoji);
                    n += 1;
                }
            }
        }
        n
    }

    /// `code<TAB>emoji` lines in table order.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for (c, e) in &self.entries {
            s.push_str(c);
            s.push('\t');
            s.push_str(e);
            s.push('\n');
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_load_and_round_trip() {
        let t = EmojiTable::with_defaults();
        assert!(t.len() > 60);
        assert_eq!(t.get(":)"), Some("🙂"));
        assert_eq!(t.get(":skull:"), Some("💀"));
        assert_eq!(t.get(":))"), None, "Vietnamese text emoticons stay text");
        assert_eq!(t.get(":v"), None);
        let mut u = EmojiTable::default();
        u.load_text(&t.to_text());
        assert_eq!(u.len(), t.len());
    }

    #[test]
    fn edits() {
        let mut t = EmojiTable::default();
        t.set(":x:", "❌");
        t.set(":x:", "✖️");
        assert_eq!(t.get(":x:"), Some("✖️"));
        assert_eq!(t.len(), 1);
        t.set("bad code", "x");
        assert_eq!(t.len(), 1);
        t.set(":y:", "✅");
        t.remove(":x:");
        assert_eq!(t.get(":x:"), None);
        assert_eq!(t.get(":y:"), Some("✅"));
        t.set(":y:", "");
        assert!(t.is_empty());
    }
}
