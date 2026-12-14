# Word lists for English detection

Used by `core/src/lexicon.rs` (Telex, with English detection on). One entry per
line, sorted by bytes (`LC_ALL=C sort`), searched in place.

| File | Content | Source | License |
|---|---|---|---|
| `english.txt` | ~40,000 lowercase English words: SCOWL size 35 (American, British and common spellings), the word "i", and tech words (`download`, `github`, `zalo` …) | [SCOWL](http://wordlist.aspell.net/) 2020.12.07 | SCOWL license, see `LICENSE-SCOWL.txt` |
| `names.txt` | Lowercase English names and capitalized words (SCOWL size 50) that are not in `english.txt`; used only for words typed with a capital | SCOWL 2020.12.07 | SCOWL license |
| `acronyms.txt` | Lowercase acronyms of 3–6 letters (SCOWL size 50); used only for words typed in capitals | SCOWL 2020.12.07 | SCOWL license |
| `vietnamese.txt` | The 6,627 Vietnamese syllables in use, as the letters without tone mark followed by the tone number (0 none, 1 huyền, 2 hỏi, 3 ngã, 4 sắc, 5 nặng): `hoa1` = hoà | [hunspell-vi](https://github.com/1ec5/hunspell-vi) 2.2.0 by Ivan Garcia and Nguyễn Xuân Minh, based on the word list of Prof. Hồ Ngọc Đức | GPL-3.0 |

## Rebuilding

SCOWL: from `scowl-2020.12.07/final`, keep the lines of `english-words.N`,
`american-words.N` and `british-words.N` for N = 10, 20, 35 that match
`^[a-z]+$` (drop one-letter words except `i`), add the tech words, sort.
Names: lines matching `^[A-Z][a-z]+$` of the proper-name, upper and word
lists up to size 50, lowercased, minus `english.txt`. Acronyms: lines
matching `^[A-Z]{3,6}$` of the upper and abbreviation lists up to size 50,
lowercased.

hunspell-vi: each word of `vi_VN.dic`, NFD-decomposed; the tone mark (grave,
hook, tilde, acute, dot below) becomes the number, the rest is recomposed (NFC).

Check after a change: `cargo test -p tbitkey-core` (the lists must stay sorted,
and every syllable must still type back: `core/tests/syllables.rs`).
