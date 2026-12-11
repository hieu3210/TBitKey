use std::{env, fs, path::PathBuf};

fn main() {
    // Only the Windows build has a settings window and a resource section.
    if env::var("CARGO_CFG_WINDOWS").is_err() {
        return;
    }
    slint_build::compile("ui/settings.slint").expect("compile settings.slint");

    // Icon, manifest and version info. rc.exe only exists on a Windows host,
    // so cross-checks from macOS/Linux skip it.
    if cfg!(windows) {
        let version = env::var("CARGO_PKG_VERSION").unwrap();
        let mut parts = version
            .split(['.', '-'])
            .map(|p| p.parse::<u16>().unwrap_or(0));
        let (major, minor, patch) = (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        );
        let out = PathBuf::from(env::var("OUT_DIR").unwrap());
        fs::write(
            out.join("version.h"),
            format!(
                "#define VER_MAJOR {major}\n#define VER_MINOR {minor}\n#define VER_PATCH {patch}\n\
                 #define VER_STRING \"{version}\"\n"
            ),
        )
        .unwrap();
        println!("cargo:rerun-if-changed=res");
        embed_resource::compile("res/TBitKey.rc", embed_resource::NONE)
            .manifest_required()
            .expect("compile TBitKey.rc");
    }
}
