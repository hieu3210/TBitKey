<p align="center">
  <img src="docs/images/icon.png" width="128" alt="TBitKey">
</p>

<h1 align="center">TBitKey</h1>

<p align="center">
  <b>Bộ gõ tiếng Việt nhanh, gọn, nhẹ cho macOS và Windows</b><br>
  <i>A fast, small, light Vietnamese keyboard for macOS and Windows</i>
</p>

<p align="center">
  <a href="https://github.com/hieu3210/TBitKey/releases"><b>⬇ Tải về / Download</b></a> ·
  <a href="#tiếng-việt">Tiếng Việt</a> · <a href="#english">English</a>
</p>

---

## Tiếng Việt

TBitKey là bộ gõ tiếng Việt miễn phí, mã nguồn mở. Gọn nhẹ, không cần cài thêm gì, chạy ngầm trên thanh menu (macOS) hoặc khay hệ thống (Windows). Biểu tượng chip hiện chữ **V** khi gõ tiếng Việt và **E** khi gõ tiếng Anh.

<p align="center"><img src="docs/images/settings-typing-vi.png" width="640" alt="Cửa sổ Cài đặt"></p>

### Tính năng

- **Đủ kiểu gõ:** Telex, Telex giản lược, VNI, VIQR.
- **Gõ dấu tự do:** gõ dấu ở đâu trong từ cũng được (`vieetj`, `vieejt`, `viejet` → *việt*). Gõ lặp để bỏ dấu (`ss` → *s*, `aaa` → *aa*); `z` (Telex) hoặc `0` (VNI) để xóa dấu.
- **Đặt dấu kiểu cũ hoặc kiểu mới:** *hòa, thủy* hoặc *hoà, thuỷ*.
- **Tự nhận biết tiếng Anh:** gõ `window`, `class`, `user`, `test`, `Download`, `photo`, `data`, `coffee`… vẫn ra đúng chữ tiếng Anh, không cần tắt bộ gõ.
- **Gõ ổn định trong mọi ứng dụng:** gõ nhanh không mất chữ; không lỗi khi ô nhập tự gợi ý (thanh địa chỉ Chrome/Safari/Edge/Cốc Cốc, Spotlight, Raycast, Excel); chạy tốt trong Terminal và trình soạn thảo mã.
- **Bảng mã:** Unicode dựng sẵn, Unicode tổ hợp, TCVN3 (ABC), VNI Windows, VIQR, VISCII, Windows CP1258. Có công cụ chuyển mã văn bản và chuyển mã clipboard.
- **Gõ tắt:** `vn` → *Việt Nam*, `hcm` → *Thành phố Hồ Chí Minh*; viết hoa theo cách gõ (`VN` → *VIỆT NAM*). Nhập/xuất danh sách gõ tắt ra tệp văn bản.
- **Gõ emoji bằng ký hiệu (tùy chọn):** gõ `:)` rồi dấu cách thành 🙂, `<3` → ❤️, `:skull:` → 💀, `:haha:` → 😆, `:camon:` → 🙏… Có sẵn hơn 70 mã quen thuộc (biểu tượng cảm xúc kiểu cũ, mã `:tên:` và mã tiếng Việt); thêm, sửa, xóa trong trang *Emoji*. Những kiểu cười như `:))`, `=))`, `:v` vẫn giữ nguyên là chữ.
- **Nhớ Việt/Anh cho từng ứng dụng** và danh sách ứng dụng luôn gõ tiếng Anh (Terminal…).
- **Chơi game không bị W thành Ư:** tự gõ tiếng Anh khi đang chạy game toàn màn hình (Windows), và tùy chọn tắt “w → ư” khi gõ riêng chữ `w` (`uw`, `ow`, `aw` vẫn dùng được).
- **Giao diện tiếng Việt và tiếng Anh**, theo ngôn ngữ máy hoặc tự chọn.
- **Cập nhật ngay trong ứng dụng:** khi có bản mới, bấm **Cập nhật** trong menu hoặc mục *Giới thiệu*; TBitKey tự tải từ GitHub, kiểm tra tính toàn vẹn (SHA-256) rồi cài và mở lại. Tắt được việc tự kiểm tra.
- **Riêng tư:** không thu thập dữ liệu, không gửi gì ra ngoài; chỉ kết nối GitHub khi kiểm tra phiên bản mới.

### Cài đặt

Tải tệp phù hợp ở trang [Releases](https://github.com/hieu3210/TBitKey/releases).

**macOS 13 Ventura trở lên** (chip Apple và Intel)

> [!IMPORTANT]
> **Về cảnh báo "Apple không thể xác minh TBitKey không chứa phần mềm độc hại":** TBitKey chưa được ký bằng chứng chỉ nhà phát triển trả phí của Apple (Developer ID) và chưa được Apple công chứng (notarize). Vì vậy macOS hiện cảnh báo này với **mọi** ứng dụng tải từ trình duyệt mà chưa công chứng; cảnh báo không có nghĩa TBitKey đã bị phát hiện chứa mã độc. TBitKey là mã nguồn mở, mỗi bản phát hành được GitHub Actions build tự động từ mã nguồn công khai, kèm tệp `SHA256SUMS.txt` để kiểm tra. Chọn một trong hai cách cài dưới đây.

**Cách 1: cài bằng một dòng lệnh (khuyên dùng, không hiện cảnh báo).** Mở **Terminal** và dán:

```sh
curl -fsSL https://raw.githubusercontent.com/hieu3210/TBitKey/master/macos/install.sh | sh
```

Lệnh này tải bản mới nhất từ trang Releases, kiểm tra mã SHA-256, chép **TBitKey** vào **Applications** rồi mở lên. Bạn có thể [đọc nội dung script](macos/install.sh) trước khi chạy. Chạy lại lệnh này bất cứ lúc nào để cập nhật.

**Cách 2: cài từ tệp `.dmg`.** Tải `TBitKey-…-macOS.dmg`, mở ra và kéo **TBitKey** vào **Applications**. Lần mở đầu tiên:
1. Mở TBitKey. macOS báo *"Apple không thể xác minh…"*: bấm **Xong** (đừng bấm *Chuyển vào Thùng rác*).
2. Vào **Cài đặt hệ thống → Quyền riêng tư & Bảo mật**, kéo xuống mục **Bảo mật**, bấm **Vẫn mở** cạnh dòng *"TBitKey đã bị chặn…"*, nhập mật khẩu máy, rồi bấm **Mở**. Nút này chỉ hiện trong khoảng một giờ sau lần mở bị chặn; nếu không thấy, hãy mở TBitKey lại một lần.
3. Từ macOS 15 Sequoia, cách *chuột phải → Mở* không còn bỏ qua được cảnh báo; hãy dùng bước 2. Nếu vẫn không mở được, chạy lệnh sau trong Terminal rồi mở lại:
   ```sh
   xattr -dr com.apple.quarantine /Applications/TBitKey.app
   ```

**Sau khi cài:** cấp quyền tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**: bật **TBitKey**. Bộ gõ hoạt động ngay, không cần khởi động lại. Các bản cập nhật sau đó (từ menu TBitKey hoặc bằng lệnh ở Cách 1) không hiện lại cảnh báo trên.

**Windows 10 và 11:** tệp `TBitKey-…-windows-x64-setup.exe` (hoặc `…-arm64-setup.exe` cho máy chạy chip ARM). Bản `.msi` tương ứng cũng dùng được.
1. Mở tệp `setup.exe` (hoặc `.msi`). Không cần quyền Administrator.
2. Nếu Windows SmartScreen cảnh báo, bấm **More info → Run anyway**.
3. TBitKey tự chạy sau khi cài và có trong menu Start.

Muốn dùng không cần cài đặt thì tải bản `…-portable.zip`, giải nén và chạy `TBitKey.exe`.

> Nên tắt các bộ gõ tiếng Việt khác (Unikey, EVKey, OpenKey, bộ gõ tiếng Việt có sẵn của macOS/Windows) để tránh hai bộ gõ cùng xử lý một phím.

### Sử dụng

- **Chuyển Việt/Anh:** nhấn **Ctrl + Shift** (⌃⇧ trên macOS), hoặc bấm vào biểu tượng (Windows: chuột trái). Có thể đổi sang Alt + Shift, Ctrl + Space hoặc Alt + Z.
- **Menu:** bấm vào biểu tượng (Windows: chuột phải) để bật/tắt gõ tiếng Việt, đổi kiểu gõ, bảng mã, bật/tắt các tùy chọn, chuyển mã clipboard, mở **Cài đặt…**, **Giới thiệu…** và **Kiểm tra cập nhật…**. Menu giống nhau trên macOS và Windows.
- **Gõ thử:** trang *Kiểu gõ* trong Cài đặt có ô gõ thử để xem kết quả ngay.

**Bảng gõ nhanh**

| Kết quả | Telex | VNI |
|---|---|---|
| sắc, huyền, hỏi, ngã, nặng | `s` `f` `r` `x` `j` | `1` `2` `3` `4` `5` |
| xóa dấu | `z` | `0` |
| â ê ô | `aa` `ee` `oo` | `a6` `e6` `o6` |
| ă | `aw` | `a8` |
| ơ ư | `ow` `uw` (hoặc `w`) | `o7` `u7` |
| đ | `dd` | `d9` |

Ví dụ: `Tieengs Vieetj` → *Tiếng Việt*, `dduowngf` → *đường*, `Vie65t Nam` (VNI) → *Việt Nam*.

### Khắc phục sự cố

- **Không gõ được tiếng Việt (macOS):** kiểm tra TBitKey đã được bật trong *Trợ năng*. Nếu macOS hỏi lại quyền (ví dụ sau khi cập nhật từ bản cũ), chỉ cần bật lại TBitKey trong danh sách: TBitKey tự xóa mục cũ không còn hiệu lực, không cần xóa rồi thêm lại bằng tay. Từ bản 1.0.0-rc.5, các bản cập nhật giữ nguyên quyền này.
- **Tạm thời không gõ được ở mọi nơi (macOS):** một ứng dụng đang bật *Secure Input* (thường là ô nhập mật khẩu đang mở). TBitKey báo trong menu; đóng ô mật khẩu hoặc ứng dụng đó là gõ lại được.
- **Không gõ được vào ứng dụng chạy quyền Administrator (Windows):** Windows không cho phần mềm thường gửi phím vào ứng dụng quyền cao hơn. Hãy chạy TBitKey bằng *Run as administrator* khi cần gõ vào các ứng dụng đó.
- **Trong game, phím W thành Ư:** trên Windows, TBitKey tự gõ tiếng Anh khi game chạy toàn màn hình (tắt được trong trang *Ứng dụng*). Game chạy cửa sổ thì thêm game vào danh sách *luôn gõ tiếng Anh*, hoặc tắt tùy chọn *Gõ w thành ư* trong trang *Kiểu gõ*.
- **Một ứng dụng hay gõ sai:** thêm ứng dụng đó vào danh sách *luôn gõ tiếng Anh* trong trang *Ứng dụng*, và [báo lỗi](https://github.com/hieu3210/TBitKey/issues) kèm tên ứng dụng và ví dụ gõ.
- **Cần gõ đúng một từ tiếng Anh bị đổi thành tiếng Việt:** gõ lặp phím dấu để bỏ dấu (ví dụ `buss` → *bus*), hoặc chuyển sang chế độ E.

---

## English

TBitKey is a free, open-source Vietnamese keyboard for macOS and Windows. It lives in the menu bar or system tray; its chip icon shows **V** for Vietnamese and **E** for English.

**Features:** Telex, Simple Telex, VNI and VIQR; tones typed anywhere in a word; traditional or new tone placement; English words left as typed (`window`, `class`, `Download`, `photo`, `data`); reliable fast typing, including fields with inline suggestions (browser address bars, Spotlight, Raycast, Excel) and terminals; Unicode, TCVN3, VNI Windows, VIQR, VISCII and CP1258 with a text and clipboard converter; text expansion; optional emoji shortcodes (`:)` → 🙂, `:fire:` → 🔥, editable list); automatic English mode for full-screen games on Windows and an option to keep a lone `w` as `w`; per-app Vietnamese/English memory; Vietnamese and English interface; one-click in-app updates from GitHub (SHA-256 verified); no data collection.

**Install:** download from [Releases](https://github.com/hieu3210/TBitKey/releases).
- **macOS 13+:** TBitKey is not yet signed with an Apple Developer ID or notarized, so macOS says *"Apple could not verify TBitKey is free of malware"*, as it does for every non-notarized app downloaded in a browser. This is not a malware detection: TBitKey is open source, every release is built by GitHub Actions from the public code and ships with `SHA256SUMS.txt`.
  - **Recommended:** install from Terminal (no warning; downloads the newest release, verifies SHA-256, copies it to Applications; [read the script](macos/install.sh)):
    ```sh
    curl -fsSL https://raw.githubusercontent.com/hieu3210/TBitKey/master/macos/install.sh | sh
    ```
  - **Or** open the `.dmg` and drag TBitKey to Applications. On first launch press **Done**, then go to *System Settings → Privacy & Security*, click **Open Anyway** next to "TBitKey was blocked", enter your password and click **Open**. (Since macOS 15, right-click → Open no longer bypasses the check.) If that fails, run `xattr -dr com.apple.quarantine /Applications/TBitKey.app`.
  - Then enable TBitKey under *Privacy & Security → Accessibility*. Later updates (from the TBitKey menu or the command above) do not show the warning again.
- **Windows 10/11:** run `…-setup.exe` or the `.msi` (x64 or ARM64; no admin rights needed), or unzip the portable build.

**Use:** press **Ctrl + Shift** (⌃⇧ on macOS) to switch between Vietnamese and English. Click the icon (right-click on Windows) for input method, charset and **Settings…**.

**Troubleshooting:** if macOS asks for Accessibility access again (after updating from an older build), just switch TBitKey on; it clears its outdated entry itself. From 1.0.0-rc.5 on, updates keep the permission. If no app accepts Vietnamese, another app has Secure Input on (an open password field). On Windows, run TBitKey as administrator to type into elevated apps. Report problems at [Issues](https://github.com/hieu3210/TBitKey/issues).

---

## Giấy phép / License

TBitKey is free software under the GNU General Public License v3.0 or later. See [LICENSE](LICENSE). Building from source: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

TBitKey learns from the Vietnamese input method community: UniKey, OpenKey, GoTiengViet, EVKey, XKey, PHTV, Gõ Nhanh, VnKey, GoxKey, GMKeyboard and bamboo.
