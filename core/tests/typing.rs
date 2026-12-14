//! End-to-end typing tests: keystrokes in, screen text out.

use tbitkey_core::{type_text, Charset, Config, InputMethod};

fn cfg(method: InputMethod) -> Config {
    Config {
        input_method: method,
        ..Config::default()
    }
}

fn check(method: InputMethod, cases: &[(&str, &str)]) {
    let c = cfg(method);
    let mut failed = Vec::new();
    for (keys, want) in cases {
        let got = type_text(keys, &c);
        if got != *want {
            failed.push(format!("{keys:?} → {got:?}, want {want:?}"));
        }
    }
    assert!(failed.is_empty(), "{:?}:\n{}", method, failed.join("\n"));
}

#[test]
fn telex_basic() {
    check(
        InputMethod::Telex,
        &[
            ("Vieetj Nam", "Việt Nam"),
            ("tieengs Vieetj", "tiếng Việt"),
            ("dduwowcj", "được"),
            ("ddowif", "đời"),
            ("nguwowif", "người"),
            ("tuowng", "tương"),
            ("ruwowuj", "rượu"),
            ("khuyeens", "khuyến"),
            ("nghieengs", "nghiếng"),
            ("quoocs", "quốc"),
            ("gias", "giá"),
            ("gif", "gì"),
            ("giuwx", "giữ"),
            ("hoaf", "hòa"),
            ("thuyr", "thủy"),
            ("khoer", "khỏe"),
            ("hoangf", "hoàng"),
            ("ngoaif", "ngoài"),
            ("khuyar", "khuỷa"),
            ("yeeu", "yêu"),
            ("ddaau", "đâu"),
            ("tw", "tư"),
            ("w", "ư"),
            ("uw", "ư"),
            ("ow", "ơ"),
            ("aw", "ă"),
            ("hoawcj", "hoặc"),
            ("thuowr", "thuở"),
            ("tuowng", "tương"),
            ("dduowngf", "đường"),
            ("Truwowngf DDaij hocj", "Trường Đại học"),
            ("VIEETJ NAM", "VIỆT NAM"),
        ],
    );
}

#[test]
fn telex_free_tone_position() {
    check(
        InputMethod::Telex,
        &[
            ("vieejt", "việt"),
            ("viejet", "việt"),
            ("tiengs", "tiéng"),
            ("tieesng", "tiếng"),
            ("tranaf", "trần"),
            ("hoafng", "hoàng"),
            ("dduocwj", "được"),
        ],
    );
}

#[test]
fn telex_undo_and_literals() {
    check(
        InputMethod::Telex,
        &[
            ("ass", "as"),
            ("asss", "ass"),
            ("aaa", "aa"),
            ("ddd", "dd"),
            ("ww", "w"),
            ("uww", "uw"),
            ("asz", "a"),
            ("z", "z"),
            ("s", "s"),
        ],
    );
}

#[test]
fn english_restore() {
    check(
        InputMethod::Telex,
        &[
            ("window", "window"),
            ("terminal", "terminal"),
            ("class", "class"),
            ("for", "for"),
            ("drive", "drive"),
            ("new", "new"),
            ("hello", "hello"),
            ("print", "print"),
            ("Swift", "Swift"),
        ],
    );
}

#[test]
fn modern_tone_style() {
    let c = Config {
        modern_tone: true,
        ..Config::default()
    };
    for (k, w) in [
        ("hoaf", "hoà"),
        ("thuyr", "thuỷ"),
        ("khoer", "khoẻ"),
        ("hoaf ", "hoà "),
    ] {
        assert_eq!(type_text(k, &c), w);
    }
}

#[test]
fn vni() {
    check(
        InputMethod::Vni,
        &[
            ("Vie65t Nam", "Việt Nam"),
            ("d9u7o7c5", "được"),
            ("ngu7o7i2", "người"),
            ("tie61ng", "tiếng"),
            ("hoa2", "hòa"),
            ("a8n", "ăn"),
            ("a11", "a1"),
            ("a66", "a6"),
            ("2024", "2024"),
            ("a10", "a"),
        ],
    );
}

#[test]
fn viqr() {
    check(
        InputMethod::Viqr,
        &[
            ("Vie^.t Nam", "Việt Nam"),
            ("ddu+o+`ng", "đường"),
            ("a(n", "ăn"),
        ],
    );
}

#[test]
fn simple_telex_has_no_lone_w() {
    check(
        InputMethod::SimpleTelex,
        &[("w", "w"), ("tuw", "tư"), ("Vieetj", "Việt")],
    );
}

#[test]
fn backspace() {
    let c = cfg(InputMethod::Telex);
    let bs = '\u{8}';
    assert_eq!(type_text(&format!("tieesng{bs}"), &c), "tiến");
    assert_eq!(type_text(&format!("tieesng{bs}{bs}"), &c), "tiế");
    assert_eq!(type_text(&format!("tieesng{bs}{bs}{bs}"), &c), "ti");
    assert_eq!(type_text(&format!("tieesng{bs}{bs}{bs}eesn"), &c), "tiến");
    assert_eq!(type_text(&format!("hoanf{bs}"), &c), "hòa");
    assert_eq!(type_text(&format!("taaa{bs}"), &c), "ta");
    assert_eq!(type_text(&format!("a{bs}{bs}"), &c), "");
    assert_eq!(type_text(&format!("Faceboook{bs}"), &c), "Faceboo");
    assert_eq!(type_text(&format!("Faceboook{bs}k "), &c), "Facebook ");
    assert_eq!(type_text(&format!("Gooogle{bs}{bs}le "), &c), "Google ");
    assert_eq!(type_text(&format!("coffee{bs}{bs}ee "), &c), "coffee ");
}

#[test]
fn legacy_charset_output() {
    let c = Config {
        charset: Charset::VniWindows,
        ..Config::default()
    };
    // "Việt" in VNI-Windows: V i e + ä(ệ) t
    assert_eq!(type_text("Vieetj", &c), "Vie\u{E4}t");
    let c = Config {
        charset: Charset::Tcvn3,
        ..Config::default()
    };
    assert_eq!(type_text("Vieetj", &c), "Vi\u{D6}t");
}

#[test]
fn macros() {
    let mut c = cfg(InputMethod::Telex);
    c.macro_enabled = true;
    let mut e = tbitkey_core::Engine::new(c);
    e.macros.set("vn", "Việt Nam");
    let mut screen = String::new();
    for ch in "VN ".chars() {
        match e.process_char(ch) {
            tbitkey_core::Output::PassThrough => screen.push(ch),
            tbitkey_core::Output::Replace { backspaces, text } => {
                for _ in 0..backspaces {
                    screen.pop();
                }
                screen.push_str(&text);
            }
        }
    }
    assert_eq!(screen, "VIỆT NAM ");
}

/// Types `keys` (with `\u{8}` for Backspace) through `e` and returns the screen.
fn screen(e: &mut tbitkey_core::Engine, keys: &str) -> String {
    use tbitkey_core::Output;
    let mut s: Vec<char> = Vec::new();
    for ch in keys.chars() {
        let out = if ch == '\u{8}' {
            e.process_backspace()
        } else {
            e.process_char(ch)
        };
        match out {
            Output::PassThrough if ch == '\u{8}' => {
                s.pop();
            }
            Output::PassThrough => s.push(ch),
            Output::Replace { backspaces, text } => {
                let n = s.len().saturating_sub(backspaces);
                s.truncate(n);
                s.extend(text.chars());
            }
        }
    }
    s.into_iter().collect()
}

fn emoji_engine(on: bool) -> tbitkey_core::Engine {
    let mut c = cfg(InputMethod::Telex);
    c.emoji_enabled = on;
    let mut e = tbitkey_core::Engine::new(c);
    e.emoji = tbitkey_core::emoji::EmojiTable::with_defaults();
    e
}

#[test]
fn emoji_codes() {
    for (keys, want) in [
        (":) ", "🙂 "),
        ("vui :D ", "vui 😄 "),
        ("<3 ", "❤️ "),
        ("(y) ", "👍 "),
        // Letters inside codes go through Telex first (":fire" shows ":fỉe").
        (":fire: ", "🔥 "),
        (":huhu: ", "😭 "),
        (":cafe: ", "☕ "),
        (":skull: ", "💀 "),
        // Vietnamese text emoticons and codes inside words stay text.
        (":)) ", ":)) "),
        ("=)) ", "=)) "),
        (":v ", ":v "),
        ("a:) ", "a:) "),
        // Backspace inside a code.
        (":(\u{8}) ", "🙂 "),
        ("Tieengs Vieetj :) ", "Tiếng Việt 🙂 "),
    ] {
        assert_eq!(screen(&mut emoji_engine(true), keys), want, "keys {keys:?}");
    }
    assert_eq!(screen(&mut emoji_engine(false), ":) "), ":) ");
}

#[test]
fn w_to_u_option() {
    assert_eq!(type_text("w", &cfg(InputMethod::Telex)), "ư");
    let mut c = cfg(InputMethod::Telex);
    c.w_to_u = false;
    for (keys, want) in [
        ("w", "w"),
        ("wwww", "wwww"),
        ("wasd", "wasd"),
        ("uw", "ư"),
        ("tuw", "tư"),
        ("nguowif", "người"),
        ("aw", "ă"),
    ] {
        assert_eq!(type_text(keys, &c), want, "keys {keys:?}");
    }
}

#[test]
fn english_words_with_late_mark_keys() {
    // A later a/e/o/d must not reach back into an English word.
    check(
        InputMethod::Telex,
        &[
            ("Download ", "Download "),
            ("Downloads ", "Downloads "),
            ("photo ", "photo "),
            ("data ", "data "),
            ("papa ", "papa "),
            ("coco ", "coco "),
            ("daddy ", "daddy "),
            ("Diddy ", "Diddy "),
            ("coffee ", "coffee "),
            ("did ", "did "),
            ("dad ", "dad "),
        ],
    );
}

#[test]
fn triple_key_undo_is_not_typed_again() {
    // "ooo" shows "oo"; at the space the word keeps what it showed.
    check(
        InputMethod::Telex,
        &[
            ("Gooogle ", "Google "),
            ("gooogle ", "google "),
            ("GOOOGLE ", "GOOGLE "),
            ("Boook ", "Book "),
            ("Faceboook ", "Facebook "),
            ("bosss ", "boss "),
            ("offf ", "off "),
            ("successs ", "success "),
            ("awww ", "aww "),
            ("What ", "What "),
            ("www ", "www "),
            ("www.", "www."),
            ("WWDC ", "WWDC "),
            ("Grrr ", "Grrr "),
            ("zzz ", "zzz "),
            ("Mississippi", "Mississippi"),
            ("coffe", "coffe"),
            ("baaack ", "baack "),
            ("dddo ", "ddo "),
            ("Google ", "Google "),
            ("daddy ", "daddy "),
            ("coffee ", "coffee "),
            ("seee ", "see "),
        ],
    );
}

#[test]
fn abbreviations_keep_dd() {
    // Consonant-only words are abbreviations: đ anywhere, with or without
    // English detection.
    let cases: &[(&str, &str)] = &[
        ("BDDCL ", "BĐCL "),
        ("DDHQG ", "ĐHQG "),
        ("HDDND ", "HĐND "),
        ("HDDQT ", "HĐQT "),
        ("PGDD ", "PGĐ "),
        ("SDDT ", "SĐT "),
        ("QDD-UBND ", "QĐ-UBND "),
        ("NDD-CP ", "NĐ-CP "),
        ("GDDDT ", "GDĐT "),
        ("DDTDDD ", "ĐTDĐ "),
        ("DDHDDCDD ", "ĐHĐCĐ "),
        ("bddcl ", "bđcl "),
        ("UBND ", "UBND "),
        ("TPHCM ", "TPHCM "),
        ("DDR ", "DDR "),
        ("DDR4 ", "DDR4 "),
        ("ddd ", "dd "),
        ("Download ", "Download "),
        ("middle ", "middle "),
        ("ddi ", "đi "),
    ];
    check(InputMethod::Telex, cases);
    let off = Config {
        spell_check: false,
        ..Config::default()
    };
    for (keys, want) in &cases[..11] {
        assert_eq!(type_text(keys, &off), *want, "spell check off: {keys:?}");
    }
    check(
        InputMethod::Vni,
        &[
            ("BD9CL ", "BĐCL "),
            ("D9HQG ", "ĐHQG "),
            ("GDD9T ", "GDĐT "),
            ("HD9ND ", "HĐND "),
        ],
    );
}

#[test]
fn telex_late_marks_still_work() {
    check(
        InputMethod::Telex,
        &[
            ("tranaf ", "trần "),
            ("tiengse ", "tiếng "),
            ("canas ", "cấn "),
            ("khongo ", "không "),
            ("dongd ", "đong "),
            ("duongwd ", "đương "),
            ("buss ", "bus "),
            ("ddi ", "đi "),
        ],
    );
}

#[test]
fn late_marks_skip_non_finals_without_spell_check() {
    let c = Config {
        spell_check: false,
        ..Config::default()
    };
    assert_eq!(type_text("Download", &c), "Dơnload");
    assert_eq!(type_text("tranaf", &c), "trần");
}

#[test]
fn english_words_typed_with_a_correction() {
    // A key pressed again to undo a mark, then the word goes on: the word as
    // it showed, unless the keys as typed are the English word.
    check(
        InputMethod::Telex,
        &[
            ("dowwnload ", "download "),
            ("powwer ", "power "),
            ("Tassk ", "Task "),
            ("Sirr ", "Sir "),
            ("buss ", "bus "),
            ("ass ", "as "),
            ("coffee ", "coffee "),
            ("sorry ", "sorry "),
            ("lesson ", "lesson "),
            ("message ", "message "),
            ("fuss ", "fuss "),
            ("daddy ", "daddy "),
            ("Jessica ", "Jessica "),
            ("Mississippi ", "Mississippi "),
        ],
    );
}

#[test]
fn english_words_by_word_lists() {
    check(
        InputMethod::Telex,
        &[
            // A stop final takes sắc or nặng: bôt, kêp are no Vietnamese.
            ("boot ", "boot "),
            ("keep ", "keep "),
            ("meet ", "meet "),
            ("loop ", "loop "),
            // Keys no Vietnamese typist uses for the word.
            ("horse ", "horse "),
            ("there ", "there "),
            ("these ", "these "),
            ("basis ", "basis "),
            ("defend ", "defend "),
            ("reset ", "reset "),
            // A Vietnamese spelling that is no syllable in use.
            ("down ", "down "),
            ("gown ", "gown "),
            // Names with a capital, acronyms in capitals.
            ("Paris ", "Paris "),
            ("Laura ", "Laura "),
            ("NASA ", "NASA "),
        ],
    );
}

#[test]
fn english_sentences() {
    check(
        InputMethod::Telex,
        &[
            ("What is this ", "What is this "),
            ("Download this file now ", "Download this file now "),
            ("I see how it works ", "I see how it works "),
            (
                "This is a test of the system ",
                "This is a test of the system ",
            ),
            ("Is this ok ", "Is this ok "),
            ("If you see this ", "If you see this "),
        ],
    );
}

#[test]
fn vietnamese_around_english_words() {
    check(
        InputMethod::Telex,
        &[
            ("Tooi cos file nayf ", "Tôi có file này "),
            ("Minhf sex download file sau ", "Mình sẽ download file sau "),
            (
                "deadline cuar project nayf laf thuws hai ",
                "deadline của project này là thứ hai ",
            ),
            ("Update beenf nayf ", "Update bền này "),
            ("This sinh caanf mang ther ", "Thí sinh cần mang thẻ "),
            ("If ajch quas ", "Ì ạch quá "),
            ("Gias sir online ", "Giá sỉ online "),
            ("Thus thaajt ", "Thú thật "),
            ("chuyeenr khoanr tieenf ", "chuyển khoản tiền "),
            ("khuaays ddeeuf ", "khuấy đều "),
            ("chim yeengr ", "chim yểng "),
        ],
    );
}
