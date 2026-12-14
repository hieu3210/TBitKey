//! Every Vietnamese syllable in use (core/data/vietnamese.txt) must type back
//! in Telex the usual ways, with English detection on: tone at the end, tone
//! right after the vowels, capitalized. Only the few common English words
//! listed in `english.rs` ("test", "list") are allowed to win.

use tbitkey_core::letter::{decompose, Mark, Tone};
use tbitkey_core::{type_text, Config, InputMethod};

const SYLLABLES: &str = include_str!("../data/vietnamese.txt");

/// Telex keys for a syllable key ("viêt5" → "vieetj").
fn telex(letters: &str) -> String {
    let mut keys = String::new();
    let chars: Vec<char> = letters.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        let p = decompose(c);
        keys.push(p.base);
        // "oo" (boong, xoong): "ooo", as "oo" alone types ô.
        if c == 'o' && chars.get(i + 1) == Some(&'o') {
            keys.push('o');
        }
        match (p.base, p.mark) {
            (_, Mark::Circumflex) | ('d', Mark::Stroke) => keys.push(p.base),
            (_, Mark::Breve) | (_, Mark::Horn) => keys.push('w'),
            _ => {}
        }
    }
    keys
}

fn tone_key(t: char) -> Option<char> {
    match t {
        '1' => Some('f'),
        '2' => Some('r'),
        '3' => Some('x'),
        '4' => Some('s'),
        '5' => Some('j'),
        _ => None,
    }
}

/// The letters without tone and the tone of a typed word, as in the list.
fn key_of(word: &str) -> String {
    let mut out = String::new();
    let mut tone = Tone::None;
    for c in word.chars() {
        let p = decompose(c);
        if p.tone != Tone::None {
            tone = p.tone;
        }
        out.push(tbitkey_core::letter::compose_case(
            p.base,
            p.mark,
            Tone::None,
            false,
        ));
    }
    out.push(char::from(b'0' + tone as u8));
    out
}

#[test]
fn every_syllable_types_back_in_telex() {
    let cfg = Config {
        input_method: InputMethod::Telex,
        ..Config::default()
    };
    let mut failed = Vec::new();
    for line in SYLLABLES.lines() {
        let (letters, t) = line.split_at(line.len() - 1);
        let body = telex(letters);
        let mut variants = Vec::new();
        match tone_key(t.chars().next().unwrap()) {
            Some(k) => {
                variants.push(format!("{body}{k}"));
                // Tone right after the last vowel key ("tieesng").
                if let Some(p) = body.rfind(|c: char| "aeiouyw".contains(c)) {
                    let mut v = body.clone();
                    v.insert(p + 1, k);
                    variants.push(v);
                }
            }
            None => variants.push(body.clone()),
        }
        let cap = {
            let mut c = variants[0].chars();
            let first = c.next().unwrap().to_ascii_uppercase();
            format!("{first}{}", c.as_str())
        };
        variants.push(cap);
        for keys in variants {
            // Common English words that win ("test", "list"); entries of the
            // list that are no syllables (a stop final takes sắc or nặng).
            if tbitkey_core::english::is_english(&keys)
                || matches!(line, "gya5" | "palăng0" | "têt0")
            {
                continue;
            }
            let got = type_text(&format!("{keys} "), &cfg);
            let got = got.trim_end().to_lowercase();
            if key_of(&got) != line {
                failed.push(format!("{line}: {keys} → {got}"));
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} syllables:\n{}",
        failed.len(),
        failed.join("\n")
    );
}
