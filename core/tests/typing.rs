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
