fn main() {
    // The settings window only exists in the Windows build.
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        slint_build::compile("ui/settings.slint").expect("compile settings.slint");
    }
}
