//! TBitKey-Setup.exe: writes the embedded MSI to a temporary folder and runs
//! it with the normal Windows Installer UI. It exists so the download carries
//! the TBitKey icon (Explorer shows every .msi with the generic installer icon).
#![cfg_attr(windows, windows_subsystem = "windows")]

static MSI: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.msi"));

fn main() {
    if MSI.is_empty() {
        eprintln!("TBitKey-Setup was built without an MSI (set TBITKEY_MSI).");
        std::process::exit(2);
    }
    let dir = std::env::temp_dir().join(format!("TBitKey-Setup-{}", std::process::id()));
    let msi = dir.join(format!("TBitKey-{}.msi", env!("CARGO_PKG_VERSION")));
    let code = std::fs::create_dir_all(&dir)
        .and_then(|_| std::fs::write(&msi, MSI))
        .and_then(|_| {
            std::process::Command::new("msiexec.exe")
                .arg("/i")
                .arg(&msi)
                .status()
        })
        .map(|s| s.code().unwrap_or(1))
        .unwrap_or(1);
    let _ = std::fs::remove_dir_all(&dir);
    std::process::exit(code);
}
