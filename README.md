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
- **Nhẹ:** lõi chỉ ~0,9 µs mỗi phím; ứng dụng macOS ~0,7 MB.

### Phím chuyển Việt/Anh
Mặc định **Ctrl + Shift** (⌃⇧ trên macOS). Có thể đổi sang Alt + Shift, Ctrl + Space hoặc Alt + Z.

### Cài đặt và build

**macOS 13 trở lên**
```sh
./macos/build.sh            # tạo target/macos/TBitKey.app
open target/macos/TBitKey.app
```
Lần đầu chạy, cấp quyền tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**. Build chỉ cần Rust và Command Line Tools (không cần Xcode).

**Windows 10/11**
```sh
cargo build --release -p tbitkey-win   # target\release\TBitKey.exe
```
TBitKey chạy ở khay hệ thống. Bấm chuột trái vào biểu tượng **V/E** để chuyển Việt/Anh, bấm chuột phải để mở menu và mục **Cài đặt…** (cửa sổ Slint kiểu Fluent, song ngữ). Để gõ được vào ứng dụng chạy quyền Administrator, hãy chạy TBitKey bằng quyền Administrator.

**Công cụ dòng lệnh**
```sh
cargo run -p tbitkey-cli -- type "Vieetj Nam"                      # Việt Nam
cargo run -p tbitkey-cli -- type -m vni "Vie65t Nam"
cargo run -p tbitkey-cli -- convert --from tcvn3 --to unicode < in.txt
```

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

### Build
- **macOS:** run `./macos/build.sh`, then open `target/macos/TBitKey.app` and grant Accessibility access.
- **Windows:** run `cargo build --release -p tbitkey-win`.
- **Tests:** run `cargo test --workspace`.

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
| M5 | Ký số/notarize, tự cập nhật (Sparkle/WinSparkle), bộ cài .dmg/.msi | ⏳ |
| Sau 1.0 | Chế độ IMK (macOS) và TSF (Windows), Linux (Fcitx5/IBus) | ⏳ |

## Giấy phép / License

GPL-3.0-or-later. See [LICENSE](LICENSE).

TBitKey learns from the Vietnamese input method community, including UniKey, OpenKey, GoTiengViet, EVKey, XKey, PHTV, Gõ Nhanh, VnKey, GoxKey and bamboo.
