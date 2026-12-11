<p align="center">
  <img src="tools/icon/tbit-source.png" width="128" alt="TBitKey">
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
- **Tự nhận biết tiếng Anh:** gõ `window`, `class`, `user`, `test`… vẫn ra đúng chữ tiếng Anh, không cần tắt bộ gõ.
- **Gõ ổn định trong mọi ứng dụng:** gõ nhanh không mất chữ; không lỗi khi ô nhập tự gợi ý (thanh địa chỉ Chrome/Safari/Edge/Cốc Cốc, Spotlight, Raycast, Excel); chạy tốt trong Terminal và trình soạn thảo mã.
- **Bảng mã:** Unicode dựng sẵn, Unicode tổ hợp, TCVN3 (ABC), VNI Windows, VIQR, VISCII, Windows CP1258. Có công cụ chuyển mã văn bản và chuyển mã clipboard.
- **Gõ tắt:** `vn` → *Việt Nam*, `hcm` → *Thành phố Hồ Chí Minh*; viết hoa theo cách gõ (`VN` → *VIỆT NAM*). Nhập/xuất danh sách gõ tắt ra tệp văn bản.
- **Nhớ Việt/Anh cho từng ứng dụng** và danh sách ứng dụng luôn gõ tiếng Anh (Terminal, game…).
- **Giao diện tiếng Việt và tiếng Anh**, theo ngôn ngữ máy hoặc tự chọn.
- **Cập nhật ngay trong ứng dụng:** khi có bản mới, bấm **Cập nhật** trong menu hoặc mục *Giới thiệu*; TBitKey tự tải từ GitHub, kiểm tra tính toàn vẹn (SHA-256) rồi cài và mở lại. Tắt được việc tự kiểm tra.
- **Riêng tư:** không thu thập dữ liệu, không gửi gì ra ngoài; chỉ kết nối GitHub khi kiểm tra phiên bản mới.

### Cài đặt

Tải tệp phù hợp ở trang [Releases](https://github.com/hieu3210/TBitKey/releases).

**macOS 13 Ventura trở lên** (chip Apple và Intel): tệp `TBitKey-…-macOS.dmg`
1. Mở tệp `.dmg`, kéo **TBitKey** vào thư mục **Applications**.
2. Mở TBitKey. Nếu macOS báo không mở được vì chưa xác minh nhà phát triển: vào **Cài đặt hệ thống → Quyền riêng tư & Bảo mật**, bấm **Vẫn mở**.
3. Cấp quyền tại **Cài đặt hệ thống → Quyền riêng tư & Bảo mật → Trợ năng**: bật **TBitKey**. Bộ gõ hoạt động ngay, không cần khởi động lại.

**Windows 10 và 11:** tệp `TBitKey-…-windows-x64.msi`, hoặc `…-arm64.msi` cho máy chạy chip ARM
1. Mở tệp `.msi`. Không cần quyền Administrator.
2. Nếu Windows SmartScreen cảnh báo, bấm **More info → Run anyway**.
3. TBitKey tự chạy sau khi cài và có trong menu Start.

Muốn dùng không cần cài đặt thì tải bản `…-portable.zip`, giải nén và chạy `TBitKey.exe`.

> Nên tắt các bộ gõ tiếng Việt khác (Unikey, EVKey, OpenKey, bộ gõ tiếng Việt có sẵn của macOS/Windows) để tránh hai bộ gõ cùng xử lý một phím.

### Sử dụng

- **Chuyển Việt/Anh:** nhấn **Ctrl + Shift** (⌃⇧ trên macOS), hoặc bấm vào biểu tượng (Windows: chuột trái). Có thể đổi sang Alt + Shift, Ctrl + Space hoặc Alt + Z.
- **Menu:** bấm vào biểu tượng (Windows: chuột phải) để đổi kiểu gõ, bảng mã, chuyển mã clipboard và mở **Cài đặt…**.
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

- **Không gõ được tiếng Việt (macOS):** kiểm tra TBitKey đã được bật trong *Trợ năng*. Sau khi cập nhật lên phiên bản mới, hãy xóa TBitKey khỏi danh sách Trợ năng (nút **−**) rồi thêm lại. TBitKey sẽ báo trong menu khi gặp trường hợp này.
- **Tạm thời không gõ được ở mọi nơi (macOS):** một ứng dụng đang bật *Secure Input* (thường là ô nhập mật khẩu đang mở). TBitKey báo trong menu; đóng ô mật khẩu hoặc ứng dụng đó là gõ lại được.
- **Không gõ được vào ứng dụng chạy quyền Administrator (Windows):** Windows không cho phần mềm thường gửi phím vào ứng dụng quyền cao hơn. Hãy chạy TBitKey bằng *Run as administrator* khi cần gõ vào các ứng dụng đó.
- **Một ứng dụng hay gõ sai:** thêm ứng dụng đó vào danh sách *luôn gõ tiếng Anh* trong trang *Ứng dụng*, và [báo lỗi](https://github.com/hieu3210/TBitKey/issues) kèm tên ứng dụng và ví dụ gõ.
- **Cần gõ đúng một từ tiếng Anh bị đổi thành tiếng Việt:** gõ lặp phím dấu để bỏ dấu (ví dụ `buss` → *bus*), hoặc chuyển sang chế độ E.

---

## English

TBitKey is a free, open-source Vietnamese keyboard for macOS and Windows. It lives in the menu bar or system tray; its chip icon shows **V** for Vietnamese and **E** for English.

**Features:** Telex, Simple Telex, VNI and VIQR; tones typed anywhere in a word; traditional or new tone placement; English words left as typed (`window`, `class`, `user`, `test`); reliable fast typing, including fields with inline suggestions (browser address bars, Spotlight, Raycast, Excel) and terminals; Unicode, TCVN3, VNI Windows, VIQR, VISCII and CP1258 with a text and clipboard converter; text expansion; per-app Vietnamese/English memory; Vietnamese and English interface; one-click in-app updates from GitHub (SHA-256 verified); no data collection.

**Install:** download from [Releases](https://github.com/hieu3210/TBitKey/releases).
- **macOS 13+:** open the `.dmg`, drag TBitKey to Applications, open it (if macOS blocks it, use *System Settings → Privacy & Security → Open Anyway*), then enable TBitKey under *Privacy & Security → Accessibility*.
- **Windows 10/11:** run the `.msi` (x64 or ARM64; no admin rights needed), or unzip the portable build.

**Use:** press **Ctrl + Shift** (⌃⇧ on macOS) to switch between Vietnamese and English. Click the icon (right-click on Windows) for input method, charset and **Settings…**.

**Troubleshooting:** after an update on macOS, remove TBitKey from Accessibility and add it again. If no app accepts Vietnamese, another app has Secure Input on (an open password field). On Windows, run TBitKey as administrator to type into elevated apps. Report problems at [Issues](https://github.com/hieu3210/TBitKey/issues).

---

## Giấy phép / License

TBitKey is free software under the GNU General Public License v3.0 or later. See [LICENSE](LICENSE). Building from source: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

TBitKey learns from the Vietnamese input method community: UniKey, OpenKey, GoTiengViet, EVKey, XKey, PHTV, Gõ Nhanh, VnKey, GoxKey, GMKeyboard and bamboo.
