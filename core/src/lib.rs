//! # TBitKey core
//!
//! Vietnamese input engine shared by the macOS and Windows apps.
//!
//! * [`engine::Engine`] turns keystrokes into edits (Telex, Simple Telex, VNI, VIQR).
//! * [`charset`] encodes/decodes Unicode, Unicode composite, TCVN3, VNI-Windows, VIQR.
//! * [`macros::MacroTable`] does text expansion (gõ tắt).
//! * [`emoji::EmojiTable`] turns codes such as `:)` or `:huhu:` into emoji.
//! * [`ffi`] exposes a small C ABI (`include/tbitkey.h`).
//!
//! Licensed under GPL-3.0-or-later.

pub mod charset;
pub mod detect;
pub mod emoji;
pub mod engine;
pub mod english;
pub mod ffi;
pub mod input_method;
pub mod letter;
pub mod lexicon;
pub mod macros;
pub mod syllable;

pub use charset::Charset;
pub use engine::{type_text, Config, Engine, Output};
pub use input_method::InputMethod;
