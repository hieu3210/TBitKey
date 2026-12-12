//! Embeds the MSI named by `TBITKEY_MSI` (built first by build-msi.ps1) and,
//! on a Windows host, the icon, manifest and version info.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=TBITKEY_MSI");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let payload = out.join("payload.msi");
    match env::var("TBITKEY_MSI") {
        Ok(msi) if !msi.is_empty() => {
            println!("cargo:rerun-if-changed={msi}");
            fs::copy(&msi, &payload).expect("copy TBITKEY_MSI");
        }
        // Workspace builds without an MSI: an empty payload (the exe then exits).
        _ => fs::write(&payload, []).unwrap(),
    }
    if env::var("CARGO_CFG_WINDOWS").is_ok() && cfg!(windows) {
        let version = env::var("CARGO_PKG_VERSION").unwrap();
        let mut parts = version
            .split(['.', '-'])
            .map(|p| p.parse::<u16>().unwrap_or(0));
        let (a, b, c) = (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        );
        fs::write(
            out.join("version.h"),
            format!(
                "#define VER_MAJOR {a}\n#define VER_MINOR {b}\n#define VER_PATCH {c}\n\
                 #define VER_STRING \"{version}\"\n"
            ),
        )
        .unwrap();
        println!("cargo:rerun-if-changed=setup.rc");
        embed_resource::compile("setup.rc", embed_resource::NONE)
            .manifest_required()
            .expect("compile setup.rc");
    }
}
