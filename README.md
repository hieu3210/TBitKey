<p align="center">
  <img src="docs/images/icon.png" width="112" alt="TBitKey">
</p>

<h1 align="center">TBitKey</h1>

<p align="center">
  <b>Bộ gõ tiếng Việt nhanh, gọn, nhẹ cho macOS và Windows</b><br>
  <i>A fast, light Vietnamese keyboard for macOS and Windows</i>
</p>

<p align="center">
  <a href="https://github.com/hieu3210/TBitKey/releases/latest"><b>⬇ Tải bản mới nhất / Download</b></a> ·
  <a href="#tiếng-việt">Tiếng Việt</a> · <a href="#english">English</a> ·
  <a href="https://tbit.vn/tbitkey/">🌐 Trang chủ / Website</a>
</p>

<p align="center">
  <a href="https://github.com/hieu3210/TBitKey/releases/latest"><img src="https://img.shields.io/github/v/release/hieu3210/TBitKey?label=phi%C3%AAn%20b%E1%BA%A3n&color=2ea44f" alt="Phiên bản"></a>
  <img src="https://img.shields.io/badge/macOS-13%2B-555" alt="macOS 13+">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078d4" alt="Windows 10 | 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="GPL-3.0"></a>
</p>

<p align="center"><sub>Một sản phẩm của <a href="https://tbit.vn">TBit – Công nghệ số Tây Bắc</a> · <a href="https://tbit.vn/dich-vu/">Sản phẩm khác</a></sub></p>

> [!NOTE]
> 🎉 **TBitKey 1.0 – bản chính thức đầu tiên – đã ra mắt (14/12/2026).** [Xem có gì mới](#phiên-bản-10) · [Tải về](https://github.com/hieu3210/TBitKey/releases/latest)<br>
> *TBitKey 1.0, the first stable release, is out.* [What's new](#version-10)

<p align="center"><img src="docs/images/settings-typing-vi.png" width="620" alt="Cửa sổ Cài đặt TBitKey"></p>

---

## Tiếng Việt

TBitKey là bộ gõ tiếng Việt **miễn phí, mã nguồn mở**, chạy trên thanh menu (macOS) hoặc khay hệ thống (Windows). Biểu tượng hiện **V** khi gõ tiếng Việt, **E** khi gõ tiếng Anh.

### Phiên bản 1.0

TBitKey 1.0 là bản chính thức đầu tiên, sau 9 bản thử nghiệm (1.0.0-rc.1 đến rc.9) được dùng và góp ý thực tế trên macOS và Windows. Bản 1.0 có:

- **Nhận biết tiếng Anh dựa trên từ điển:** khoảng 40.000 từ tiếng Anh và 6.600 âm tiết tiếng Việt. Từ tiếng Anh thông dụng không còn bị thêm dấu. Lỡ gõ thêm phím để bỏ dấu (`dowwnload`, `Tassk`) vẫn ra đúng từ. Cả câu tiếng Anh cũng gõ đúng.
- **Từ viết tắt có chữ Đ:** `BDDCL` → *BĐCL*, `GDDDT` → *GDĐT*.
- **Gõ lặp phím không còn thừa chữ:** `Gooogle`, `Faceboook` → *Google*, *Facebook*.
- **Mọi âm tiết tiếng Việt đang dùng đều gõ được:** đã kiểm tra tự động cả 6.600 âm tiết, mỗi âm tiết theo ba cách gõ.
- **Ổn định:** cập nhật tự động không phải cấp lại quyền Trợ năng trên macOS; gõ nhanh không mất chữ trên trình duyệt, Spotlight, Excel, Terminal.

Chi tiết từng bản: [ghi chú phát hành](docs/release-notes/) · [trang Releases](https://github.com/hieu3210/TBitKey/releases).

### Tính năng

- **Telex, Telex giản lược, VNI, VIQR**; gõ dấu ở đâu trong từ cũng được (`vieetj`, `viejet` → *việt*); đặt dấu kiểu cũ (*hòa*) hoặc mới (*hoà*).
- **Tự nhận biết tiếng Anh:** dùng từ điển ~40.000 từ tiếng Anh và ~6.600 âm tiết tiếng Việt: `window`, `Download`, `there`, `horse`, `coffee`, `NASA`… giữ nguyên, cả câu `This is a test` cũng đúng, trong khi `có`, `sẽ`, `thí sinh` vẫn là tiếng Việt. Lỡ gõ thêm phím để bỏ dấu (`dowwnload`, `Tassk`) cũng ra đúng `download`, `Task`.
- **Gõ ổn định ở mọi nơi:** trình duyệt, Spotlight, Raycast, Excel, Terminal, trình soạn thảo code; gõ nhanh không mất chữ.
- **Gõ tắt** (`vn` → *Việt Nam*) và **emoji** (`:)` → 🙂, `<3` → ❤️, `:haha:` → 😆), tự thêm, sửa, xóa được.
- **Bảng mã:** Unicode, TCVN3 (ABC), VNI Windows, VIQR, VISCII, CP1258; chuyển mã văn bản và clipboard.
- **Nhớ Việt/Anh theo từng ứng dụng**; tự gõ tiếng Anh khi chơi game toàn màn hình (Windows).
- **Tự động cập nhật** từ GitHub, có kiểm tra SHA-256. **Không thu thập dữ liệu.**

### Cài đặt

**macOS 13 trở lên** (chip Apple và Intel). Mở **Terminal** và dán lệnh:

```sh
curl -fsSL https://raw.githubusercontent.com/hieu3210/TBitKey/master/macos/install.sh | sh
```

Lệnh tải bản mới nhất, kiểm tra SHA-256, cài vào **Applications** rồi mở TBitKey ([xem script](macos/install.sh)). Sau đó bật **TBitKey** tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**.

<details>
<summary>Cài từ tệp .dmg (macOS sẽ hiện cảnh báo)</summary>

TBitKey chưa được Apple công chứng (cần tài khoản nhà phát triển trả phí), nên khi mở tệp tải từ trình duyệt, macOS báo *"Apple không thể xác minh TBitKey không chứa phần mềm độc hại"*. Đây là cảnh báo chung cho mọi ứng dụng chưa công chứng, không phải phát hiện mã độc: TBitKey là mã nguồn mở, mỗi bản được GitHub Actions build từ mã công khai, kèm `SHA256SUMS.txt`.

1. Tải `TBitKey-…-macOS.dmg`, kéo **TBitKey** vào **Applications** rồi mở. Khi có cảnh báo, bấm **Xong**.
2. Vào **Cài đặt hệ thống → Quyền riêng tư & Bảo mật**, bấm **Vẫn mở** cạnh dòng *"TBitKey đã bị chặn"*, nhập mật khẩu, bấm **Mở**.
3. Nếu vẫn không mở được, chạy `xattr -dr com.apple.quarantine /Applications/TBitKey.app` trong Terminal.

</details>

**Windows 10 và 11.** Tải và chạy `TBitKey-…-windows-x64-setup.exe` (máy chip ARM: `…-arm64-setup.exe`). Không cần quyền Administrator. Nếu SmartScreen cảnh báo, bấm **More info → Run anyway**. Bản không cần cài: `…-portable.zip`.

> Nên tắt các bộ gõ tiếng Việt khác (Unikey, EVKey, OpenKey, bộ gõ có sẵn của hệ điều hành) để tránh hai bộ gõ cùng xử lý một phím.

### Sử dụng

- **Chuyển Việt/Anh:** **Ctrl + Shift** (⌃⇧ trên macOS) hoặc bấm vào biểu tượng (Windows: chuột trái). Đổi được phím tắt trong *Thiết lập chung*.
- **Menu** (Windows: chuột phải vào biểu tượng): kiểu gõ, bảng mã, tùy chọn, chuyển mã clipboard, **Cài đặt…**, **Giới thiệu…**, **Kiểm tra cập nhật…**.
- **Gõ thử:** trang *Kiểu gõ* trong Cài đặt có ô gõ thử, xem kết quả ngay.

| Kết quả | Telex | VNI |
|---|---|---|
| sắc · huyền · hỏi · ngã · nặng | `s` `f` `r` `x` `j` | `1` `2` `3` `4` `5` |
| xóa dấu | `z` | `0` |
| â · ê · ô | `aa` `ee` `oo` | `a6` `e6` `o6` |
| ă · ơ · ư | `aw` `ow` `uw` (hoặc `w`) | `a8` `o7` `u7` |
| đ | `dd` | `d9` |

Ví dụ: `Tieengs Vieetj` → *Tiếng Việt*, `dduowngf` → *đường*. Gõ lặp phím dấu để bỏ dấu: `buss` → *bus*.

### Cập nhật

TBitKey tự kiểm tra bản mới vài giờ một lần và tự cài khi bạn không dùng máy khoảng 2 phút (tắt được trong *Giới thiệu*). Muốn cập nhật ngay: menu → **Kiểm tra cập nhật…**.

### Khắc phục sự cố

<details>
<summary>Không gõ được tiếng Việt trên macOS</summary>

- Kiểm tra TBitKey đã được bật trong **Trợ năng**. Nếu macOS hỏi lại quyền (khi cập nhật từ bản cũ hơn 1.0.0-rc.5), chỉ cần bật lại TBitKey.
- Nếu không gõ được ở mọi nơi: một ứng dụng đang bật *Secure Input* (thường là ô mật khẩu đang mở). TBitKey báo trong menu; đóng ô mật khẩu là gõ lại được.

</details>

<details>
<summary>Không gõ được vào ứng dụng chạy quyền Administrator (Windows)</summary>

Windows không cho phần mềm thường gửi phím vào ứng dụng quyền cao hơn. Chạy TBitKey bằng *Run as administrator* khi cần gõ vào các ứng dụng đó.

</details>

<details>
<summary>Trong game, phím W thành Ư</summary>

Trên Windows, TBitKey tự gõ tiếng Anh khi game chạy toàn màn hình. Với game chạy cửa sổ: thêm game vào danh sách *luôn gõ tiếng Anh* (trang *Ứng dụng*), hoặc tắt *Gõ w thành ư* (trang *Kiểu gõ*).

</details>

<details>
<summary>Một ứng dụng hay gõ sai, hoặc một từ tiếng Anh bị đổi dấu</summary>

Thêm ứng dụng vào danh sách *luôn gõ tiếng Anh*, gõ lặp phím dấu để bỏ dấu, hoặc chuyển sang chế độ E. Hãy [báo lỗi](https://github.com/hieu3210/TBitKey/issues) kèm tên ứng dụng và ví dụ gõ.

</details>

---

## English

TBitKey is a **free, open-source** Vietnamese keyboard that lives in the macOS menu bar or Windows tray. Its icon shows **V** for Vietnamese and **E** for English.

### Version 1.0

TBitKey 1.0 is the first stable release, after nine release candidates tested on macOS and Windows. It brings:

- English detection based on a 40,000-word English dictionary and the 6,600 Vietnamese syllables in use, including whole English sentences.
- A key pressed again to undo a mark no longer comes back at the end of the word (`dowwnload` → *download*).
- Abbreviations keep Đ (`BDDCL` → *BĐCL*).
- Every Vietnamese syllable in use can be typed; each is checked automatically in three typing styles.
- Updates that keep the macOS Accessibility permission.

See the [release notes](docs/release-notes/).

**Features:** Telex, Simple Telex, VNI and VIQR with tones typed anywhere in a word; English words left as typed, using a 40,000-word English dictionary and the 6,600 Vietnamese syllables in use (`window`, `Download`, `there`, whole sentences like `This is a test`), while Vietnamese stays Vietnamese; reliable typing in browsers, Spotlight, Raycast, Excel and terminals; text expansion and emoji shortcodes (`:)` → 🙂); Unicode, TCVN3, VNI Windows, VIQR, VISCII and CP1258 with a clipboard converter; per-app Vietnamese/English memory; English mode for full-screen games on Windows; automatic, SHA-256-verified updates; no data collection.

**Install**
- **macOS 13+:** run in Terminal, then enable TBitKey under *System Settings → Privacy & Security → Accessibility*:
  ```sh
  curl -fsSL https://raw.githubusercontent.com/hieu3210/TBitKey/master/macos/install.sh | sh
  ```
  The `.dmg` also works, but macOS warns that it cannot verify the app (TBitKey is not notarized yet): click **Done**, then **Open Anyway** in *Privacy & Security*.
- **Windows 10/11:** run `…-windows-x64-setup.exe` (or `…-arm64-setup.exe`); no admin rights needed. A portable `.zip` is also available.

**Use:** **Ctrl + Shift** (⌃⇧ on macOS) switches Vietnamese/English. Click the icon (right-click on Windows) for input method, charset, **Settings…**, **About…** and **Check for Updates…**. Updates install automatically when the computer is idle.

**Help:** if macOS asks for Accessibility access again, switch TBitKey on. If nothing accepts Vietnamese on macOS, a password field has Secure Input on. On Windows, run TBitKey as administrator to type into elevated apps. Report problems at [Issues](https://github.com/hieu3210/TBitKey/issues).

---

## Giấy phép / License

GNU General Public License v3.0 or later. See [LICENSE](LICENSE). Build from source: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

TBitKey learns from the Vietnamese input method community: UniKey, OpenKey, GoTiengViet, EVKey, XKey, PHTV, Gõ Nhanh, VnKey, GoxKey, GMKeyboard and bamboo.

Word lists: English from [SCOWL](http://wordlist.aspell.net/) (© Kevin Atkinson and contributors, see [core/data/LICENSE-SCOWL.txt](core/data/LICENSE-SCOWL.txt)); Vietnamese syllables from [hunspell-vi](https://github.com/1ec5/hunspell-vi) (GPL-3.0, Ivan Garcia, Nguyễn Xuân Minh, after Prof. Hồ Ngọc Đức). Details: [core/data/README.md](core/data/README.md).
