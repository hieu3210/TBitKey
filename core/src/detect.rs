//! English detection for Telex: what the keys of a word say about the
//! language, and which text a word goes back to when it is not Vietnamese.
//!
//! Telex keys are also English letters, so a word can be read both ways.
//! Three things decide:
//! - Vietnamese rules: the word must end as a real syllable ("boot" → bôt has
//!   a stop final with no sắc/nặng, so it is not Vietnamese).
//! - How it was typed: Vietnamese typists put marks right after their vowel and
//!   the tone after the vowels. A tone followed by more vowels ("horse" →
//!   hóe), a mark typed far from its vowel ("defend" → đền) or a tone key that
//!   comes back later ("basis" → bais) point to English.
//! - Word lists ([`crate::lexicon`]): a common English word typed in such a
//!   way, or one whose Vietnamese reading is no syllable in use ("down" → dơn),
//!   goes back to its keys.
//!
//! A key pressed twice to undo a mark ("ss", "ww", "aaa") is ambiguous: an
//! English double letter ("coffee", "sorry") or a correction ("dow" shows
//! "dơ", one more w gives "dow" and the user goes on to "download"). The word
//! lists choose between the keys as typed and the text as it showed.

use crate::input_method::{apply_key, InputMethod};
use crate::letter::{is_vowel, Mark, Tone};
use crate::lexicon::{is_english_acronym, is_english_name, is_english_prefix, is_english_word};
use crate::syllable::Syllable;

/// What the keys of one word show about how it was typed.
#[derive(Debug, Default)]
pub struct KeyFacts {
    /// The keys without the ones that undid a mark right after it was set
    /// ("dowwnload" → "download", "Tassk" → "Task"): the text the user saw.
    pub seen: String,
    /// A key undid the mark set by the key before it.
    pub adjacent_undo: bool,
    /// Such an undo was of a doubled letter or a w ("ooo", "ddd", "ww"),
    /// which English hardly ever types; tone keys ("ss", "ff") often are
    /// English double letters.
    pub undo_of_mark: bool,
    /// Keys no Vietnamese typist uses for the word: a tone key that comes
    /// back after other letters, a tone followed by more vowels, a mark typed
    /// away from its vowel.
    pub unusual: bool,
}

/// Replays the keys of a word and reports how it was typed.
pub fn key_facts(raw: &[char], method: InputMethod, brackets: bool, w_to_u: bool) -> KeyFacts {
    let mut facts = KeyFacts::default();
    let mut syl = Syllable::default();
    let mut drop = vec![false; raw.len()];
    let mut tone_at: Option<usize> = None;
    // A mark was set away from its vowel: undoing it is an English double
    // letter ("Diddy"), not a correction.
    let mut far_mark = false;
    for (i, &k) in raw.iter().enumerate() {
        let lower = k.to_ascii_lowercase();
        let (locks, tone, len) = (syl.locks, syl.tone, syl.chars.len());
        let marks: Vec<Mark> = syl.chars.iter().map(|c| c.mark).collect();
        // A vowel after the tone was set ("hors" + "e").
        if tone_at.is_some() && syl.tone != Tone::None && is_vowel(lower) {
            facts.unusual = true;
        }
        // "ww" with nothing before to mark: a typed W, not a correction.
        let lone_w = lower == 'w' && syl.chars.last().is_some_and(|c| c.from_w);
        apply_key(&mut syl, k, method, brackets, w_to_u);
        let prev_same = i > 0 && raw[i - 1].eq_ignore_ascii_case(&k);
        if syl.locks & !locks != 0 {
            if prev_same {
                // The key before set the mark: the pair shows one letter
                // ("ss" → s, "ww" → w, "aaa" → aa).
                facts.adjacent_undo = true;
                drop[i - 1] = true;
                if !matches!(lower, 's' | 'f' | 'r' | 'x' | 'j') && !lone_w && !far_mark {
                    facts.undo_of_mark = true;
                }
            } else {
                facts.unusual = true; // "basis": the s comes back
            }
            continue;
        }
        if syl.tone != tone && syl.tone != Tone::None {
            tone_at = Some(i);
        }
        // A mark put on a letter typed earlier, not right before the key
        // ("afa" → ầ, "defe…d" → đ…, "tuongw").
        let far = matches!(lower, 'a' | 'e' | 'o' | 'd' | 'w')
            && syl
                .chars
                .iter()
                .take(len)
                .zip(&marks)
                .any(|(c, &m)| c.mark != m && c.mark != Mark::None)
            && !prev_mark_partner(raw, i);
        if far {
            facts.unusual = true;
            far_mark = true;
        }
    }
    facts.seen = raw
        .iter()
        .zip(&drop)
        .filter(|(_, &d)| !d)
        .map(|(&c, _)| c)
        .collect();
    facts
}

/// Is the key before `i` the letter that key `i` marks in place ("aa", "dd",
/// "ow", "uw")?
fn prev_mark_partner(raw: &[char], i: usize) -> bool {
    if i == 0 {
        return false;
    }
    let (prev, key) = (raw[i - 1].to_ascii_lowercase(), raw[i].to_ascii_lowercase());
    match key {
        'w' => is_vowel(prev),
        _ => prev == key,
    }
}

/// The text a word goes back to at its end when it is not Vietnamese: the
/// keys as typed, or (after an undo) the text as it showed, whichever is
/// English.
pub fn restore_choice(raw: &str, facts: &KeyFacts) -> String {
    if !facts.adjacent_undo || facts.seen == raw {
        return raw.to_owned();
    }
    let known = |w: &str| is_english_word(w) || is_english_name(w);
    let (r, s) = (known(raw), known(&facts.seen));
    if r && !s {
        raw.to_owned()
    } else if s || (!r && facts.undo_of_mark) {
        facts.seen.clone()
    } else {
        raw.to_owned()
    }
}

/// The same choice while the word is still being typed: the keys as typed
/// while they can still become an English word ("coffe…"), otherwise the
/// text as it showed ("dowwn" → "down").
pub fn restore_choice_so_far(raw: &str, facts: &KeyFacts) -> String {
    if !facts.adjacent_undo || facts.seen == raw || is_english_prefix(raw) {
        return raw.to_owned();
    }
    facts.seen.clone()
}

/// Is `raw` an English word, a name typed with a capital ("Mary", not
/// "mary", which may be Vietnamese typed freely: mảy) or an acronym in
/// capitals ("NASA")?
pub fn is_english(raw: &str) -> bool {
    let capital = raw.starts_with(|c: char| c.is_ascii_uppercase());
    let all_caps = raw.len() > 1 && raw.bytes().all(|b| b.is_ascii_uppercase());
    is_english_word(raw)
        || (capital && is_english_name(raw))
        || (all_caps && is_english_acronym(raw))
}
