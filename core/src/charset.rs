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
    /// VISCII (RFC 1456)
    Viscii = 5,
    /// Windows-1258: base letters + combining tone bytes
    Cp1258 = 6,
}

impl Charset {
    /// In discriminant order (used to index decoder tables).
    pub const ALL: [Charset; 7] = [
        Charset::Unicode,
        Charset::UnicodeComposite,
        Charset::Tcvn3,
        Charset::VniWindows,
        Charset::Viqr,
        Charset::Viscii,
        Charset::Cp1258,
    ];

    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => Charset::UnicodeComposite,
            2 => Charset::Tcvn3,
            3 => Charset::VniWindows,
            4 => Charset::Viqr,
            5 => Charset::Viscii,
            6 => Charset::Cp1258,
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
            Charset::Viscii => "viscii",
            Charset::Cp1258 => "cp1258",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "unicode" | "utf8" | "utf-8" => Some(Charset::Unicode),
            "unicode-composite" | "composite" | "nfd" => Some(Charset::UnicodeComposite),
            "tcvn3" | "abc" => Some(Charset::Tcvn3),
            "vni" | "vni-windows" | "vniwin" => Some(Charset::VniWindows),
            "viqr" => Some(Charset::Viqr),
            "viscii" => Some(Charset::Viscii),
            "cp1258" | "windows-1258" => Some(Charset::Cp1258),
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

// --------------------------------------------------------------- VISCII ----

/// VISCII bytes, same row order as `VOWEL_ROWS` (checked against iconv).
const VISCII_LOWER: [[u8; 6]; 12] = [
    [0x61, 0xE0, 0xE4, 0xE3, 0xE1, 0xD5],
    [0xE5, 0xA2, 0xC6, 0xC7, 0xA1, 0xA3],
    [0xE2, 0xA5, 0xA6, 0xE7, 0xA4, 0xA7],
    [0x65, 0xE8, 0xEB, 0xA8, 0xE9, 0xA9],
    [0xEA, 0xAB, 0xAC, 0xAD, 0xAA, 0xAE],
    [0x69, 0xEC, 0xEF, 0xEE, 0xED, 0xB8],
    [0x6F, 0xF2, 0xF6, 0xF5, 0xF3, 0xF7],
    [0xF4, 0xB0, 0xB1, 0xB2, 0xAF, 0xB5],
    [0xBD, 0xB6, 0xB7, 0xDE, 0xBE, 0xFE],
    [0x75, 0xF9, 0xFC, 0xFB, 0xFA, 0xF8],
    [0xDF, 0xD7, 0xD8, 0xE6, 0xD1, 0xF1],
    [0x79, 0xCF, 0xD6, 0xDB, 0xFD, 0xDC],
];
const VISCII_UPPER: [[u8; 6]; 12] = [
    [0x41, 0xC0, 0xC4, 0xC3, 0xC1, 0x80],
    [0xC5, 0x82, 0x02, 0x05, 0x81, 0x83],
    [0xC2, 0x85, 0x86, 0x06, 0x84, 0x87],
    [0x45, 0xC8, 0xCB, 0x88, 0xC9, 0x89],
    [0xCA, 0x8B, 0x8C, 0x8D, 0x8A, 0x8E],
    [0x49, 0xCC, 0x9B, 0xCE, 0xCD, 0x98],
    [0x4F, 0xD2, 0x99, 0xA0, 0xD3, 0x9A],
    [0xD4, 0x90, 0x91, 0x92, 0x8F, 0x93],
    [0xB4, 0x96, 0x97, 0xB3, 0x95, 0x94],
    [0x55, 0xD9, 0x9C, 0x9D, 0xDA, 0x9E],
    [0xBF, 0xBB, 0xBC, 0xFF, 0xBA, 0xB9],
    [0x59, 0x9F, 0x14, 0x19, 0xDD, 0x1E],
];

fn viscii_letter(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    if base == 'd' && mark == Mark::Stroke {
        out.push(if upper { '\u{D0}' } else { '\u{F0}' });
        return;
    }
    match VOWEL_ROWS
        .iter()
        .position(|(b, m, _)| *b == base && *m == mark)
    {
        Some(row) => {
            let table = if upper { &VISCII_UPPER } else { &VISCII_LOWER };
            out.push(table[row][tone as usize] as char);
        }
        None => out.push(if upper {
            base.to_ascii_uppercase()
        } else {
            base
        }),
    }
}

// --------------------------------------------------------------- CP1258 ----

/// Windows-1258 byte of a letter without tone (â ă ê ô ơ ư đ and plain letters).
fn cp1258_base(base: char, mark: Mark, upper: bool) -> char {
    let lower = match (base, mark) {
        ('a', Mark::Circumflex) => 0xE2u8 as char,
        ('a', Mark::Breve) => 0xE3u8 as char,
        ('e', Mark::Circumflex) => 0xEAu8 as char,
        ('o', Mark::Circumflex) => 0xF4u8 as char,
        ('o', Mark::Horn) => 0xF5u8 as char,
        ('u', Mark::Horn) => 0xFDu8 as char,
        ('d', Mark::Stroke) => 0xF0u8 as char,
        (b, _) => b,
    };
    if !upper {
        lower
    } else if lower.is_ascii() {
        lower.to_ascii_uppercase()
    } else {
        ((lower as u8) - 0x20) as char
    }
}

fn cp1258_tone(tone: Tone) -> Option<char> {
    match tone {
        Tone::None => None,
        Tone::Grave => Some('\u{CC}'),
        Tone::Acute => Some('\u{EC}'),
        Tone::Tilde => Some('\u{DE}'),
        Tone::Hook => Some('\u{D2}'),
        Tone::Dot => Some('\u{F2}'),
    }
}

/// CP1258 uses a precomposed byte when the code page has one (à á è é í ó ù ú
/// and capitals, as Windows and iconv do); otherwise base + combining tone.
fn cp1258_letter(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    let pre = match (base, mark, tone) {
        ('a', Mark::None, Tone::Grave) => Some(0xE0u8),
        ('a', Mark::None, Tone::Acute) => Some(0xE1),
        ('e', Mark::None, Tone::Grave) => Some(0xE8),
        ('e', Mark::None, Tone::Acute) => Some(0xE9),
        ('i', Mark::None, Tone::Acute) => Some(0xED),
        ('o', Mark::None, Tone::Acute) => Some(0xF3),
        ('u', Mark::None, Tone::Grave) => Some(0xF9),
        ('u', Mark::None, Tone::Acute) => Some(0xFA),
        _ => None,
    };
    if let Some(b) = pre {
        out.push((if upper { b - 0x20 } else { b }) as char);
        return;
    }
    cp1258_decomposed(base, mark, tone, upper, out);
}

fn cp1258_decomposed(base: char, mark: Mark, tone: Tone, upper: bool, out: &mut String) {
    out.push(cp1258_base(base, mark, upper));
    if let Some(t) = cp1258_tone(tone) {
        out.push(t);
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
        Charset::Viscii => viscii_letter(p.base, p.mark, p.tone, p.upper, out),
        Charset::Cp1258 => cp1258_letter(p.base, p.mark, p.tone, p.upper, out),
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
                    if cs == Charset::Cp1258 {
                        // Also read the fully decomposed spelling (a + U+0301 byte …).
                        let p = decompose(c);
                        let mut alt = String::new();
                        cp1258_decomposed(p.base, p.mark, p.tone, p.upper, &mut alt);
                        max_len = max_len.max(alt.chars().count());
                        map.entry(alt).or_insert(c);
                    }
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

    /// Byte strings produced by `iconv -t VISCII` / `iconv -t CP1258` on macOS.
    #[test]
    fn matches_iconv() {
        const S: &str = "Tiếng Việt: Đường, Ước mơ, KHÔNG, ĂN, quỷ, giữ, Ỵ ỵ ạ Ợ ò ì ý Ừ À";
        let bytes =
            |enc: String| -> String { enc.chars().map(|c| format!("{:02x}", c as u32)).collect() };
        assert_eq!(bytes(encode(S, Charset::Viscii)), "5469aa6e67205669ae743a20d0dfb66e672c20bfbe63206dbd2c204b48d44e472c20c54e2c207175d62c206769e62c201e20dc20d5209420f220ec20fd20bb20c0");
        assert_eq!(bytes(encode(S, Charset::Cp1258)), "5469eaec6e67205669eaf2743a20d0fdf5cc6e672c20ddf5ec63206df52c204b48d44e472c20c34e2c20717579d22c206769fdde2c2059f22079f22061f220d5f2206fcc2069cc2079ec20ddcc20c0");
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
