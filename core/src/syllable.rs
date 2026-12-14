//! Syllable model: a word being typed, how it splits into
//! initial consonant + vowel nucleus + final consonant, where the tone goes,
//! and whether it can still become a Vietnamese syllable.

use crate::letter::{compose_case, is_vowel, Mark, Tone};

/// One character of the word being typed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct VChar {
    /// Lowercase base letter (`a`, `d`, `n`, …) or any other typed character.
    pub base: char,
    pub mark: Mark,
    pub upper: bool,
    /// Created by a lone Telex `w` (→ ư); undoing it gives back `w`.
    pub from_w: bool,
}

impl VChar {
    pub fn plain(c: char) -> Self {
        let lower = c.to_lowercase().next().unwrap_or(c);
        VChar {
            base: lower,
            mark: Mark::None,
            upper: lower != c,
            from_w: false,
        }
    }
    #[inline]
    pub fn is_vowel(&self) -> bool {
        is_vowel(self.base)
    }
}

/// Locks set when the user undoes a transformation (e.g. `ss`, `aaa`, `ww`),
/// so further keys of that kind are typed literally in this word.
pub mod lock {
    pub const TONE: u8 = 1;
    pub const CIRCUMFLEX: u8 = 2;
    pub const HORN: u8 = 4;
    pub const BREVE: u8 = 8;
    pub const STROKE: u8 = 16;
}

#[derive(Clone, Debug, Default)]
pub struct Syllable {
    pub chars: Vec<VChar>,
    pub tone: Tone,
    pub locks: u8,
    /// A doubled-letter mark (Telex aa, ee, oo, dd) was typed after the final
    /// consonant ("tranaf" → trần, but also "photo" → phôt).
    pub late_mark: bool,
}

/// Valid complete initial consonants.
const INITIALS: [&str; 29] = [
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "q", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

/// Rhymes (nucleus + final) written with base letters only (marks removed).
/// Used as a prefix dictionary: a word is a plausible Vietnamese syllable
/// while its rhyme is a prefix of one of these.
const RHYMES: &[&str] = &[
    // a ă â
    "a", "ai", "ao", "au", "ay", "ac", "ach", "am", "an", "ang", "anh", "ap", "at",
    // e ê
    "e", "eo", "ec", "ech", "em", "en", "eng", "enh", "ep", "et", "eu", // i ia iê
    "i", "ia", "iu", "ich", "im", "in", "inh", "ip", "it", "iec", "iem", "ien", "ieng", "iep",
    "iet", "ieu", // o ô ơ oo
    "o", "oi", "oc", "om", "on", "ong", "op", "ot", "ooc", "oong", // oa oă oe
    "oa", "oai", "oay", "oao", "oac", "oach", "oam", "oan", "oang", "oanh", "oap", "oat", "oe",
    "oeo", "oen", "oet", "oec", // u ư uâ uê uô ươ uơ uy
    "u", "ua", "ui", "uu", "uc", "um", "un", "ung", "up", "ut", "uan", "uang", "uat", "uay", "ue",
    "uenh", "uech", "uen", "uo", "uoc", "uoi", "uom", "uon", "uong", "uop", "uot", "uou", "uy",
    "uya", "uyu", "uych", "uynh", "uyp", "uyt", "uyen", "uyet",
    // y yê (also after qu: quy, quýt, quỳnh, quyết)
    "y", "yem", "yen", "yeng", "yet", "yeu", "ych", "ynh", "yp", "yt",
];

/// Vowel nuclei with their marks: `^` circumflex, `(` breve, `+` horn after the letter.
const NUCLEI: &[&str] = &[
    "a", "a(", "a^", "e", "e^", "i", "o", "o^", "o+", "u", "u+", "y", "ai", "ao", "au", "ay",
    "a^u", "a^y", "eo", "e^u", "ia", "ie^", "iu", "oa", "oa(", "oe", "oi", "o^i", "o+i", "oo",
    "ua", "ua^", "ue^", "ui", "uo^", "uo+", "u+o+", "u+a", "u+i", "u+u", "uy", "ye^", "oai", "oay",
    "oao", "oeo", "ie^u", "ye^u", "uo^i", "u+o+i", "u+o+u", "uya", "uye^", "uyu", "ua^y",
];

/// Does `nuc` carry exactly the letters and marks of some nucleus?
fn nucleus_exact(nuc: &[VChar]) -> bool {
    NUCLEI.iter().any(|pattern| {
        let mut p = pattern.chars().peekable();
        let mut letters = 0;
        while let Some(b) = p.next() {
            let m = match p.peek() {
                Some('^') => Mark::Circumflex,
                Some('(') => Mark::Breve,
                Some('+') => Mark::Horn,
                _ => Mark::None,
            };
            if m != Mark::None {
                p.next();
            }
            match nuc.get(letters) {
                Some(v) if v.base == b && v.mark == m => letters += 1,
                _ => return false,
            }
        }
        letters == nuc.len()
    })
}

/// Is `nuc` (the vowel run) compatible with some nucleus? Unmarked letters may
/// still receive a mark later, so they match any mark.
pub(crate) fn nucleus_fits(nuc: &[VChar]) -> bool {
    'next: for pattern in NUCLEI {
        let mut p = pattern.chars().peekable();
        for v in nuc {
            let Some(b) = p.next() else { continue 'next };
            let m = match p.peek() {
                Some('^') => Mark::Circumflex,
                Some('(') => Mark::Breve,
                Some('+') => Mark::Horn,
                _ => Mark::None,
            };
            if m != Mark::None {
                p.next();
            }
            if b != v.base || (v.mark != Mark::None && v.mark != m) {
                continue 'next;
            }
        }
        return true;
    }
    false
}

/// Split of a syllable into `[0, init_end)` initial, `[init_end, nuc_end)`
/// vowel nucleus and `[nuc_end, len)` final.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Split {
    pub init_end: usize,
    pub nuc_end: usize,
}

impl Syllable {
    pub fn clear(&mut self) {
        self.chars.clear();
        self.tone = Tone::None;
        self.locks = 0;
        self.late_mark = false;
    }

    /// Has a consonant been typed after the vowels (a final: n, ng, t …)?
    pub fn has_final(&self) -> bool {
        let s = self.split();
        s.nuc_end > s.init_end && s.nuc_end < self.chars.len()
    }

    /// Are the letters after the vowels one of the Vietnamese finals
    /// (c, ch, m, n, ng, nh, p, t)? "Downl" has "nl": not one syllable.
    pub fn final_is_valid(&self) -> bool {
        let s = self.split();
        let fin: String = self.chars[s.nuc_end..].iter().map(|v| v.base).collect();
        matches!(
            fin.as_str(),
            "" | "c" | "ch" | "m" | "n" | "ng" | "nh" | "p" | "t"
        )
    }

    /// Stop finals (c, ch, p, t) need sắc or nặng; without one the word is
    /// not Vietnamese ("phôt" from "photo").
    pub fn stop_final_has_tone(&self) -> bool {
        let s = self.split();
        let stop = self.chars[s.nuc_end..]
            .first()
            .is_some_and(|f| matches!(f.base, 'c' | 'p' | 't'));
        !stop || matches!(self.tone, Tone::Acute | Tone::Dot)
    }

    pub fn has_vowel(&self) -> bool {
        self.chars.iter().any(|c| c.is_vowel())
    }

    /// Letters only and no vowel, as in an abbreviation (ĐHQG, BĐCL, HĐND).
    /// Nothing but đ can change in such a word, so it is never checked as a
    /// syllable.
    pub fn is_abbreviation(&self) -> bool {
        !self.chars.is_empty()
            && !self.has_vowel()
            && self.chars.iter().all(|c| c.base.is_ascii_alphabetic())
    }

    pub fn has_stroke(&self) -> bool {
        self.chars.iter().any(|c| c.mark == Mark::Stroke)
    }

    pub fn split(&self) -> Split {
        let c = &self.chars;
        let n = c.len();
        let mut i = 0;
        while i < n && !c[i].is_vowel() {
            i += 1;
        }
        if i < n && i > 0 {
            // "qu" and "gi" take their vowel into the initial.
            let qu = c[i - 1].base == 'q' && c[i].base == 'u' && c[i].mark == Mark::None;
            let gi =
                i == 1 && c[0].base == 'g' && c[1].base == 'i' && i + 1 < n && c[i + 1].is_vowel();
            if qu || gi {
                i += 1;
            }
        }
        let mut j = i;
        while j < n && c[j].is_vowel() {
            j += 1;
        }
        Split {
            init_end: i,
            nuc_end: j,
        }
    }

    /// "uơ"/"ưo" followed by more letters becomes "ươ" (dduowc → được),
    /// while a word-final "uơ" stays (thuở, huơ).
    pub fn normalize_uo(&mut self) {
        let s = self.split();
        for i in s.init_end..s.nuc_end.saturating_sub(1) {
            let (u, o) = (self.chars[i], self.chars[i + 1]);
            if u.base == 'u'
                && o.base == 'o'
                && (u.mark == Mark::Horn) != (o.mark == Mark::Horn)
                && i + 2 < self.chars.len()
            {
                self.chars[i].mark = Mark::Horn;
                self.chars[i + 1].mark = Mark::Horn;
            }
        }
    }

    /// Index of the character that carries the tone mark.
    /// `modern` = new style (hoà, thuỷ, khoẻ); otherwise old style (hòa, thủy, khỏe).
    pub fn tone_position(&self, modern: bool) -> Option<usize> {
        let s = self.split();
        let nuc = &self.chars[s.init_end..s.nuc_end];
        if nuc.is_empty() {
            // "qu", "gi" alone: tone goes on u / i.
            if s.init_end > 0 && self.chars[s.init_end - 1].is_vowel() {
                return Some(s.init_end - 1);
            }
            return None;
        }
        let has_final = s.nuc_end < self.chars.len();
        let idx = if let Some(k) = nuc
            .iter()
            .rposition(|v| matches!(v.mark, Mark::Circumflex | Mark::Breve | Mark::Horn))
        {
            k
        } else if has_final {
            nuc.len() - 1
        } else {
            match nuc.len() {
                1 => 0,
                2 => {
                    let pair = (nuc[0].base, nuc[1].base);
                    if modern && matches!(pair, ('o', 'a') | ('o', 'e') | ('u', 'y')) {
                        1
                    } else {
                        0
                    }
                }
                _ => 1,
            }
        };
        Some(s.init_end + idx)
    }

    /// Renders the syllable as Unicode (precomposed) text.
    pub fn render_into(&self, modern: bool, out: &mut String) {
        let pos = if self.tone == Tone::None {
            None
        } else {
            self.tone_position(modern)
        };
        for (i, v) in self.chars.iter().enumerate() {
            let tone = if Some(i) == pos {
                self.tone
            } else {
                Tone::None
            };
            out.push(compose_case(v.base, v.mark, tone, v.upper));
        }
    }

    /// Is this a finished Vietnamese syllable? Stricter than [`is_plausible`]:
    /// the rhyme must be a whole rhyme and the vowel marks must be exactly those
    /// of a real nucleus ("ủe" could still become "uể" while typing, but at the
    /// end of the word it is not Vietnamese).
    ///
    /// [`is_plausible`]: Self::is_plausible
    pub fn is_complete(&self) -> bool {
        if !self.is_plausible() {
            return false;
        }
        let s = self.split();
        if s.init_end == self.chars.len() {
            return true; // consonants only, e.g. "đ"
        }
        let rhyme: String = self.chars[s.init_end..].iter().map(|v| v.base).collect();
        RHYMES.contains(&rhyme.as_str())
            && nucleus_exact(&self.chars[s.init_end..s.nuc_end])
            // A stop final (c, ch, p, t) takes sắc or nặng: "bôt" is no word.
            && self.stop_final_has_tone()
    }

    /// Can this still become (or is it) a Vietnamese syllable?
    pub fn is_plausible(&self) -> bool {
        if self.chars.iter().any(|c| !c.base.is_ascii_alphabetic()) {
            return false;
        }
        let s = self.split();
        let mut initial = String::with_capacity(4);
        for v in &self.chars[..s.init_end] {
            initial.push(if v.base == 'd' && v.mark == Mark::Stroke {
                'đ'
            } else {
                v.base
            });
        }
        if s.init_end == self.chars.len() {
            // Only consonants so far (or qu / gi): must be a prefix of an initial.
            return INITIALS.iter().any(|i| i.starts_with(initial.as_str()));
        }
        if !INITIALS.contains(&initial.as_str()) {
            return false;
        }
        if initial == "q" {
            return false; // q must be followed by u
        }
        let mut rhyme = String::with_capacity(6);
        for v in &self.chars[s.init_end..] {
            rhyme.push(v.base);
        }
        if !RHYMES.iter().any(|r| r.starts_with(rhyme.as_str())) {
            return false;
        }
        // Marks must fit a real vowel nucleus (rules out "neư", "âo" …).
        if !nucleus_fits(&self.chars[s.init_end..s.nuc_end]) {
            return false;
        }
        // Stop finals (c, ch, p, t) only take sắc or nặng.
        let fin = &self.chars[s.nuc_end..];
        let stop_final = fin
            .first()
            .is_some_and(|f| matches!(f.base, 'c' | 'p' | 't'));
        !(stop_final && matches!(self.tone, Tone::Grave | Tone::Hook | Tone::Tilde))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syl(s: &str) -> Syllable {
        Syllable {
            chars: s.chars().map(VChar::plain).collect(),
            tone: Tone::None,
            locks: 0,
            late_mark: false,
        }
    }

    #[test]
    fn split_qu_gi() {
        assert_eq!(
            syl("qua").split(),
            Split {
                init_end: 2,
                nuc_end: 3
            }
        );
        assert_eq!(
            syl("gia").split(),
            Split {
                init_end: 2,
                nuc_end: 3
            }
        );
        assert_eq!(
            syl("gin").split(),
            Split {
                init_end: 1,
                nuc_end: 2
            }
        );
        assert_eq!(
            syl("nghieng").split(),
            Split {
                init_end: 3,
                nuc_end: 5
            }
        );
    }

    #[test]
    fn plausible() {
        for w in [
            "ngh", "tr", "nghieng", "khuyen", "thuong", "q", "qu", "quy", "gi", "x", "xoong",
        ] {
            assert!(syl(w).is_plausible(), "{w}");
        }
        for w in ["f", "window", "class", "dr", "terminal", "qa", "the1"] {
            assert!(!syl(w).is_plausible(), "{w}");
        }
    }
}
