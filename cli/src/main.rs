//! `tbk` — test the TBitKey engine and convert charsets from the terminal.
//!
//!   tbk type [--method telex|simple-telex|vni|viqr] [--modern] [--no-spell] "Vieetj Nam"
//!   tbk convert --from tcvn3 --to unicode < in.txt > out.txt
//!   tbk bench

use std::io::{Read, Write};
use std::time::Instant;
use tbitkey_core::{charset, type_text, Charset, Config, Engine, InputMethod};

fn usage() -> ! {
    eprintln!(
        "TBitKey {}\n\nUsage:\n  tbk type [--method telex|simple-telex|vni|viqr] [--modern] [--no-spell] [TEXT]\n  tbk convert --from CHARSET --to CHARSET [TEXT]   (stdin if TEXT omitted)\n  tbk bench\n\nCharsets: unicode, unicode-composite, tcvn3, vni-windows, viqr, viscii, cp1258",
        env!("CARGO_PKG_VERSION")
    );
    std::process::exit(2)
}

fn input_text(rest: &[String]) -> String {
    if rest.is_empty() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).expect("read stdin");
        s
    } else {
        rest.join(" ")
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let mut cfg = Config::default();
    let (mut from, mut to) = (Charset::Unicode, Charset::Unicode);
    let mut rest = Vec::new();
    let mut i = 1;
    while i < args.len() {
        let a = &args[i];
        let mut val = || {
            i += 1;
            args.get(i).cloned().unwrap_or_else(|| usage())
        };
        match a.as_str() {
            "--method" | "-m" => {
                cfg.input_method = InputMethod::parse(&val()).unwrap_or_else(|| usage())
            }
            "--modern" => cfg.modern_tone = true,
            "--no-spell" => cfg.spell_check = false,
            "--from" => from = Charset::parse(&val()).unwrap_or_else(|| usage()),
            "--to" => to = Charset::parse(&val()).unwrap_or_else(|| usage()),
            _ => rest.push(a.clone()),
        }
        i += 1;
    }
    match cmd.as_str() {
        "type" => println!(
            "{}",
            type_text(input_text(&rest).trim_end_matches('\n'), &cfg)
        ),
        "convert" => {
            let out = charset::convert(&input_text(&rest), from, to);
            std::io::stdout().write_all(out.as_bytes()).unwrap();
        }
        "bench" => bench(),
        _ => usage(),
    }
}

fn bench() {
    let text = "Truwowngf DDaij hocj Vieetj Nam tieengs nguwowif khuyeens nghieengs quoocs hoaf ";
    let mut e = Engine::new(Config::default());
    let keys: Vec<char> = text.chars().collect();
    let rounds = 20_000;
    let start = Instant::now();
    for _ in 0..rounds {
        for &k in &keys {
            std::hint::black_box(e.process_char(k));
        }
    }
    let n = rounds * keys.len();
    let el = start.elapsed();
    println!(
        "{n} keystrokes in {:.1} ms → {:.2} µs/key",
        el.as_secs_f64() * 1e3,
        el.as_secs_f64() * 1e6 / n as f64
    );
}
