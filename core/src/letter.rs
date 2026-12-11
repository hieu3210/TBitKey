//! Vietnamese letters: composing and decomposing a letter into
//! base + mark (mũ/móc/trăng/gạch) + tone (thanh).

/// Diacritic that changes the letter itself (â, ă, ơ, ư, đ …).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Mark {
    #[default]
    None,
    /// â ê ô
    Circumflex,
    /// ă
    Breve,
    /// ơ ư
    Horn,
    /// đ
    Stroke,
}

/// The six Vietnamese tones, in the order used by the tables below.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
#[repr(u8)]
pub enum Tone {
    #[default]
    None = 0,
    /// huyền  `
    Grave = 1,
    /// hỏi  ?
    Hook = 2,
    /// ngã  ~
    Tilde = 3,
    /// sắc  '
    Acute = 4,
    /// nặng  .
    Dot = 5,
}

impl Tone {
    pub const ALL: [Tone; 6] = [
        Tone::None,
        Tone::Grave,
        Tone::Hook,
        Tone::Tilde,
        Tone::Acute,
        Tone::Dot,
    ];
}

/// Every Vietnamese vowel (base, mark) with its six toned forms.
pub(crate) const VOWEL_ROWS: [(char, Mark, [char; 6]); 12] = [
    ('a', Mark::None, ['a', 'à', 'ả', 'ã', 'á', 'ạ']),
    ('a', Mark::Breve, ['ă', 'ằ', 'ẳ', 'ẵ', 'ắ', 'ặ']),
    ('a', Mark::Circumflex, ['â', 'ầ', 'ẩ', 'ẫ', 'ấ', 'ậ']),
    ('e', Mark::None, ['e', 'è', 'ẻ', 'ẽ', 'é', 'ẹ']),
    ('e', Mark::Circumflex, ['ê', 'ề', 'ể', 'ễ', 'ế', 'ệ']),
    ('i', Mark::None, ['i', 'ì', 'ỉ', 'ĩ', 'í', 'ị']),
    ('o', Mark::None, ['o', 'ò', 'ỏ', 'õ', 'ó', 'ọ']),
    ('o', Mark::Circumflex, ['ô', 'ồ', 'ổ', 'ỗ', 'ố', 'ộ']),
    ('o', Mark::Horn, ['ơ', 'ờ', 'ở', 'ỡ', 'ớ', 'ợ']),
    ('u', Mark::None, ['u', 'ù', 'ủ', 'ũ', 'ú', 'ụ']),
    ('u', Mark::Horn, ['ư', 'ừ', 'ử', 'ữ', 'ứ', 'ự']),
    ('y', Mark::None, ['y', 'ỳ', 'ỷ', 'ỹ', 'ý', 'ỵ']),
];

#[inline]
pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Returns true when `mark` can be put on `base`.
#[inline]
pub fn mark_fits(base: char, mark: Mark) -> bool {
    match mark {
        Mark::None => true,
        Mark::Circumflex => matches!(base, 'a' | 'e' | 'o'),
        Mark::Breve => base == 'a',
        Mark::Horn => matches!(base, 'o' | 'u'),
        Mark::Stroke => base == 'd',
    }
}

/// Composes a lowercase letter. Unknown combinations fall back gracefully.
pub fn compose(base: char, mark: Mark, tone: Tone) -> char {
    if base == 'd' {
        return if mark == Mark::Stroke { 'đ' } else { 'd' };
    }
    for (b, m, row) in VOWEL_ROWS.iter() {
        if *b == base && *m == mark {
            return row[tone as usize];
        }
    }
    if mark != Mark::None {
        return compose(base, Mark::None, tone);
    }
    base
}

/// Composes a letter with the given case.
pub fn compose_case(base: char, mark: Mark, tone: Tone, upper: bool) -> char {
    let c = compose(base, mark, tone);
    if upper {
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}

/// A letter split into its parts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Parts {
    pub base: char,
    pub mark: Mark,
    pub tone: Tone,
    pub upper: bool,
}

/// Splits a (possibly Vietnamese) character into base, mark, tone and case.
/// Non-letters are returned as-is with no mark or tone.
pub fn decompose(c: char) -> Parts {
    let lower = c.to_lowercase().next().unwrap_or(c);
    let upper = lower != c;
    if lower == 'đ' {
        return Parts {
            base: 'd',
            mark: Mark::Stroke,
            tone: Tone::None,
            upper,
        };
    }
    if !lower.is_ascii() {
        for (b, m, row) in VOWEL_ROWS.iter() {
            if let Some(i) = row.iter().position(|&x| x == lower) {
                return Parts {
                    base: *b,
                    mark: *m,
                    tone: Tone::ALL[i],
                    upper,
                };
            }
        }
    }
    Parts {
        base: lower,
        mark: Mark::None,
        tone: Tone::None,
        upper,
    }
}

/// True if `c` is one of the 134 Vietnamese letters with a diacritic.
pub fn is_vietnamese_special(c: char) -> bool {
    let p = decompose(c);
    p.mark != Mark::None || p.tone != Tone::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_letters() {
        for (b, m, row) in VOWEL_ROWS.iter() {
            for (i, &c) in row.iter().enumerate() {
                let p = decompose(c);
                assert_eq!(
                    (p.base, p.mark, p.tone as usize, p.upper),
                    (*b, *m, i, false)
                );
                let up = c.to_uppercase().next().unwrap();
                assert_eq!(compose_case(*b, *m, Tone::ALL[i], true), up);
                assert!(decompose(up).upper);
            }
        }
        assert_eq!(compose('d', Mark::Stroke, Tone::None), 'đ');
        assert_eq!(decompose('Đ').mark, Mark::Stroke);
    }
}
