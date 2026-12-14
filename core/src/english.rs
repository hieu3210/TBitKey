//! Common English words that Telex would otherwise turn into Vietnamese
//! syllables ("test" → "tét", "class" → "clas", "was" → "ứa"). At the end of
//! such a word the keys are restored as typed, whatever else says (the word
//! lists in [`crate::lexicon`] decide the rest, see [`crate::detect`]).
//!
//! Only words whose keys are an unusual way to type a Vietnamese word are
//! listed: the tone key sits mid-word (te**s**t), a letter is doubled
//! (cla**ss**, **d**i**d**), or the word starts with w. Sequences that Vietnamese typists
//! really use ("as" → á, "cars" → cá, "thus" → thú) are left out on purpose.

/// Sorted, lowercase.
const WORDS: &[&str] = &[
    "access", "across", "address", "array", "arrays", "assess", "assist", "best", "bias", "bliss",
    "boost", "boss", "brass", "buffer", "burst", "cast", "chess", "chest", "class", "coast",
    "coffee", "confess", "cost", "costs", "cross", "dad", "ddr", "did", "discuss", "door", "dress",
    "dust", "effort", "express", "fist", "gas", "germ", "ghost", "glass", "grass", "guess", "harm",
    "host", "hosts", "impress", "issue", "issues", "kiss", "last", "less", "list", "lists",
    "loser", "loss", "lost", "mass", "mess", "miss", "mist", "more", "moss", "most", "must",
    "nest", "norm", "offer", "office", "pass", "passport", "past", "perm", "poor", "poser",
    "possess", "post", "posts", "press", "process", "progress", "quest", "queue", "queues", "rest",
    "roast", "staff", "stress", "stuff", "success", "suffix", "term", "terms", "test", "tests",
    "toast", "toss", "traffic", "trust", "unless", "vast", "virus", "wars", "was", "wax", "west",
    "worm", "worst",
];

/// Is `raw` (the keys of a word, any case) one of the listed English words?
pub fn is_english(raw: &str) -> bool {
    if raw.len() > 12 || !raw.bytes().all(|b| b.is_ascii_alphabetic()) {
        return false;
    }
    let lower = raw.to_ascii_lowercase();
    WORDS.binary_search(&lower.as_str()).is_ok()
}

/// Common English words whose Vietnamese reading is rare as a word of its
/// own: after an English word they are English too ("Download this file",
/// "What is it"). Words whose reading is common Vietnamese (ít, sẽ, có, tô,
/// ơn, cả, tên …) are never listed.
const CONTEXT_WORDS: &[&str] = &[
    "air", "boom", "burn", "burns", "has", "her", "his", "how", "if", "is", "nor", "now", "of",
    "see", "seen", "this", "turn", "turns", "us", "won",
];

/// Is `raw` (the keys of a word, any case) one of [`CONTEXT_WORDS`]?
pub fn is_context_word(raw: &str) -> bool {
    raw.len() <= 6
        && CONTEXT_WORDS
            .binary_search(&raw.to_ascii_lowercase().as_str())
            .is_ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn sorted_and_lowercase() {
        assert!(super::WORDS.windows(2).all(|w| w[0] < w[1]));
        assert!(super::CONTEXT_WORDS.windows(2).all(|w| w[0] < w[1]));
        assert!(super::WORDS
            .iter()
            .all(|w| w.bytes().all(|b| b.is_ascii_lowercase())));
        assert!(super::is_english("Test") && super::is_english("CLASS"));
        assert!(!super::is_english("as") && !super::is_english("tets"));
    }
}
