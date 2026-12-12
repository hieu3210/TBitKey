//! C ABI for the platform apps. See `core/include/tbitkey.h`.
//!
//! All functions are safe to call with a null engine pointer (they do nothing).
//! An engine must only be used from one thread at a time.

use crate::charset::{convert, Charset};
use crate::engine::{type_text, Config, Engine, Output};
use crate::input_method::InputMethod;
use std::ffi::{c_char, CStr, CString};

/// Maximum UTF-8 bytes in `TbkResult::text`.
pub const TBK_TEXT_CAP: usize = 256;

/// Result of a keystroke.
#[repr(C)]
pub struct TbkResult {
    /// 0 = let the key through; 1 = swallow it, send `backspaces` × Backspace then `text`.
    pub handled: u32,
    pub backspaces: u32,
    /// Length of `text` in bytes (UTF-8, not NUL-terminated beyond `text_len`).
    pub text_len: u32,
    pub text: [u8; TBK_TEXT_CAP],
}

/// Option ids for `tbk_set_option`.
pub const TBK_OPT_MODERN_TONE: u32 = 1;
pub const TBK_OPT_SPELL_CHECK: u32 = 2;
pub const TBK_OPT_TELEX_BRACKETS: u32 = 3;
pub const TBK_OPT_MACRO: u32 = 4;
pub const TBK_OPT_EMOJI: u32 = 5;
pub const TBK_OPT_W_TO_U: u32 = 6;

fn write_result(out: *mut TbkResult, o: Output) {
    let Some(r) = (unsafe { out.as_mut() }) else {
        return;
    };
    match o {
        Output::PassThrough => {
            r.handled = 0;
            r.backspaces = 0;
            r.text_len = 0;
        }
        Output::Replace { backspaces, text } => {
            // Truncate on a char boundary if the text is too long.
            let mut n = text.len().min(TBK_TEXT_CAP);
            while !text.is_char_boundary(n) {
                n -= 1;
            }
            r.handled = 1;
            r.backspaces = backspaces as u32;
            r.text_len = n as u32;
            r.text[..n].copy_from_slice(&text.as_bytes()[..n]);
        }
    }
}

unsafe fn cstr<'a>(p: *const c_char) -> Option<&'a str> {
    if p.is_null() {
        None
    } else {
        CStr::from_ptr(p).to_str().ok()
    }
}

fn to_c(s: String) -> *mut c_char {
    CString::new(s.replace('\0', ""))
        .map(|c| c.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "C" fn tbk_engine_new() -> *mut Engine {
    Box::into_raw(Box::new(Engine::new(Config::default())))
}

/// # Safety
/// `e` must come from `tbk_engine_new` and not be used afterwards.
#[no_mangle]
pub unsafe extern "C" fn tbk_engine_free(e: *mut Engine) {
    if !e.is_null() {
        drop(Box::from_raw(e));
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_set_input_method(e: *mut Engine, method: u32) {
    if let Some(e) = e.as_mut() {
        e.config.input_method = InputMethod::from_u32(method);
        e.reset();
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_set_charset(e: *mut Engine, charset: u32) {
    if let Some(e) = e.as_mut() {
        e.config.charset = Charset::from_u32(charset);
        e.reset();
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_set_option(e: *mut Engine, option: u32, on: bool) {
    if let Some(e) = e.as_mut() {
        match option {
            TBK_OPT_MODERN_TONE => e.config.modern_tone = on,
            TBK_OPT_SPELL_CHECK => e.config.spell_check = on,
            TBK_OPT_TELEX_BRACKETS => e.config.telex_brackets = on,
            TBK_OPT_MACRO => e.config.macro_enabled = on,
            TBK_OPT_EMOJI => e.config.emoji_enabled = on,
            TBK_OPT_W_TO_U => e.config.w_to_u = on,
            _ => {}
        }
        e.reset();
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_set_enabled(e: *mut Engine, on: bool) {
    if let Some(e) = e.as_mut() {
        e.set_enabled(on);
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_is_enabled(e: *const Engine) -> bool {
    e.as_ref().is_some_and(|e| e.is_enabled())
}

/// Forget the current word (mouse click, arrows, focus change, shortcuts).
///
/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_reset(e: *mut Engine) {
    if let Some(e) = e.as_mut() {
        e.reset();
    }
}

/// Process a typed Unicode scalar value.
///
/// # Safety
/// `e` must be a valid engine or null; `out` must point to a `TbkResult`.
#[no_mangle]
pub unsafe extern "C" fn tbk_process_key(e: *mut Engine, codepoint: u32, out: *mut TbkResult) {
    let o = match (e.as_mut(), char::from_u32(codepoint)) {
        (Some(e), Some(c)) => e.process_char(c),
        (Some(e), None) => {
            e.reset();
            Output::PassThrough
        }
        _ => Output::PassThrough,
    };
    write_result(out, o);
}

/// # Safety
/// `e` must be a valid engine or null; `out` must point to a `TbkResult`.
#[no_mangle]
pub unsafe extern "C" fn tbk_process_backspace(e: *mut Engine, out: *mut TbkResult) {
    let o = e
        .as_mut()
        .map_or(Output::PassThrough, |e| e.process_backspace());
    write_result(out, o);
}

/// Set (or with an empty value, remove) a macro.
///
/// # Safety
/// `e` valid or null; strings are NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn tbk_macro_set(e: *mut Engine, key: *const c_char, value: *const c_char) {
    if let (Some(e), Some(k), Some(v)) = (e.as_mut(), cstr(key), cstr(value)) {
        e.macros.set(k, v);
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_macro_clear(e: *mut Engine) {
    if let Some(e) = e.as_mut() {
        e.macros.clear();
    }
}

/// Load macros from "key<TAB>value" lines. Returns the number loaded.
///
/// # Safety
/// `e` valid or null; `text` NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn tbk_macro_load_text(e: *mut Engine, text: *const c_char) -> u32 {
    match (e.as_mut(), cstr(text)) {
        (Some(e), Some(t)) => e.macros.load_text(t) as u32,
        _ => 0,
    }
}

/// Set (or with an empty emoji, remove) an emoji code.
///
/// # Safety
/// `e` valid or null; strings are NUL-terminated UTF-8.
#[no_mangle]
pub unsafe extern "C" fn tbk_emoji_set(e: *mut Engine, code: *const c_char, emoji: *const c_char) {
    if let (Some(e), Some(k), Some(v)) = (e.as_mut(), cstr(code), cstr(emoji)) {
        e.emoji.set(k, v);
    }
}

/// # Safety
/// `e` must be a valid engine or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_emoji_clear(e: *mut Engine) {
    if let Some(e) = e.as_mut() {
        e.emoji.clear();
    }
}

/// The built-in emoji codes as `code<TAB>emoji` lines (static, do not free).
#[no_mangle]
pub extern "C" fn tbk_emoji_defaults() -> *const c_char {
    static DEFAULTS: std::sync::OnceLock<CString> = std::sync::OnceLock::new();
    DEFAULTS
        .get_or_init(|| CString::new(crate::emoji::DEFAULTS).unwrap_or_default())
        .as_ptr()
}

/// Convert text between charsets. Free the result with `tbk_string_free`.
///
/// # Safety
/// `text` NUL-terminated UTF-8 or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_convert(text: *const c_char, from: u32, to: u32) -> *mut c_char {
    match cstr(text) {
        Some(t) => to_c(convert(t, Charset::from_u32(from), Charset::from_u32(to))),
        None => std::ptr::null_mut(),
    }
}

/// Type `keys` through a fresh engine configured like `e` (for a "try it" box).
/// Free the result with `tbk_string_free`.
///
/// # Safety
/// `e` valid or null; `keys` NUL-terminated UTF-8 or null.
#[no_mangle]
pub unsafe extern "C" fn tbk_type_text(e: *const Engine, keys: *const c_char) -> *mut c_char {
    match (e.as_ref(), cstr(keys)) {
        (Some(e), Some(k)) => {
            let mut cfg = e.config.clone();
            cfg.charset = Charset::Unicode;
            to_c(type_text(k, &cfg))
        }
        _ => std::ptr::null_mut(),
    }
}

/// # Safety
/// `s` must come from this library or be null.
#[no_mangle]
pub unsafe extern "C" fn tbk_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(CString::from_raw(s));
    }
}

/// Library version, e.g. "0.1.0". Static, do not free.
#[no_mangle]
pub extern "C" fn tbk_version() -> *const c_char {
    concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr() as *const c_char
}
