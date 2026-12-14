//! The typing engine. Platform layers feed it keystrokes and apply what it
//! returns: either let the key through, or delete `backspaces` characters and
//! type `text` instead.
//!
//! Design: the engine keeps the raw keys of the current word and re-renders
//! the whole word on every key. That makes free tone placement, undo
//! (`ss`, `aaa`, `ww`) and English restore simple and always consistent.

use crate::charset::{encode, Charset};
use crate::detect::{self, key_facts, restore_choice, restore_choice_so_far};
use crate::emoji::EmojiTable;
use crate::input_method::{apply_key, InputMethod};
use crate::letter::decompose;
use crate::letter::{Mark, Tone};
use crate::lexicon::{is_english_prefix, is_vietnamese_syllable};
use crate::macros::MacroTable;
use crate::syllable::Syllable;

/// Longest word the engine treats as Vietnamese; longer words are left as typed.
const MAX_WORD: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub input_method: InputMethod,
    pub charset: Charset,
    /// New tone placement: hoà, thuỷ, khoẻ (instead of hòa, thủy, khỏe).
    pub modern_tone: bool,
    /// Leave words that cannot be Vietnamese as typed (English restore).
    pub spell_check: bool,
    /// Telex `[` → ơ, `]` → ư.
    pub telex_brackets: bool,
    pub macro_enabled: bool,
    /// Typing an emoji code (`:)`, `:huhu:`) then Space inserts the emoji.
    pub emoji_enabled: bool,
    /// Telex: a `w` with no vowel to mark types ư ("w" → "ư", "tw" → "tư").
    /// Off: only `uw`, `ow`, `aw` mark vowels, so W stays W (games, WASD).
    pub w_to_u: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            input_method: InputMethod::Telex,
            charset: Charset::Unicode,
            modern_tone: false,
            spell_check: true,
            telex_brackets: false,
            macro_enabled: false,
            emoji_enabled: false,
            w_to_u: true,
        }
    }
}

/// What the platform must do with a keystroke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Output {
    /// Let the key reach the app unchanged.
    PassThrough,
    /// Swallow the key; send `backspaces` × Backspace, then type `text`.
    Replace { backspaces: usize, text: String },
}

#[derive(Debug, Default)]
pub struct Engine {
    pub config: Config,
    pub macros: MacroTable,
    pub emoji: EmojiTable,
    enabled: bool,
    raw: Vec<char>,
    /// Unicode form of what is on screen for the current word.
    logical: String,
    /// What was actually sent (in the output charset).
    shown: String,
    /// (raw length, logical text) after each key: used for backspace.
    history: Vec<(usize, String)>,
    syl: Syllable,
    /// Keys typed since the last whitespace, and how many characters they put
    /// on screen: an emoji code is matched against the keys and replaces the
    /// characters (which may differ, e.g. Telex shows ":fỉe" for ":fire").
    typed: String,
    screen_len: usize,
    /// More was typed than any code is long: no emoji until the next space.
    typed_overflow: bool,
    /// The last word was English: the next ambiguous one may be too.
    english_context: bool,
    /// No word yet since the start, a reset or the end of a sentence.
    sentence_start: bool,
    /// Ambiguous words at the start of a sentence that stayed Vietnamese
    /// ("This" → Thí, "is" → í): English again if an English word follows.
    pending: Vec<Pending>,
}

/// A word that may still turn out English: its keys, what is on screen for
/// it, and the whitespace typed after it.
#[derive(Clone, Debug, Default)]
struct Pending {
    raw: String,
    shown: String,
    space: char,
}

/// Most ambiguous words looked back on ("This is a …").
const MAX_PENDING: usize = 3;

/// Longest emoji code tracked (in keys).
const MAX_CODE: usize = 24;

impl Engine {
    pub fn new(config: Config) -> Self {
        Engine {
            config,
            enabled: true,
            sentence_start: true,
            ..Default::default()
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        self.reset();
    }

    pub fn toggle(&mut self) -> bool {
        self.set_enabled(!self.enabled);
        self.enabled
    }

    /// Forget the current word (call on mouse click, arrow keys, focus change,
    /// shortcuts with Cmd/Ctrl/Alt …).
    pub fn reset(&mut self) {
        self.end_word();
        self.clear_typed();
        self.english_context = false;
        self.sentence_start = true;
        self.pending.clear();
    }

    /// The word ended (punctuation, space): keep what was typed for emoji codes.
    fn end_word(&mut self) {
        self.raw.clear();
        self.logical.clear();
        self.shown.clear();
        self.history.clear();
    }

    fn clear_typed(&mut self) {
        self.typed.clear();
        self.screen_len = 0;
        self.typed_overflow = false;
    }

    /// Record a key and what it did on screen (for emoji codes).
    fn track(&mut self, key: Option<char>, out: &Output) {
        match key {
            Some(k) => {
                if self.typed.chars().count() >= MAX_CODE {
                    self.typed_overflow = true;
                } else {
                    self.typed.push(k);
                }
            }
            None => {
                self.typed.pop();
            }
        }
        self.screen_len = match out {
            Output::PassThrough if key.is_some() => self.screen_len + 1,
            Output::PassThrough => self.screen_len.saturating_sub(1),
            Output::Replace { backspaces, text } => {
                self.screen_len.saturating_sub(*backspaces) + text.chars().count()
            }
        };
    }

    /// Space after an emoji code: replace the code with the emoji.
    fn emoji_for_typed(&self, key: char) -> Option<Output> {
        if !self.config.emoji_enabled || self.typed_overflow || self.typed.is_empty() {
            return None;
        }
        let emoji = self.emoji.get(&self.typed)?;
        let mut text = emoji.to_owned();
        text.push(key);
        Some(Output::Replace {
            backspaces: self.screen_len,
            text,
        })
    }

    /// The current word as Unicode text.
    pub fn current_word(&self) -> &str {
        &self.logical
    }

    /// Handles a typed character.
    pub fn process_char(&mut self, key: char) -> Output {
        if !self.enabled {
            return Output::PassThrough;
        }
        if key.is_whitespace() {
            let out = match self.emoji_for_typed(key) {
                Some(out) => {
                    self.pending.clear();
                    self.english_context = false;
                    out
                }
                None => self.word_break(key),
            };
            self.end_word();
            self.clear_typed();
            return out;
        }
        let out = self.process_word_char(key);
        self.track(Some(key), &out);
        out
    }

    fn process_word_char(&mut self, key: char) -> Output {
        let has_vowel = self
            .logical
            .chars()
            .any(|c| crate::letter::is_vowel(decompose(c).base));
        if self
            .config
            .input_method
            .is_word_key(key, has_vowel, self.config.telex_brackets)
        {
            self.raw.push(key);
            let logical = self.render_raw();
            self.history.push((self.raw.len(), logical.clone()));
            self.show(logical, Some(key))
        } else {
            let out = self.word_break(key);
            self.end_word();
            out
        }
    }

    /// Handles Backspace.
    pub fn process_backspace(&mut self) -> Output {
        if !self.enabled {
            self.reset();
            return Output::PassThrough;
        }
        let out = self.backspace_in_word();
        self.track(None, &out);
        out
    }

    fn backspace_in_word(&mut self) -> Output {
        if self.logical.is_empty() {
            self.pending.clear();
            self.end_word();
            return Output::PassThrough;
        }
        let mut target = self.logical.clone();
        target.pop();
        if target.is_empty() {
            let out = self.diff_to("");
            self.end_word();
            return out;
        }
        // Prefer an earlier state that showed exactly `target`.
        self.history.pop();
        while let Some((len, text)) = self.history.last() {
            if *text == target {
                self.raw.truncate(*len);
                return self.show(target, None);
            }
            self.history.pop();
        }
        // Otherwise rebuild raw keys that type `target`.
        self.raw = to_raw(&target, self.config.input_method);
        let rendered = self.render_raw();
        let logical = if strip_tones(&rendered) == strip_tones(&target) {
            // Same letters; the tone may move to its proper place (hoàn → hòa).
            rendered
        } else {
            self.raw = target.chars().collect();
            target
        };
        self.history.push((self.raw.len(), logical.clone()));
        self.show(logical, None)
    }

    fn word_break(&mut self, key: char) -> Output {
        if self.logical.is_empty() {
            // Another space or a punctuation mark: nothing to look back on.
            self.pending.clear();
            if matches!(key, '.' | '!' | '?' | '\n' | '\r') {
                self.sentence_start = true;
                self.english_context = false;
            }
            return Output::PassThrough;
        }
        let raw: String = self.raw.iter().collect();
        if self.config.macro_enabled {
            let exp = self
                .macros
                .expand(&self.logical)
                .or_else(|| self.macros.expand(&raw));
            if let Some(e) = exp {
                self.pending.clear();
                self.sentence_start = false;
                let mut text = encode(&e, self.config.charset);
                text.push(key);
                return Output::Replace {
                    backspaces: self.shown.chars().count(),
                    text,
                };
            }
        }
        let restored = if self.config.spell_check && self.logical != raw {
            self.english_restore(&raw)
        } else {
            None
        };
        let text = restored.clone().unwrap_or_else(|| self.logical.clone());
        let english = self.config.spell_check
            && self.config.input_method.is_telex()
            && (raw == "I"
                || (detect::is_english(&text)
                    && (restored.is_some()
                        || !self.syl.is_complete()
                        || !is_vietnamese_syllable(&self.syl))));
        let charset = self.config.charset;
        let mut out = match &restored {
            Some(t) if *t != self.logical => {
                let mut t = encode(t, charset);
                t.push(key);
                Output::Replace {
                    backspaces: self.shown.chars().count(),
                    text: t,
                }
            }
            _ => Output::PassThrough,
        };
        if !key.is_whitespace() {
            self.pending.clear();
        } else if english && !self.pending.is_empty() {
            // "Thí í a test": the sentence is English after all.
            let mut backspaces = self.shown.chars().count();
            let mut t = String::new();
            for p in self.pending.drain(..) {
                backspaces += p.shown.chars().count() + 1;
                t.push_str(&encode(&p.raw, charset));
                t.push(p.space);
            }
            t.push_str(&encode(&text, charset));
            t.push(key);
            out = Output::Replace {
                backspaces,
                text: t,
            };
        } else if !english && self.may_be_english_later(&raw, restored.is_some()) {
            self.pending.push(Pending {
                raw,
                shown: self.shown.clone(),
                space: key,
            });
        } else {
            self.pending.clear();
        }
        self.english_context = english;
        self.sentence_start = matches!(key, '.' | '!' | '?' | '\n' | '\r')
            || (self.sentence_start && !self.pending.is_empty());
        out
    }

    /// Can this word, which stayed Vietnamese, still turn out English when
    /// an English word follows? Only at the start of a sentence: a word that
    /// reads rare in Vietnamese ("This" → Thí, "Is" → Í), or a one-letter
    /// word between such words ("a").
    fn may_be_english_later(&self, raw: &str, restored: bool) -> bool {
        if !self.config.spell_check
            || !self.config.input_method.is_telex()
            || restored
            || self.pending.len() >= MAX_PENDING
            || !(self.sentence_start || !self.pending.is_empty())
        {
            return false;
        }
        let context_word = self.logical != raw && crate::english::is_context_word(raw);
        let one_letter =
            !self.pending.is_empty() && self.logical == raw && raw.chars().count() == 1;
        context_word || one_letter
    }

    /// The text a changed word goes back to at its end, if it is not to stay
    /// Vietnamese. A word goes back to its keys when it did not end as a
    /// Vietnamese syllable ("user" briefly shows "ủe"; at the space it is
    /// "user"). In Telex also when it is English by its keys or by the word
    /// lists; see [`crate::detect`].
    fn english_restore(&self, raw: &str) -> Option<String> {
        if self.raw.len() > MAX_WORD {
            return None;
        }
        // An abbreviation with đ (ĐHQG, BĐCL) stays.
        let abbreviation = self.syl.is_abbreviation() && self.syl.has_stroke();
        let complete = self.syl.is_complete();
        if !self.config.input_method.is_telex() {
            let not_vietnamese = self.syl.locks == 0 && !abbreviation && !complete;
            return not_vietnamese.then(|| raw.to_owned());
        }
        // Common English words that Telex would turn into Vietnamese ones
        // ("test" → tét, "class", "was").
        if crate::english::is_english(raw) {
            return Some(raw.to_owned());
        }
        if abbreviation {
            return None;
        }
        let cfg = &self.config;
        let facts = key_facts(&self.raw, cfg.input_method, cfg.telex_brackets, cfg.w_to_u);
        let back = || {
            let text = restore_choice(raw, &facts);
            if text != raw || detect::is_english(raw) {
                return text;
            }
            // Keys pressed three times in a row ("Faceboook" → "Facebook").
            collapse_repeats(&self.raw)
        };
        if !complete {
            return Some(back());
        }
        // A mark doubled in after a stop final but no sắc/nặng: "photo" →
        // phôt, "data" → dât are English ("tranaf" → trần stays).
        if self.syl.late_mark && !self.syl.stop_final_has_tone() {
            return Some(back());
        }
        // A Vietnamese spelling that is an English word: English when the
        // syllable is not in use ("down" → dơn) or the keys are no way to
        // type it ("horse" → hóe, "basis" → bais).
        if detect::is_english(raw) && (facts.unusual || !is_vietnamese_syllable(&self.syl)) {
            return Some(raw.to_owned());
        }
        // After an English word, an English word whose Vietnamese reading
        // is rare on its own ("Download this", "What is it").
        if self.english_context && crate::english::is_context_word(raw) {
            return Some(raw.to_owned());
        }
        None
    }

    /// The keys of the word as text, for a word shown as typed while typing.
    fn restore_text(&self) -> String {
        let raw: String = self.raw.iter().collect();
        if !self.config.input_method.is_telex() {
            return raw;
        }
        let collapsed = collapse_repeats(&self.raw);
        if collapsed != raw && is_english_prefix(&raw) {
            return raw;
        }
        collapsed
    }

    /// A doubled key undid a mark and more letters followed ("daddy": dd →
    /// đ, ddd → dd, then "dy"; "coffee"): the keys were meant as typed.
    /// An undo on the last key ("buss" → "bus") is kept.
    fn undo_then_more(&self) -> bool {
        self.config.input_method.is_telex()
            && self.raw.len() <= MAX_WORD
            && self.syl.locks != 0
            && !self.syl.is_complete()
            && self.locks_before_last_key() != 0
    }

    /// Undo locks of the word without its last key.
    fn locks_before_last_key(&self) -> u8 {
        let cfg = &self.config;
        let mut syl = Syllable::default();
        for &k in &self.raw[..self.raw.len().saturating_sub(1)] {
            apply_key(
                &mut syl,
                k,
                cfg.input_method,
                cfg.telex_brackets,
                cfg.w_to_u,
            );
        }
        syl.locks
    }

    /// Renders the raw keys of the current word.
    fn render_raw(&mut self) -> String {
        if self.raw.len() > MAX_WORD {
            return self.restore_text();
        }
        let cfg = &self.config;
        self.syl.clear();
        for &k in &self.raw {
            apply_key(
                &mut self.syl,
                k,
                cfg.input_method,
                cfg.telex_brackets,
                cfg.w_to_u,
            );
            // After an explicit undo (ss, aaa, a11 …) the user wants literal
            // text, so the word is no longer checked.
            if cfg.spell_check
                && self.syl.locks == 0
                && !self.syl.is_abbreviation()
                && !self.syl.is_plausible()
            {
                return self.restore_text();
            }
        }
        // Letters after an undo: show the word as it will end, so "coffee"
        // and "Mississippi" never lose a letter on screen.
        if cfg.spell_check && self.undo_then_more() {
            let raw: String = self.raw.iter().collect();
            let facts = key_facts(&self.raw, cfg.input_method, cfg.telex_brackets, cfg.w_to_u);
            return restore_choice_so_far(&raw, &facts);
        }
        let mut s = String::with_capacity(self.raw.len() * 3);
        self.syl.render_into(cfg.modern_tone, &mut s);
        s
    }

    fn show(&mut self, logical: String, key: Option<char>) -> Output {
        let encoded = encode(&logical, self.config.charset);
        let out = diff(&self.shown, &encoded);
        self.logical = logical;
        self.shown = encoded;
        passthrough_if_plain(out, key)
    }

    fn diff_to(&mut self, target: &str) -> Output {
        let encoded = encode(target, self.config.charset);
        let out = diff(&self.shown, &encoded);
        passthrough_if_plain(out, None)
    }
}

/// When the edit is exactly what the key would do on its own (type the key,
/// or delete one character for Backspace), let the app handle the key.
fn passthrough_if_plain(out: Output, key: Option<char>) -> Output {
    match (&out, key) {
        (
            Output::Replace {
                backspaces: 0,
                text,
            },
            Some(k),
        ) if text.chars().count() == 1 && text.starts_with(k) => Output::PassThrough,
        (
            Output::Replace {
                backspaces: 1,
                text,
            },
            None,
        ) if text.is_empty() => Output::PassThrough,
        _ => out,
    }
}

/// Edit that turns `old` into `new`: delete the differing tail, type the new tail.
fn diff(old: &str, new: &str) -> Output {
    let common = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let backspaces = old.chars().count() - common;
    let text: String = new.chars().skip(common).collect();
    Output::Replace { backspaces, text }
}

/// Telex keys as text, the way repeated keys read on screen. A key pressed
/// three times in a row where a pair would set a mark is an undo: the word
/// keeps two ("Gooogle" → "Google", "Faceboook" → "Facebook", "bosss" →
/// "boss"). Tone keys and `w` only count after a vowel ("Grrr", "www" and
/// "WWDC" stay as typed), `d` only in a word that starts with d (đ).
fn collapse_repeats(raw: &[char]) -> String {
    let lower = |c: char| c.to_ascii_lowercase();
    let starts_with_d = raw.first().is_some_and(|&c| lower(c) == 'd');
    let mut out = String::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let k = lower(raw[i]);
        let run = raw[i..].iter().take_while(|&&c| lower(c) == k).count();
        let after_vowel = raw[..i].iter().any(|&c| crate::letter::is_vowel(lower(c)));
        let prev_is_vowel = i > 0 && crate::letter::is_vowel(lower(raw[i - 1]));
        let undo = match k {
            'a' | 'e' | 'o' => run >= 3,
            'w' => run >= 3 && after_vowel,
            'd' => run >= 3 && starts_with_d,
            's' | 'f' | 'r' | 'x' | 'j' => run >= 3 && prev_is_vowel,
            _ => false,
        };
        for (j, &c) in raw[i..i + run].iter().enumerate() {
            // Leave out the key that undid the mark (the third).
            if !(undo && j == 2) {
                out.push(c);
            }
        }
        i += run;
    }
    out
}

fn strip_tones(s: &str) -> String {
    s.chars()
        .map(|c| {
            let p = decompose(c);
            crate::letter::compose_case(p.base, p.mark, Tone::None, p.upper)
        })
        .collect()
}

/// Keys that type `word` with `method` (used to rebuild state on backspace).
pub fn to_raw(word: &str, method: InputMethod) -> Vec<char> {
    let mut keys = Vec::with_capacity(word.len() * 2);
    let mut tone = Tone::None;
    let telex = matches!(method, InputMethod::Telex | InputMethod::SimpleTelex);
    let mut prev: Option<crate::letter::Parts> = None;
    for c in word.chars() {
        let p = decompose(c);
        let base = if p.upper {
            p.base.to_ascii_uppercase()
        } else {
            p.base
        };
        keys.push(base);
        // Telex: a plain "oo"/"aa"/"ee" is typed as "ooo" (the third key undoes ô).
        if telex
            && p.mark == Mark::None
            && matches!(p.base, 'a' | 'e' | 'o')
            && prev.is_some_and(|q| q.base == p.base && q.mark == Mark::None)
        {
            keys.push(base);
        }
        prev = Some(p);
        let m = match (method, p.mark) {
            (_, Mark::None) => None,
            (InputMethod::Vni, Mark::Circumflex) => Some('6'),
            (InputMethod::Vni, Mark::Horn) => Some('7'),
            (InputMethod::Vni, Mark::Breve) => Some('8'),
            (InputMethod::Vni, Mark::Stroke) => Some('9'),
            (InputMethod::Viqr, Mark::Circumflex) => Some('^'),
            (InputMethod::Viqr, Mark::Horn) => Some('+'),
            (InputMethod::Viqr, Mark::Breve) => Some('('),
            (InputMethod::Viqr, Mark::Stroke) => Some('d'),
            (_, Mark::Circumflex) | (_, Mark::Stroke) => Some(p.base),
            (_, Mark::Horn) | (_, Mark::Breve) => Some('w'),
        };
        if let Some(m) = m {
            keys.push(m);
        }
        if p.tone != Tone::None {
            tone = p.tone;
        }
    }
    if tone != Tone::None {
        keys.push(match (method, tone) {
            (InputMethod::Vni, Tone::Acute) => '1',
            (InputMethod::Vni, Tone::Grave) => '2',
            (InputMethod::Vni, Tone::Hook) => '3',
            (InputMethod::Vni, Tone::Tilde) => '4',
            (InputMethod::Vni, _) => '5',
            (InputMethod::Viqr, Tone::Acute) => '\'',
            (InputMethod::Viqr, Tone::Grave) => '`',
            (InputMethod::Viqr, Tone::Hook) => '?',
            (InputMethod::Viqr, Tone::Tilde) => '~',
            (InputMethod::Viqr, _) => '.',
            (_, Tone::Acute) => 's',
            (_, Tone::Grave) => 'f',
            (_, Tone::Hook) => 'r',
            (_, Tone::Tilde) => 'x',
            _ => 'j',
        });
    }
    keys
}

/// Types `input` through a fresh engine and returns the resulting text.
/// Handy for tests, the CLI and the "Gõ thử" (try it) box in the UI.
pub fn type_text(input: &str, config: &Config) -> String {
    let mut e = Engine::new(config.clone());
    let mut screen: Vec<char> = Vec::new();
    for ch in input.chars() {
        let out = if ch == '\u{8}' {
            e.process_backspace()
        } else {
            e.process_char(ch)
        };
        match out {
            Output::PassThrough => {
                if ch == '\u{8}' {
                    screen.pop();
                } else {
                    screen.push(ch);
                }
            }
            Output::Replace { backspaces, text } => {
                let n = screen.len().saturating_sub(backspaces);
                screen.truncate(n);
                screen.extend(text.chars());
            }
        }
    }
    screen.into_iter().collect()
}
