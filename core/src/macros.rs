//! Gõ tắt (text expansion), e.g. "vn" → "Việt Nam".

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct MacroTable {
    map: HashMap<String, String>,
}

impl MacroTable {
    pub fn set(&mut self, key: &str, value: &str) {
        let k = key.trim().to_lowercase();
        if k.is_empty() {
            return;
        }
        if value.is_empty() {
            self.map.remove(&k);
        } else {
            self.map.insert(k, value.to_owned());
        }
    }

    pub fn remove(&mut self, key: &str) {
        self.map.remove(&key.trim().to_lowercase());
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&String, &String)> {
        self.map.iter()
    }

    /// Looks up `word`; the expansion follows the case of what was typed:
    /// "vn" → "Việt Nam", "Vn" → "Việt Nam", "VN" → "VIỆT NAM".
    pub fn expand(&self, word: &str) -> Option<String> {
        if self.map.is_empty() || word.is_empty() {
            return None;
        }
        let value = self.map.get(&word.to_lowercase())?;
        let letters: Vec<char> = word.chars().filter(|c| c.is_alphabetic()).collect();
        let all_upper = letters.len() > 1 && letters.iter().all(|c| c.is_uppercase());
        let first_upper = letters.first().is_some_and(|c| c.is_uppercase());
        Some(if all_upper {
            value.to_uppercase()
        } else if first_upper {
            let mut cs = value.chars();
            match cs.next() {
                Some(f) => f.to_uppercase().chain(cs).collect(),
                None => String::new(),
            }
        } else {
            value.clone()
        })
    }

    /// Loads the common "key<TAB or :>value" one-per-line text format
    /// (compatible with OpenKey/UniKey exports). Lines starting with `;` or `#`
    /// are comments. Returns the number of entries read.
    pub fn load_text(&mut self, text: &str) -> usize {
        let mut n = 0;
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            let split = line.find('\t').or_else(|| line.find(':'));
            if let Some(i) = split {
                let (k, v) = (&line[..i], line[i + 1..].trim());
                if !k.trim().is_empty() && !v.is_empty() {
                    self.set(k, v);
                    n += 1;
                }
            }
        }
        n
    }

    /// Writes the table as "key\tvalue" lines, sorted by key.
    pub fn to_text(&self) -> String {
        let mut entries: Vec<_> = self.map.iter().collect();
        entries.sort();
        let mut s = String::new();
        for (k, v) in entries {
            s.push_str(k);
            s.push('\t');
            s.push_str(v);
            s.push('\n');
        }
        s
    }
}
