//! TBitKey for Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]
// config/i18n are only used by the Win32 app; on other OSes only their tests run.
#![cfg_attr(not(windows), allow(dead_code))]

mod config;
mod i18n;
mod update;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    win::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("TBitKey for Windows only runs on Windows. Use the macOS app in macos/ instead.");
    std::process::exit(1);
}
