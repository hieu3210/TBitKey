//! Output charsets (bảng mã) and conversion between them.
//!
//! Legacy 8-bit charsets (TCVN3, VNI-Windows) are represented as Unicode
//! strings whose characters are U+0000..U+00FF, i.e. each byte maps to the
//! Latin-1 character with the same value. That is what an app using a
//! legacy Vietnamese font expects to receive.

use crate::letter::{compose_case, decompose, Mark, Tone, VOWEL_ROWS};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
#[repr(u32)]
pub enum Charset {
    /// Unicode dựng sẵn (NFC)
    #[default]
    Unicode = 0,
    /// Unicode tổ hợp: precomposed â ă ê ô ơ ư đ + combining tone mark
    UnicodeComposite = 1,
    /// TCVN3 (ABC)
    Tcvn3 = 2,
    /// VNI-Windows
    VniWindows = 3,
    /// VIQR text (a' a` a? a~ a. a^ a( o+ dd)
    Viqr = 4,
}

impl Charset {
    pub const ALL: [Charset; 5] = [
        Charset::Unicode,
        Charset::UnicodeComposite,
        Charset::Tcvn3,
        Charset::VniWindows,
        Charset::Viqr,
    ];

    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Charset::UnicodeComposite,
            2 => Charset::Tcvn3,
            3 => Charset::VniWindows,
            4 => Charset::Viqr,
            _ => Charset::Unicode,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Charset::Unicode => "unicode",
            Charset::UnicodeComposite => "unicode-composite",
            Charset::Tcvn3 => "tcvn3",
            Charset::VniWindows => "vni-windows",
            Charset::Viqr => "viqr",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "unicode" | "utf8" | "utf-8" => Some(Charset::Unicode),
            "unicode-composite" | "composite" | "nfd" => Some(Charset::UnicodeComposite),
            "tcvn3" | "abc" => Some(Charset::Tcvn3),
            "vni" | "vni-windows" | "vniwin" => Some(Charset::VniWindows),
            "viqr" => Some(Charset::Viqr),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------- TCVN3 ----

/// TCVN3 bytes for each lowercase vowel row, same order as `VOWEL_ROWS`.
const TCVN3_ROWS: [[u8; 6]; 12] = [
    [b'a', 0xB5, 0xB6, 0xB7, 0xB8, 0xB9], // a
    [0xA8, 0xBB, 0xBC, 0xBD, 0xBE, 0xC6], // ă
    [0xA9, 0xC7, 0xC8, 0xC9, 0xCA, 0xCB], // â
    [b'e', 0xCC, 0xCE, 0xCF, 0xD0, 0xD1], // e
    [0xAA, 0xD2, 0xD3, 0xD4, 0xD5, 0xD6], // ê
    [b'i', 0xD7, 0xD8, 0xDC, 0xDD, 0xDE], // i
    [b'o', 0xDF, 0xE1, 0xE2, 0xE3, 0xE4], // o
    [0xAB, 0xE5, 0xE6, 0xE7, 0xE8, 0xE9], // ô
    [0xAC, 0xEA, 0xEB, 0xEC, 0xED, 0xEE], // ơ
    [b'u', 0xEF, 0xF1, 0xF2, 0xF3, 0xF4], // u
    [0xAD, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9], // ư
    [b'y', 0xFA, 0xFB, 0xFC, 0xFD, 0xFE], // y
];

fn tcvn3_letter(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    if base == 'd' && mark == Mark::Stroke {
        out.push(if upper { '\u{A7}' } else { '\u{AE}' });
        return;
    }
    let Some(row) = VOWEL_ROWS
        .iter()
        .position(|(b, m, _)| *b == base && *m == mark)
    else {
        out.push(if upper {
            base.to_ascii_uppercase()
        } else {
            base
        });
        return;
    };
    if upper && tone == Tone::None {
        // TCVN3 only has capitals for the untoned marked vowels.
        let cap = match (base, mark) {
            ('a', Mark::Breve) => Some(0xA1u8),
            ('a', Mark::Circumflex) => Some(0xA2),
            ('e', Mark::Circumflex) => Some(0xA3),
            ('o', Mark::Circumflex) => Some(0xA4),
            ('o', Mark::Horn) => Some(0xA5),
            ('u', Mark::Horn) => Some(0xA6),
            (b, Mark::None) => {
                out.push(b.to_ascii_uppercase());
                return;
            }
            _ => None,
        };
        if let Some(c) = cap {
            out.push(c as char);
            return;
        }
    }
    // Capital toned vowels do not exist in TCVN3: use the lowercase byte
    // (documents use the uppercase VnXxxH fonts for capitals).
    out.push(TCVN3_ROWS[row][tone as usize] as char);
}

// ---------------------------------------------------------- VNI-Windows ----

/// Second byte for a, e, o, u, y with a tone (sắc ù, huyền ø, hỏi û, ngã õ, nặng ï).
fn vni_tone_byte(tone: Tone) -> Option<u8> {
    match tone {
        Tone::None => None,
        Tone::Acute => Some(0xF9),
        Tone::Grave => Some(0xF8),
        Tone::Hook => Some(0xFB),
        Tone::Tilde => Some(0xF5),
        Tone::Dot => Some(0xEF),
    }
}

fn vni_letter(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    let up = |b: u8| -> char {
        if upper && b >= 0xE0 {
            (b - 0x20) as char
        } else {
            b as char
        }
    };
    let base_ch = if upper {
        base.to_ascii_uppercase()
    } else {
        base
    };
    match (base, mark) {
        ('d', Mark::Stroke) => out.push(up(0xF1)),
        ('o', Mark::Horn) => {
            out.push(up(0xF4));
            if let Some(t) = vni_tone_byte(tone) {
                out.push(up(t));
            }
        }
        ('u', Mark::Horn) => {
            out.push(up(0xF6));
            if let Some(t) = vni_tone_byte(tone) {
                out.push(up(t));
            }
        }
        ('a' | 'e' | 'o', Mark::Circumflex) => {
            out.push(base_ch);
            out.push(up(match tone {
                Tone::None => 0xE2,
                Tone::Acute => 0xE1,
                Tone::Grave => 0xE0,
                Tone::Hook => 0xE5,
                Tone::Tilde => 0xE3,
                Tone::Dot => 0xE4,
            }));
        }
        ('a', Mark::Breve) => {
            out.push(base_ch);
            out.push(up(match tone {
                Tone::None => 0xEA,
                Tone::Acute => 0xE9,
                Tone::Grave => 0xE8,
                Tone::Hook => 0xFA,
                Tone::Tilde => 0xFC,
                Tone::Dot => 0xEB,
            }));
        }
        ('i', Mark::None) if tone != Tone::None => out.push(up(match tone {
            Tone::Acute => 0xED,
            Tone::Grave => 0xEC,
            Tone::Hook => 0xE6,
            Tone::Tilde => 0xF3,
            _ => 0xF2,
        })),
        ('y', Mark::None) if tone == Tone::Dot => out.push(up(0xEE)),
        _ => {
            out.push(base_ch);
            if crate::letter::is_vowel(base) {
                if let Some(t) = vni_tone_byte(tone) {
                    out.push(up(t));
                }
            }
        }
    }
}

// ----------------------------------------------------------------- VIQR ----

fn viqr_letter(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    let base_ch = if upper {
        base.to_ascii_uppercase()
    } else {
        base
    };
    if base == 'd' && mark == Mark::Stroke {
        out.push(base_ch);
        out.push(if upper { 'D' } else { 'd' });
        return;
    }
    out.push(base_ch);
    match mark {
        Mark::Circumflex => out.push('^'),
        Mark::Breve => out.push('('),
        Mark::Horn => out.push('+'),
        _ => {}
    }
    match tone {
        Tone::None => {}
        Tone::Acute => out.push('\''),
        Tone::Grave => out.push('`'),
        Tone::Hook => out.push('?'),
        Tone::Tilde => out.push('~'),
        Tone::Dot => out.push('.'),
    }
}

// ------------------------------------------------------ Unicode composite --

fn combining(tone: Tone) -> Option<char> {
    match tone {
        Tone::None => None,
        Tone::Grave => Some('\u{0300}'),
        Tone::Acute => Some('\u{0301}'),
        Tone::Tilde => Some('\u{0303}'),
        Tone::Hook => Some('\u{0309}'),
        Tone::Dot => Some('\u{0323}'),
    }
}

// ------------------------------------------------------------- encoding ----

/// Encodes one Unicode character into `cs`, appending to `out`.
pub fn encode_char(c: char, cs: Charset, out: &mut String) {
    if cs == Charset::Unicode {
        out.push(c);
        return;
    }
    let p = decompose(c);
    let is_viet = p.mark != Mark::None || p.tone != Tone::None;
    if !is_viet {
        out.push(c);
        return;
    }
    match cs {
        Charset::Unicode => out.push(c),
        Charset::UnicodeComposite => {
            out.push(compose_case(p.base, p.mark, Tone::None, p.upper));
            if let Some(m) = combining(p.tone) {
                out.push(m);
            }
        }
        Charset::Tcvn3 => tcvn3_letter(p.base, p.mark, p.tone, p.upper, out),
        Charset::VniWindows => vni_letter(p.base, p.mark, p.tone, p.upper, out),
        Charset::Viqr => viqr_letter(p.base, p.mark, p.tone, p.upper, out),
    }
}

/// Encodes Unicode text into `cs`.
pub fn encode(text: &str, cs: Charset) -> String {
    if cs == Charset::Unicode {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len() * 2);
    for c in text.chars() {
        encode_char(c, cs, &mut out);
    }
    out
}

/// Reverse table for one charset: encoded sequence → Unicode char.
struct Decoder {
    map: HashMap<String, char>,
    max_len: usize,
}

fn all_letters() -> impl Iterator<Item = char> {
    let mut v = Vec::with_capacity(160);
    for upper in [true, false] {
        for (b, m, _) in VOWEL_ROWS.iter() {
            for t in Tone::ALL {
                v.push(compose_case(*b, *m, t, upper));
            }
        }
        v.push(compose_case('d', Mark::Stroke, Tone::None, upper));
    }
    v.into_iter()
}

fn decoder(cs: Charset) -> &'static Decoder {
    static TABLES: OnceLock<Vec<Decoder>> = OnceLock::new();
    let tables = TABLES.get_or_init(|| {
        Charset::ALL
            .iter()
            .map(|&cs| {
                let mut map = HashMap::new();
                let mut max_len = 1;
                // Uppercase first, lowercase second: for TCVN3 the lowercase
                // reading wins where capitals share bytes with lowercase.
                for c in all_letters() {
                    let enc = encode(&c.to_string(), cs);
                    if enc.chars().count() == 1 && enc.starts_with(c) {
                        continue;
                    }
                    max_len = max_len.max(enc.chars().count());
                    map.insert(enc, c);
                }
                Decoder { map, max_len }
            })
            .collect()
    });
    &tables[cs as usize]
}

/// Decodes text in charset `cs` into Unicode (NFC).
pub fn decode(text: &str, cs: Charset) -> String {
    if cs == Charset::Unicode {
        return text.to_owned();
    }
    let d = decoder(cs);
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut key = String::with_capacity(8);
    while i < chars.len() {
        let mut matched = false;
        let max = d.max_len.min(chars.len() - i);
        for len in (1..=max).rev() {
            key.clear();
            key.extend(&chars[i..i + len]);
            if let Some(&c) = d.map.get(&key) {
                // VIQR: only treat "dd" as đ, and marks only after letters (already implied).
                out.push(c);
                i += len;
                matched = true;
                break;
            }
        }
        if !matched {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Converts text from one charset to another.
pub fn convert(text: &str, from: Charset, to: Charset) -> String {
    encode(&decode(text, from), to)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "Tiếng Việt có dấu: Đường, Ước mơ, KHÔNG, ĂN, quỷ, giữ, Ỵ ỵ ạ Ợ";

    #[test]
    fn roundtrip_every_charset() {
        let all: String = all_letters().collect();
        for cs in Charset::ALL {
            if cs == Charset::Tcvn3 {
                continue; // capitals with tones are not representable
            }
            assert_eq!(decode(&encode(&all, cs), cs), all, "{cs:?}");
            assert_eq!(decode(&encode(SAMPLE, cs), cs), SAMPLE, "{cs:?}");
        }
        let lower = SAMPLE.to_lowercase();
        assert_eq!(
            decode(&encode(&lower, Charset::Tcvn3), Charset::Tcvn3),
            lower
        );
    }

    #[test]
    fn known_values() {
        assert_eq!(encode("Việt", Charset::Viqr), "Vie^.t");
        assert_eq!(encode("đường", Charset::Viqr), "ddu+o+`ng");
        assert_eq!(encode("á", Charset::VniWindows), "a\u{F9}");
        assert_eq!(encode("ơ", Charset::VniWindows), "\u{F4}");
        assert_eq!(encode("ấ", Charset::Tcvn3), "\u{CA}");
        assert_eq!(encode("ệ", Charset::UnicodeComposite), "ê\u{0323}");
    }
}
