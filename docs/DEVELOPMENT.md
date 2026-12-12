# Developing TBitKey

This page is for people who build, change or release TBitKey. For using it, see the [README](../README.md).

## Layout

```
core/      Rust engine: syllable model, input methods, spell rules, English word list,
           charsets, macros, C ABI (include/tbitkey.h)
cli/       `tbk`: type, convert, bench
macos/     SwiftUI menu-bar app + CGEventTap hook (links libtbitkey_core.a)
windows/   Rust Win32 app: WH_KEYBOARD_LL hook, SendInput, tray, Slint settings window,
           WiX installer (installer/)
shared/    i18n (vi.json, en.json) and the shared config schema
tools/     icon generator (tools/icon/make-icons.swift)
```

All Vietnamese logic lives in `core`. A platform adapter forwards each key to the engine and then either lets it through (**PassThrough**) or swallows it and sends *n* × Backspace followed by new text (**Replace**). The engine keeps the raw keys of the current word and re-renders the word on every key, so tone placement, undo and English restore stay consistent. At a word boundary the word goes back to its raw keys if it is not a complete Vietnamese syllable, or if it is a listed English word (`core/src/english.rs`).

## Build

Rust stable is required on both platforms.

**macOS 13+** (Command Line Tools are enough; Xcode is not needed):

```sh
./macos/build.sh            # target/macos/TBitKey.app for this Mac
./macos/build.sh universal  # arm64 + x86_64 (rustup target add x86_64-apple-darwin aarch64-apple-darwin)
./macos/package.sh          # target/macos/TBitKey-<version>-macOS.dmg
```

**Windows 10/11:**

```powershell
cargo build --release -p tbitkey-win          # target\release\TBitKey.exe
windows\installer\build-msi.ps1 -Version 1.0.0 -Arch x64 `
    -Exe target\release\TBitKey.exe -Out target\TBitKey.msi   # needs the .NET SDK (installs WiX 5)
```

Icon, manifest and version info are embedded by `windows/build.rs` (needs `rc.exe`, so only on a Windows host). Cross-checking from macOS works with `cargo clippy -p tbitkey-win --target x86_64-pc-windows-msvc`.

**CLI and tests:**

```sh
cargo test --workspace
cargo run -p tbitkey-cli -- type "Vieetj Nam "          # Việt Nam
cargo run -p tbitkey-cli -- type -m vni "Vie65t Nam "
cargo run -p tbitkey-cli -- convert --from tcvn3 --to unicode < in.txt
cargo run --release -p tbitkey-cli -- bench
```

## Configuration files

Both apps share one format ([shared/config-schema.json](../shared/config-schema.json)):

- macOS: `~/Library/Application Support/TBitKey/config.json` and `macros.txt`
- Windows: `%APPDATA%\TBitKey\config.json` and `macros.txt`

## Icons

All icons come from [tools/icon/tbit-source.png](../tools/icon/tbit-source.png):

```sh
swiftc -O tools/icon/make-icons.swift -o /tmp/mkicon && /tmp/mkicon   # run from the repo root, on macOS
```

It writes the app icons (`AppIcon.icns`, `TBitKey.ico`), the menu bar and tray icons with V/E, and the Windows About artwork (`about.rgba`, raw RGBA so the app needs no PNG decoder).

## Releasing

1. Set `version` in `Cargo.toml` (for example `1.0.0` or `1.0.0-rc.2`) and, optionally, add `docs/release-notes/<version>.md`.
2. Push to `master` and wait for CI to pass (it also builds both MSIs).
3. Tag and push: `git tag -a v1.0.0 -m "TBitKey 1.0.0" && git push origin v1.0.0`.

[release.yml](../.github/workflows/release.yml) builds the universal `.dmg`, the x64/ARM64 `.msi` and portable `.zip` files, writes `SHA256SUMS.txt` and publishes the release. Release candidates (`-rc.N`) and final versions are published as the latest release; `-alpha`, `-beta` and `-dev` versions as pre-releases. In-app updates offer pre-releases only to users who run one. Release builds get the update-check URL of this repository.

Signing runs only when these repository secrets exist:

- **macOS, stable signature (free):** `MACOS_SIGNING_P12` (base64) and `MACOS_SIGNING_PASSWORD`, from `macos/make-signing-cert.sh` (see below).
- **macOS, Developer ID:** `MACOS_CERT_P12` (base64), `MACOS_CERT_PASSWORD`, `MACOS_DEVELOPER_ID`; for notarization also `NOTARY_KEY_P8` (base64), `NOTARY_KEY_ID`, `NOTARY_ISSUER`. Takes precedence over the self-signed certificate.
- **Windows:** `WINDOWS_CERT_PFX` (base64), `WINDOWS_CERT_PASSWORD`.

Without them the builds are unsigned (macOS: ad-hoc only), and Gatekeeper and SmartScreen warn on first launch; the release job then adds a warning to the run. [macos/install.sh](../macos/install.sh) installs without the Gatekeeper prompt in the meantime.

### Removing the macOS "could not verify … free of malware" warning

Only a Developer ID signature plus Apple notarization removes it:

1. Join the [Apple Developer Program](https://developer.apple.com/programs/) (paid, yearly).
2. In *Certificates, Identifiers & Profiles* create a **Developer ID Application** certificate, install it in Keychain Access, then export it with its private key as a `.p12` file.
3. In *App Store Connect → Users and Access → Integrations → App Store Connect API* create a key with the *Developer* role; download the `.p8` and note the key ID and issuer ID.
4. Add the repository secrets (*Settings → Secrets and variables → Actions*):
   - `MACOS_CERT_P12`: `base64 -i cert.p12 | pbcopy`
   - `MACOS_CERT_PASSWORD`: the `.p12` export password
   - `MACOS_DEVELOPER_ID`: the identity, for example `Developer ID Application: Your Name (TEAMID)`
   - `NOTARY_KEY_P8`: `base64 -i AuthKey_XXXX.p8 | pbcopy`; `NOTARY_KEY_ID`; `NOTARY_ISSUER`
5. Tag a release. `package.sh` signs with the hardened runtime, notarizes the DMG and staples the ticket.

### Keeping the Accessibility permission across updates

An ad-hoc signature changes with every build, so macOS treats each update as a different app: the old Accessibility entry still shows as enabled but no longer applies. Signing every release with the same certificate fixes this, and a self-signed one is enough (it does not remove the Gatekeeper warning on first install):

1. Run `./macos/make-signing-cert.sh` once. It writes `~/.tbitkey-signing/` (certificate with private key, password, base64 copy). Keep that folder private and backed up: a new certificate makes every user grant the permission once more.
2. Add the repository secrets `MACOS_SIGNING_P12` (`pbcopy < ~/.tbitkey-signing/signing.p12.base64`) and `MACOS_SIGNING_PASSWORD` (`pbcopy < ~/.tbitkey-signing/password.txt`).
3. Release builds are then signed as "TBitKey Signing"; the workflow warns when a macOS build falls back to ad-hoc signing.

Certificate-signed builds also install updates by themselves (after about two minutes without input). When the app starts without a working permission, it resets its own entry (`tccutil reset Accessibility app.tbitkey.mac`) and asks again, so users only switch it on.

## Platform notes

- **macOS hook:** runs on its own thread. Text is posted with a letter key that is not physically held (press-and-hold would otherwise swallow it), with short pauses between Backspaces and text (longer in terminals). The receiving app is taken from each event's target process, so Spotlight and Raycast panels are recognised.
- **Windows hook:** keys are not modified when the foreground app is elevated and TBitKey is not, because Windows (UIPI) would drop the injected input.

## Roadmap

- IMK (macOS) and TSF (Windows) input-method modes as alternatives to the global hook.
- Linux (Fcitx5 / IBus) on the same core.
- VPS charset (needs a verifiable table).
