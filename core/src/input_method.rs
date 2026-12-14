//! Typing methods: how a keystroke changes the syllable being typed.

use crate::letter::{Mark, Tone};
use crate::syllable::{lock, nucleus_fits, Syllable, VChar};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u32)]
pub enum InputMethod {
    #[default]
    Telex = 0,
    /// Telex without `w` → ư and without `[` `]`.
    SimpleTelex = 1,
    Vni = 2,
    Viqr = 3,
}

impl InputMethod {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => InputMethod::SimpleTelex,
            2 => InputMethod::Vni,
            3 => InputMethod::Viqr,
            _ => InputMethod::Telex,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            InputMethod::Telex => "telex",
            InputMethod::SimpleTelex => "simple-telex",
            InputMethod::Vni => "vni",
            InputMethod::Viqr => "viqr",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "telex" => Some(InputMethod::Telex),
            "simple-telex" | "simpletelex" | "telex-simple" => Some(InputMethod::SimpleTelex),
            "vni" => Some(InputMethod::Vni),
            "viqr" => Some(InputMethod::Viqr),
            _ => None,
        }
    }

    pub(crate) fn is_telex(self) -> bool {
        matches!(self, InputMethod::Telex | InputMethod::SimpleTelex)
    }

    /// Does `key` belong inside a word for this method (letters, digits and
    /// the method's own symbol keys)? `word_has_vowel` lets VIQR symbols act
    /// as punctuation when there is nothing to put a mark on.
    pub fn is_word_key(self, key: char, word_has_vowel: bool, brackets: bool) -> bool {
        if key.is_ascii_alphanumeric() {
            return true;
        }
        match self {
            InputMethod::Telex => brackets && matches!(key, '[' | ']' | '{' | '}'),
            InputMethod::Viqr => {
                word_has_vowel && matches!(key, '\'' | '`' | '?' | '~' | '.' | '^' | '(' | '+')
            }
            _ => false,
        }
    }
}

/// What a key means for a method.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Action {
    Tone(Tone),
    ClearTone,
    /// Circumflex on a specific vowel (Telex `aa`, `ee`, `oo`) or any of a/e/o (`None`).
    Circumflex(Option<char>),
    /// Telex `w`, VNI `7`, VIQR `+` (horn; Telex `w` also does breve on a).
    Horn {
        breve_too: bool,
    },
    Breve,
    Stroke,
    /// Telex `[` `]`: insert ơ / ư.
    Insert(char, Mark),
    Literal,
}

fn classify(method: InputMethod, key: char, brackets: bool) -> Action {
    let k = key.to_ascii_lowercase();
    match method {
        InputMethod::Telex | InputMethod::SimpleTelex => match k {
            's' => Action::Tone(Tone::Acute),
            'f' => Action::Tone(Tone::Grave),
            'r' => Action::Tone(Tone::Hook),
            'x' => Action::Tone(Tone::Tilde),
            'j' => Action::Tone(Tone::Dot),
            'z' => Action::ClearTone,
            'a' | 'e' | 'o' => Action::Circumflex(Some(k)),
            'w' => Action::Horn { breve_too: true },
            'd' => Action::Stroke,
            '[' | '{' if brackets && method == InputMethod::Telex => {
                Action::Insert('o', Mark::Horn)
            }
            ']' | '}' if brackets && method == InputMethod::Telex => {
                Action::Insert('u', Mark::Horn)
            }
            _ => Action::Literal,
        },
        InputMethod::Vni => match k {
            '1' => Action::Tone(Tone::Acute),
            '2' => Action::Tone(Tone::Grave),
            '3' => Action::Tone(Tone::Hook),
            '4' => Action::Tone(Tone::Tilde),
            '5' => Action::Tone(Tone::Dot),
            '0' => Action::ClearTone,
            '6' => Action::Circumflex(None),
            '7' => Action::Horn { breve_too: false },
            '8' => Action::Breve,
            '9' => Action::Stroke,
            _ => Action::Literal,
        },
        InputMethod::Viqr => match k {
            '\'' => Action::Tone(Tone::Acute),
            '`' => Action::Tone(Tone::Grave),
            '?' => Action::Tone(Tone::Hook),
            '~' => Action::Tone(Tone::Tilde),
            '.' => Action::Tone(Tone::Dot),
            '^' => Action::Circumflex(None),
            '(' => Action::Breve,
            '+' => Action::Horn { breve_too: false },
            'd' => Action::Stroke,
            _ => Action::Literal,
        },
    }
}

/// Applies one keystroke to the syllable.
/// `w_to_u`: Telex `w` with no vowel to mark types ư.
pub fn apply_key(syl: &mut Syllable, key: char, method: InputMethod, brackets: bool, w_to_u: bool) {
    let action = classify(method, key, brackets);
    let applied = match action {
        Action::Literal => false,
        Action::Tone(t) => apply_tone(syl, key, t),
        Action::ClearTone => {
            if syl.tone != Tone::None && syl.locks & lock::TONE == 0 {
                syl.tone = Tone::None;
                true
            } else {
                false
            }
        }
        // Telex doubles a letter for its mark (aa, ee, oo, dd), and may do so
        // after the final consonant ("tranaf" → trần). After letters that are
        // no Vietnamese final ("Downl…"), the word has moved on: the key is a
        // plain letter, also with English detection off.
        Action::Circumflex(_) | Action::Stroke
            if method.is_telex() && syl.has_final() && !syl.final_is_valid() =>
        {
            false
        }
        Action::Circumflex(which) => {
            let late = method.is_telex() && syl.has_final();
            let done = apply_mark(syl, key, Mark::Circumflex, which);
            syl.late_mark |= done && late;
            done
        }
        Action::Breve => apply_mark(syl, key, Mark::Breve, Some('a')),
        Action::Horn { breve_too } => apply_horn(syl, key, breve_too, method, w_to_u),
        Action::Stroke => {
            let late = method.is_telex() && syl.has_final();
            let done = apply_stroke(syl, key, method);
            syl.late_mark |= done && late;
            done
        }
        Action::Insert(base, mark) => {
            let upper = matches!(key, '{' | '}');
            syl.chars.push(VChar {
                base,
                mark,
                upper,
                from_w: false,
            });
            true
        }
    };
    if !applied {
        syl.chars.push(VChar::plain(key));
    }
    syl.normalize_uo();
}

fn apply_tone(syl: &mut Syllable, key: char, tone: Tone) -> bool {
    if syl.locks & lock::TONE != 0 || !syl.has_vowel() {
        return false;
    }
    if syl.tone == tone {
        // Same tone key twice: remove the tone and type the key itself.
        syl.tone = Tone::None;
        syl.locks |= lock::TONE;
        syl.chars.push(VChar::plain(key));
        return true;
    }
    syl.tone = tone;
    true
}

fn lock_bit(mark: Mark) -> u8 {
    match mark {
        Mark::Circumflex => lock::CIRCUMFLEX,
        Mark::Breve => lock::BREVE,
        Mark::Horn => lock::HORN,
        Mark::Stroke => lock::STROKE,
        Mark::None => 0,
    }
}

/// Circumflex / breve on the last matching vowel of the nucleus.
fn apply_mark(syl: &mut Syllable, key: char, mark: Mark, which: Option<char>) -> bool {
    if syl.locks & lock_bit(mark) != 0 {
        return false;
    }
    let s = syl.split();
    let fits = |b: char| match which {
        Some(w) => b == w,
        None => crate::letter::mark_fits(b, mark),
    };
    let Some(i) = (s.init_end..s.nuc_end)
        .rev()
        .find(|&i| fits(syl.chars[i].base))
    else {
        return false;
    };
    if syl.chars[i].mark == mark {
        // Undo: "aaa" → "aa", "a66" → "a6".
        syl.chars[i].mark = Mark::None;
        syl.locks |= lock_bit(mark);
        syl.chars.push(VChar::plain(key));
        return true;
    }
    syl.chars[i].mark = mark;
    // Only if the vowels still make sense ("ngoeo" keeps its last o literal).
    let s = syl.split();
    if !nucleus_fits(&syl.chars[s.init_end..s.nuc_end]) {
        syl.chars[i].mark = Mark::None;
        return false;
    }
    true
}

/// Horn (ơ ư, and ươ for "uo"); in Telex `w` also gives ă and a lone ư.
fn apply_horn(
    syl: &mut Syllable,
    key: char,
    breve_too: bool,
    method: InputMethod,
    w_to_u: bool,
) -> bool {
    if syl.locks & lock::HORN != 0 {
        return false;
    }
    let s = syl.split();
    let (a, b) = (s.init_end, s.nuc_end);

    // "uo" → "ươ" (and undo when both already have a horn).
    if let Some(i) = (a..b.saturating_sub(1))
        .rev()
        .find(|&i| syl.chars[i].base == 'u' && syl.chars[i + 1].base == 'o')
    {
        if syl.chars[i + 1].mark == Mark::Horn {
            syl.chars[i].mark = Mark::None;
            syl.chars[i + 1].mark = Mark::None;
            syl.locks |= lock::HORN;
            syl.chars.push(VChar::plain(key));
        } else {
            // Word-final "uo" → "uơ" (thuở); otherwise "ươ".
            // `normalize_uo` turns "uơ" into "ươ" once more letters follow.
            syl.chars[i + 1].mark = Mark::Horn;
            if i + 2 < syl.chars.len() {
                syl.chars[i].mark = Mark::Horn;
            }
        }
        return true;
    }

    let target = (a..b).rev().find(|&i| match syl.chars[i].base {
        'o' | 'u' => true,
        'a' => breve_too,
        _ => false,
    });
    if let Some(i) = target {
        let mark = if syl.chars[i].base == 'a' {
            Mark::Breve
        } else {
            Mark::Horn
        };
        if syl.chars[i].mark == mark {
            syl.chars[i].mark = Mark::None;
            syl.locks |= lock::HORN;
            if syl.chars[i].from_w {
                // "ww" → "w", in the case of the first w ("Ww" → "W").
                let upper = syl.chars[i].upper;
                syl.chars[i] = VChar::plain(key);
                syl.chars[i].upper = upper;
            } else {
                syl.chars.push(VChar::plain(key));
            }
        } else {
            syl.chars[i].mark = mark;
        }
        return true;
    }

    if method == InputMethod::Telex && w_to_u && !syl.has_vowel() {
        // A lone `w` types ư.
        let upper = key.is_ascii_uppercase();
        syl.chars.push(VChar {
            base: 'u',
            mark: Mark::Horn,
            upper,
            from_w: true,
        });
        return true;
    }
    false
}

fn apply_stroke(syl: &mut Syllable, key: char, method: InputMethod) -> bool {
    if syl.locks & lock::STROKE != 0 || syl.chars.is_empty() {
        return false;
    }
    // Telex/VIQR need the second `d`; first `d` is a literal.
    let doubled = method.is_telex() || method == InputMethod::Viqr;
    if doubled && !key.eq_ignore_ascii_case(&'d') {
        return false;
    }
    if !syl.has_vowel() {
        return stroke_in_abbreviation(syl, key, doubled);
    }
    if syl.chars[0].base != 'd' {
        return false;
    }
    if syl.chars[0].mark == Mark::Stroke {
        syl.chars[0].mark = Mark::None;
        syl.locks |= lock::STROKE;
        syl.chars.push(VChar::plain(key));
    } else {
        syl.chars[0].mark = Mark::Stroke;
    }
    true
}

/// Consonants only, as in an abbreviation (BĐCL, HĐND, ĐHQG, GDĐT): đ can be
/// any letter. Telex/VIQR mark the `d` just before the key; VNI's 9 marks the
/// last `d`. A third `d` in a row after other letters starts a new đ ("GDDDT"
/// → GDĐT, "DDTDDD" → ĐTDĐ); at the start of the word it is the usual undo
/// ("ddd" → "dd").
fn stroke_in_abbreviation(syl: &mut Syllable, key: char, doubled: bool) -> bool {
    let n = syl.chars.len();
    let i = if doubled {
        n - 1
    } else {
        match (0..n).rev().find(|&i| syl.chars[i].base == 'd') {
            Some(i) => i,
            None => return false,
        }
    };
    if syl.chars[i].base != 'd' {
        return false;
    }
    if syl.chars[i].mark != Mark::Stroke {
        syl.chars[i].mark = Mark::Stroke;
        return true;
    }
    let after_letters = doubled && i > 0 && syl.chars[i - 1].base != 'd';
    syl.chars[i].mark = Mark::None;
    if after_letters {
        // "GDĐ" + d: the đ was "d" + a new "đ".
        let mut d = VChar::plain(key);
        d.mark = Mark::Stroke;
        syl.chars.push(d);
    } else {
        syl.locks |= lock::STROKE;
        syl.chars.push(VChar::plain(key));
    }
    true
}
