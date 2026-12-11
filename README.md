# TBitKey

**Bộ gõ tiếng Việt nhanh, gọn, nhẹ cho macOS và Windows** · *A fast, small, light Vietnamese keyboard for macOS and Windows*

[Tiếng Việt](#tiếng-việt) · [English](#english)

---

## Tiếng Việt

### Tính năng
- **Kiểu gõ:** Telex, Telex giản lược, VNI, VIQR.
- **Gõ dấu tự do:** gõ dấu ở bất kỳ đâu trong từ (`vieejt`, `viejet`, `vieetj` → *việt*); hoàn tác bằng cách gõ lặp (`ss` → *s*, `aaa` → *aa*, `ww` → *w*); `z` / `0` để xóa dấu.
- **Đặt dấu kiểu cũ hoặc kiểu mới:** *hòa, thủy* ↔ *hoà, thuỷ*.
- **Tự nhận biết tiếng Anh:** những từ không thể là tiếng Việt được giữ nguyên (`window`, `class`, `terminal`).
- **Bảng mã:** Unicode dựng sẵn, Unicode tổ hợp, TCVN3 (ABC), VNI Windows, VIQR, VISCII, Windows CP1258; có công cụ chuyển mã văn bản và clipboard.
- **Sửa lỗi gợi ý trên thanh địa chỉ trình duyệt** (Chrome, Edge, Safari, Firefox, Cốc Cốc…): không mất chữ khi trình duyệt tự gợi ý trong lúc gõ dấu.
- **Gõ tắt:** `vn` → *Việt Nam*, viết hoa theo cách gõ (`VN` → *VIỆT NAM*); nhập/xuất tệp `từ_tắt<TAB>nội_dung`.
- **Nhớ chế độ Việt/Anh cho từng ứng dụng**, danh sách ứng dụng luôn gõ tiếng Anh.
- **Giao diện song ngữ Việt/Anh**, theo ngôn ngữ hệ thống hoặc tự chọn.
- **Tự kiểm tra bản mới** (bản phát hành): báo trong menu và trang Giới thiệu, bấm để tải về; tắt được.
- **Nhẹ:** lõi chỉ ~0,9 µs mỗi phím; bộ cài macOS (.dmg) ~0,8 MB.

### Phím chuyển Việt/Anh
Mặc định **Ctrl + Shift** (⌃⇧ trên macOS). Có thể đổi sang Alt + Shift, Ctrl + Space hoặc Alt + Z.

### Cài đặt và build

**macOS 13 trở lên**
```sh
./macos/build.sh            # tạo target/macos/TBitKey.app (thêm "universal" cho arm64 + x86_64)
open target/macos/TBitKey.app
./macos/package.sh          # đóng gói target/macos/TBitKey-<phiên bản>-macOS.dmg
```
Lần đầu chạy, cấp quyền tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**. Build chỉ cần Rust và Command Line Tools (không cần Xcode).

**Windows 10/11**
```sh
cargo build --release -p tbitkey-win   # target\release\TBitKey.exe
```
Bộ cài `.msi` (cài cho người dùng hiện tại, không cần quyền Administrator) được build bằng WiX v5 từ [windows/installer/TBitKey.wxs](windows/installer/TBitKey.wxs); lệnh mẫu nằm ở đầu tệp.
TBitKey chạy ở khay hệ thống. Bấm chuột trái vào biểu tượng **V/E** để chuyển Việt/Anh, bấm chuột phải để mở menu và mục **Cài đặt…** (cửa sổ Slint kiểu Fluent, song ngữ). Để gõ được vào ứng dụng chạy quyền Administrator, hãy chạy TBitKey bằng quyền Administrator.

**Công cụ dòng lệnh**
```sh
cargo run -p tbitkey-cli -- type "Vieetj Nam"                      # Việt Nam
cargo run -p tbitkey-cli -- type -m vni "Vie65t Nam"
cargo run -p tbitkey-cli -- convert --from tcvn3 --to unicode < in.txt
```

### Phát hành
Đẩy tag trùng phiên bản trong `Cargo.toml` (ví dụ `git tag v0.2.0 && git push origin v0.2.0`). Workflow [release.yml](.github/workflows/release.yml) sẽ build và tạo một bản nháp GitHub Release gồm:
- `.dmg` cho macOS (universal);
- `.msi` và `.zip` bản portable cho Windows x64 và ARM64;
- tệp `SHA256SUMS.txt`.

Bản phát hành có sẵn địa chỉ kiểm tra cập nhật trỏ tới chính repository này.

Ký số chỉ chạy khi repository có các secret sau:
- **macOS:** `MACOS_CERT_P12` (base64), `MACOS_CERT_PASSWORD`, `MACOS_DEVELOPER_ID`. Thêm `NOTARY_KEY_P8` (base64), `NOTARY_KEY_ID`, `NOTARY_ISSUER` để notarize bằng App Store Connect API key.
- **Windows:** `WINDOWS_CERT_PFX` (base64), `WINDOWS_CERT_PASSWORD`.

Thiếu secret thì bản build vẫn được tạo nhưng không ký. Khi đó macOS Gatekeeper và Windows SmartScreen sẽ cảnh báo lúc mở.

Mọi icon (ứng dụng, menu bar/khay hệ thống có chữ V/E, logo trong Cài đặt) được tạo từ ảnh chip TBit [tools/icon/tbit-source.png](tools/icon/tbit-source.png) bằng [tools/icon/make-icons.swift](tools/icon/make-icons.swift).

### Cấu hình
macOS và Windows dùng chung định dạng ([shared/config-schema.json](shared/config-schema.json)):
- macOS: `~/Library/Application Support/TBitKey/config.json` và `macros.txt`
- Windows: `%APPDATA%\TBitKey\config.json` và `macros.txt`

---

## English

### Features
- **Input methods:** Telex, Simple Telex, VNI, VIQR.
- **Free tone placement:** type the tone anywhere in the word. Repeat a key to undo it (`ss`, `aaa`, `ww`). Use `z` / `0` to remove a tone.
- **Traditional or new tone placement:** *hòa, thủy* or *hoà, thuỷ*.
- **English detection:** words that cannot be Vietnamese are left as typed.
- **Charsets:** Unicode (precomposed and combining), TCVN3 (ABC), VNI Windows, VIQR, VISCII and Windows CP1258, with a text and clipboard converter.
- **Browser address-bar fix:** accents no longer clash with inline URL suggestions.
- **Text expansion** that follows the case you type, with import and export.
- **Per-app Vietnamese/English memory** and an exclusion list.
- **Bilingual UI** in Vietnamese and English.
- **Update check** in release builds (menu and About page, can be turned off).

### Build
- **macOS:** run `./macos/build.sh`, then open `target/macos/TBitKey.app` and grant Accessibility access. `./macos/package.sh` makes the `.dmg`.
- **Windows:** run `cargo build --release -p tbitkey-win`. The per-user MSI is built with WiX v5 from `windows/installer/TBitKey.wxs`.
- **Tests:** run `cargo test --workspace`.

### Release
Push a tag that matches the `Cargo.toml` version (for example `v0.2.0`). `release.yml` builds and drafts a GitHub release containing:
- the macOS `.dmg`;
- Windows `.msi` installers and portable `.zip` files for x64 and ARM64;
- `SHA256SUMS.txt`.

Signing and notarization run only when the secrets listed in the Vietnamese section are set.

---

## Kiến trúc / Architecture

```
core/      Rust engine: syllable model, input methods, spell rules, charsets, macros, C ABI
  include/tbitkey.h   C header used by the macOS app (and any future adapter)
cli/       `tbk`: type, convert, bench
macos/     SwiftUI menu-bar app + CGEventTap hook (links libtbitkey_core.a)
windows/   Rust Win32 app: WH_KEYBOARD_LL hook, SendInput, tray menu, Slint settings window (ui/settings.slint)
shared/    i18n (vi.json, en.json) and the shared config schema
```

All Vietnamese logic lives in `core`. A platform adapter only forwards keys and then does one of two things:
- **PassThrough:** lets the key through unchanged.
- **Replace:** sends *n* × Backspace followed by the new text.

The engine keeps the raw keys of the current word and re-renders the word on every key. This keeps tone placement, undo and English restore consistent.

## Lộ trình / Roadmap

| Mốc | Nội dung | Trạng thái |
|---|---|---|
| M0 | Workspace, giấy phép, CI | ✅ |
| M1 | Lõi Rust: Telex/VNI/VIQR, đặt dấu, chính tả, bảng mã, gõ tắt, FFI | ✅ |
| M2 | macOS: menu bar, CGEventTap, Cài đặt SwiftUI song ngữ | ✅ build được, cần kiểm thử trên nhiều ứng dụng |
| M3 | Windows: hook, SendInput, khay hệ thống, menu song ngữ | ✅ biên dịch được, cần kiểm thử trên Windows |
| M4 | Cửa sổ Cài đặt cho Windows (Slint), sửa lỗi gợi ý trình duyệt, thêm bảng mã VISCII/CP1258 | ✅ biên dịch được; VPS chưa làm (chưa có bảng mã đối chiếu được) |
| M5 | Icon, bộ cài .dmg/.msi, ký số/notarize trong CI, kiểm tra bản mới, workflow phát hành | ✅ .dmg đã thử; .msi, ký số và kiểm tra cập nhật chưa chạy thật (cần CI Windows và chứng thư số) |
| Sau 1.0 | Chế độ IMK (macOS) và TSF (Windows), Linux (Fcitx5/IBus) | ⏳ |

## Giấy phép / License

GPL-3.0-or-later. See [LICENSE](LICENSE).

TBitKey learns from the Vietnamese input method community, including UniKey, OpenKey, GoTiengViet, EVKey, XKey, PHTV, Gõ Nhanh, VnKey, GoxKey and bamboo.
