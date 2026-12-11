//! Settings window (Slint). Opened from the tray menu; runs a nested event
//! loop that also keeps the keyboard hook serviced (same thread, same queue).

use super::tray::{self, with_app, CHARSETS, HOTKEYS, METHODS};
use super::APP;
use crate::config::Settings;
use crate::i18n::Lang;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use tbitkey_core::{charset, type_text, Charset};

slint::include_modules!();

thread_local! {
    static WINDOW: RefCell<Option<SettingsWindow>> = const { RefCell::new(None) };
    static OPEN_REQUESTED: Cell<bool> = const { Cell::new(false) };
}

const LANGS: [&str; 3] = ["system", "vi", "en"];

/// Called from the tray: show the window, or bring it back if already open.
pub fn request_open() {
    let shown = WINDOW.with(|w| {
        w.borrow().as_ref().map(|ui| {
            let _ = ui.show();
        })
    });
    if shown.is_none() {
        OPEN_REQUESTED.with(|r| r.set(true));
    }
}

pub fn take_open_request() -> bool {
    OPEN_REQUESTED.with(|r| r.replace(false))
}

/// Re-read settings into an open window (after a change from the tray).
pub fn refresh() {
    WINDOW.with(|w| {
        if let Some(ui) = w.borrow().as_ref() {
            load(ui);
        }
    });
}

fn lang() -> Lang {
    APP.with(|c| c.try_borrow().ok().and_then(|g| g.as_ref().map(|a| a.lang)))
        .unwrap_or(Lang::En)
}

fn strings(items: impl IntoIterator<Item = String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        items
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    ))
}

fn index_of<T: PartialEq>(items: &[T], value: &T) -> i32 {
    items.iter().position(|x| x == value).unwrap_or(0) as i32
}

/// Fill the window from the app state (texts, options, lists).
fn load(ui: &SettingsWindow) {
    let Some(snapshot) = APP.with(|c| {
        c.try_borrow().ok().and_then(|g| {
            g.as_ref().map(|a| {
                let mut macros: Vec<(String, String)> = a
                    .engine
                    .macros
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                macros.sort();
                (a.settings.clone(), a.lang, macros, a.current_app.clone())
            })
        })
    }) else {
        return;
    };
    let (s, l, macros, current_app) = snapshot;

    let tr = ui.global::<Tr>();
    tr.set_rev(tr.get_rev() + 1);

    let cfg = ui.global::<Cfg>();
    cfg.set_methods(strings(METHODS.iter().map(|m| l.t(m.1))));
    cfg.set_charsets(strings(CHARSETS.iter().map(|c| l.t(c.1))));
    cfg.set_hotkeys(strings(HOTKEYS.iter().map(|h| h.1.to_string())));
    cfg.set_languages(strings(
        [
            "general.language.system",
            "general.language.vi",
            "general.language.en",
        ]
        .map(|k| l.t(k)),
    ));

    cfg.set_enabled(s.enabled);
    cfg.set_method(index_of(&METHODS.map(|m| m.0), &s.method()));
    cfg.set_charset(index_of(&CHARSETS.map(|c| c.0), &s.charset()));
    cfg.set_modern(s.modern_tone);
    cfg.set_spell(s.spell_check);
    cfg.set_brackets(s.telex_brackets);
    cfg.set_browser_fix(s.browser_fix);
    cfg.set_macro_enabled(s.macro_enabled);
    cfg.set_per_app(s.remember_per_app);
    cfg.set_login(s.launch_at_login);
    cfg.set_language(index_of(&LANGS, &s.language.as_str()));
    cfg.set_hotkey(index_of(&HOTKEYS.map(|h| h.0), &s.hotkey.as_str()));
    cfg.set_macros(ModelRc::new(VecModel::from(
        macros
            .into_iter()
            .map(|(k, v)| MacroItem {
                key: k.into(),
                value: v.into(),
            })
            .collect::<Vec<_>>(),
    )));
    cfg.set_excluded(strings(s.excluded_apps.clone()));
    cfg.set_current_app(
        if current_app.is_empty() || s.excluded_apps.contains(&current_app) {
            SharedString::new()
        } else {
            current_app.into()
        },
    );
    cfg.set_version(l.t1("about.version", env!("CARGO_PKG_VERSION")).into());
    cfg.set_logo(logo());
    cfg.set_check_updates(s.check_updates);
    load_update_status(ui, l);
    update_sample(ui);
}

/// The TBit chip (192×192 premultiplied RGBA from tools/icon/make-icons.swift).
fn logo() -> slint::Image {
    const SIZE: u32 = 192;
    static RAW: &[u8] = include_bytes!("../../res/about.rgba");
    let mut buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(SIZE, SIZE);
    buf.make_mut_bytes().copy_from_slice(RAW);
    slint::Image::from_rgba8_premultiplied(buf)
}

fn load_update_status(ui: &SettingsWindow, l: Lang) {
    use super::update::Status;
    let cfg = ui.global::<Cfg>();
    let status = super::update::status();
    cfg.set_update_supported(crate::update::feed().is_some());
    cfg.set_update_checking(matches!(
        status,
        Status::Checking | Status::Downloading { .. } | Status::Installing
    ));
    cfg.set_update_available(matches!(status, Status::Available { .. }));
    cfg.set_update_has_page(matches!(
        status,
        Status::Available { .. } | Status::InstallFailed { .. }
    ));
    cfg.set_update_status(
        match status {
            Status::Idle | Status::Checking => String::new(),
            Status::Latest => l.t("update.latest"),
            Status::Failed => l.t("update.failed"),
            Status::Available { version, .. } => l.t1("update.available", &version),
            Status::Downloading { version, percent } => {
                format!("{} {percent}%", l.t1("update.downloading", &version))
            }
            Status::Installing => l.t("update.installing"),
            Status::InstallFailed { .. } => l.t("update.install_failed"),
        }
        .into(),
    );
}

fn update_sample(ui: &SettingsWindow) {
    let cfg = ui.global::<Cfg>();
    let engine_cfg = with_app(|a| {
        let mut c = a.settings.engine_config();
        c.charset = Charset::Unicode;
        c
    });
    if let Some(c) = engine_cfg {
        cfg.set_sample_result(type_text(&cfg.get_sample(), &c).into());
    }
}

fn convert(ui: &SettingsWindow) {
    let cfg = ui.global::<Cfg>();
    let pick = |i: i32| CHARSETS.get(i as usize).map(|c| c.0).unwrap_or_default();
    let out = charset::convert(
        &cfg.get_conv_input(),
        pick(cfg.get_conv_from()),
        pick(cfg.get_conv_to()),
    );
    cfg.set_conv_output(out.into());
}

/// Write the window's options back to the settings.
fn store(ui: &SettingsWindow) {
    let cfg = ui.global::<Cfg>();
    let lang_changed = with_app(|app| {
        let s = &mut app.settings;
        let old_lang = s.language.clone();
        let login = cfg.get_login();
        if login != s.launch_at_login {
            unsafe { tray::set_launch_at_login(login) };
        }
        if let Some(m) = METHODS.get(cfg.get_method() as usize) {
            s.input_method = m.0.name().into();
        }
        if let Some(c) = CHARSETS.get(cfg.get_charset() as usize) {
            s.charset = c.0.name().into();
        }
        if let Some(h) = HOTKEYS.get(cfg.get_hotkey() as usize) {
            s.hotkey = h.0.into();
        }
        if let Some(l) = LANGS.get(cfg.get_language() as usize) {
            s.language = (*l).into();
        }
        s.enabled = cfg.get_enabled();
        s.modern_tone = cfg.get_modern();
        s.spell_check = cfg.get_spell();
        s.telex_brackets = cfg.get_brackets();
        s.browser_fix = cfg.get_browser_fix();
        s.macro_enabled = cfg.get_macro_enabled();
        s.remember_per_app = cfg.get_per_app();
        s.launch_at_login = login;
        s.check_updates = cfg.get_check_updates();
        if s.remember_per_app && !app.current_app.is_empty() {
            app.settings
                .app_states
                .insert(app.current_app.clone(), app.settings.enabled);
        }
        app.changed();
        app.settings.language != old_lang
    });
    if lang_changed == Some(true) {
        load(ui);
    } else {
        update_sample(ui);
    }
}

fn save_macros() {
    with_app(|a| {
        let _ = std::fs::create_dir_all(Settings::dir());
        let _ = std::fs::write(Settings::macros_path(), a.engine.macros.to_text());
    });
}

pub fn open() {
    let ui = match SettingsWindow::new() {
        Ok(ui) => ui,
        Err(_) => return,
    };
    ui.global::<Tr>().on_t(|key, _rev| lang().t(&key).into());
    load(&ui);

    let cfg = ui.global::<Cfg>();
    let w = ui.as_weak();
    cfg.on_changed(move || {
        if let Some(ui) = w.upgrade() {
            store(&ui);
        }
    });
    let w = ui.as_weak();
    cfg.on_sample_edited(move |_| {
        if let Some(ui) = w.upgrade() {
            update_sample(&ui);
        }
    });
    let w = ui.as_weak();
    cfg.on_convert(move || {
        if let Some(ui) = w.upgrade() {
            convert(&ui);
        }
    });
    let w = ui.as_weak();
    cfg.on_copy_output(move || {
        if let Some(ui) = w.upgrade() {
            let text = ui.global::<Cfg>().get_conv_output();
            let hwnd = with_app(|a| a.hwnd).unwrap_or(std::ptr::null_mut());
            unsafe { tray::set_clipboard_text(hwnd, &text) };
        }
    });
    let w = ui.as_weak();
    cfg.on_add_macro(move |k, v| {
        with_app(|a| a.engine.macros.set(&k, &v));
        save_macros();
        if let Some(ui) = w.upgrade() {
            load(&ui);
        }
    });
    let w = ui.as_weak();
    cfg.on_remove_macro(move |i| {
        if let Some(ui) = w.upgrade() {
            let key = ui
                .global::<Cfg>()
                .get_macros()
                .row_data(i as usize)
                .map(|m| m.key);
            if let Some(k) = key {
                with_app(|a| a.engine.macros.remove(&k));
                save_macros();
            }
            load(&ui);
        }
    });
    cfg.on_open_folder(|| unsafe { tray::open_config_dir() });
    let w = ui.as_weak();
    cfg.on_check_update(move || {
        if let Some(hwnd) = with_app(|a| a.hwnd) {
            super::update::check(hwnd);
        }
        if let Some(ui) = w.upgrade() {
            load_update_status(&ui, lang());
        }
    });
    let w = ui.as_weak();
    cfg.on_download_update(move || {
        if let Some(hwnd) = with_app(|a| a.hwnd) {
            super::update::install(hwnd);
        }
        if let Some(ui) = w.upgrade() {
            load_update_status(&ui, lang());
        }
    });
    cfg.on_open_release_page(|| unsafe { tray::open_update_page() });
    let w = ui.as_weak();
    cfg.on_add_app(move |exe| {
        let exe = exe.trim().to_lowercase();
        if !exe.is_empty() {
            with_app(|a| {
                if !a.settings.excluded_apps.contains(&exe) {
                    a.settings.excluded_apps.push(exe.clone());
                    a.changed();
                }
            });
        }
        if let Some(ui) = w.upgrade() {
            load(&ui);
        }
    });
    let w = ui.as_weak();
    cfg.on_remove_app(move |i| {
        with_app(|a| {
            if (i as usize) < a.settings.excluded_apps.len() {
                a.settings.excluded_apps.remove(i as usize);
                a.changed();
            }
        });
        if let Some(ui) = w.upgrade() {
            load(&ui);
        }
    });

    if ui.show().is_err() {
        return;
    }
    WINDOW.with(|cell| *cell.borrow_mut() = Some(ui));
    // Returns when the window is closed.
    let _ = slint::run_event_loop();
    WINDOW.with(|cell| *cell.borrow_mut() = None);
}
