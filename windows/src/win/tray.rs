//! Tray icon (V/E), its menu, and the hidden window that receives messages.

use super::{wide, App, APP};
use crate::config::Settings;
use std::ptr::{null, null_mut};
use tbitkey_core::{charset, Charset, InputMethod};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::DataExchange::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Memory::*;
use windows_sys::Win32::System::Ole::CF_UNICODETEXT;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const WM_TBK_TRAY: u32 = WM_APP + 1;
pub const WM_TBK_REFRESH: u32 = WM_APP + 2;
pub const WM_TBK_SETTINGS: u32 = WM_APP + 3;
pub const WM_TBK_UPDATE: u32 = WM_APP + 4;
const TIMER_UPDATE_FIRST: usize = 1;
const TIMER_UPDATE: usize = 2;
const TRAY_ID: u32 = 1;

// Menu command ids.
const CMD_TOGGLE: usize = 1;
const CMD_METHOD: usize = 10; // + index
const CMD_CHARSET: usize = 20; // + index
const CMD_MODERN: usize = 30;
const CMD_SPELL: usize = 31;
const CMD_MACRO: usize = 32;
const CMD_BRACKETS: usize = 33;
const CMD_PER_APP: usize = 34;
const CMD_BROWSER: usize = 36;
const CMD_LOGIN: usize = 35;
const CMD_LANG: usize = 40; // + 0 system, 1 vi, 2 en
const CMD_HOTKEY: usize = 50; // + index
const CMD_CLIPBOARD: usize = 60;
const CMD_OPEN_DIR: usize = 61;
const CMD_RELOAD: usize = 62;
const CMD_SETTINGS: usize = 63;
const CMD_UPDATE: usize = 64;
const CMD_QUIT: usize = 99;

pub(crate) const METHODS: [(InputMethod, &str); 4] = [
    (InputMethod::Telex, "method.telex"),
    (InputMethod::SimpleTelex, "method.simple_telex"),
    (InputMethod::Vni, "method.vni"),
    (InputMethod::Viqr, "method.viqr"),
];
pub(crate) const CHARSETS: [(Charset, &str); 7] = [
    (Charset::Unicode, "charset.unicode"),
    (Charset::UnicodeComposite, "charset.unicode_composite"),
    (Charset::Tcvn3, "charset.tcvn3"),
    (Charset::VniWindows, "charset.vni_windows"),
    (Charset::Viqr, "charset.viqr"),
    (Charset::Viscii, "charset.viscii"),
    (Charset::Cp1258, "charset.cp1258"),
];
pub(crate) const HOTKEYS: [(&str, &str); 4] = [
    ("ctrl+shift", "Ctrl + Shift"),
    ("alt+shift", "Alt + Shift"),
    ("ctrl+space", "Ctrl + Space"),
    ("alt+z", "Alt + Z"),
];

static mut TASKBAR_CREATED: u32 = 0;

pub unsafe fn create_window(hinstance: HINSTANCE) -> HWND {
    let class = wide("TBitKeyTray");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance,
        lpszClassName: class.as_ptr(),
        ..std::mem::zeroed()
    };
    RegisterClassW(&wc);
    TASKBAR_CREATED = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());
    CreateWindowExW(
        0,
        class.as_ptr(),
        wide("TBitKey").as_ptr(),
        WS_OVERLAPPED,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        hinstance,
        null(),
    )
}

/// Draws a 32×32 icon with a letter on a rounded colored square.
/// The TBit chip with V/E from the exe's resources (ids 2 and 3), at the
/// small-icon size for the current DPI. Falls back to a drawn letter if the
/// resources are missing (builds made without rc.exe).
unsafe fn tray_icon(vietnamese: bool) -> HICON {
    let id: usize = if vietnamese { 2 } else { 3 };
    let icon = LoadImageW(
        GetModuleHandleW(null()),
        id as *const u16,
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        LR_DEFAULTCOLOR,
    ) as HICON;
    if !icon.is_null() {
        return icon;
    }
    // BGR colors: Vietnamese teal, English gray.
    if vietnamese {
        letter_icon("V", 0x00C0_9020)
    } else {
        letter_icon("E", 0x0070_7070)
    }
}

unsafe fn letter_icon(letter: &str, color: u32) -> HICON {
    const S: i32 = 32;
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = S;
    bmi.bmiHeader.biHeight = -S;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut core::ffi::c_void = null_mut();
    let color_bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    let old = SelectObject(dc, color_bmp);

    let brush = CreateSolidBrush(color);
    let pen = CreatePen(PS_SOLID, 1, color);
    let old_brush = SelectObject(dc, brush);
    let old_pen = SelectObject(dc, pen);
    RoundRect(dc, 0, 0, S, S, 10, 10);
    SelectObject(dc, old_brush);
    SelectObject(dc, old_pen);
    DeleteObject(brush);
    DeleteObject(pen);

    let font = CreateFontW(
        -26,
        0,
        0,
        0,
        FW_BOLD as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET as u32,
        OUT_DEFAULT_PRECIS as u32,
        CLIP_DEFAULT_PRECIS as u32,
        CLEARTYPE_QUALITY as u32,
        (DEFAULT_PITCH | FF_SWISS) as u32,
        wide("Segoe UI").as_ptr(),
    );
    let old_font = SelectObject(dc, font);
    SetBkMode(dc, TRANSPARENT as i32);
    SetTextColor(dc, 0x00FF_FFFF);
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: S,
        bottom: S,
    };
    let mut text: Vec<u16> = letter.encode_utf16().collect();
    DrawTextW(
        dc,
        text.as_mut_ptr(),
        text.len() as i32,
        &mut rc,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    SelectObject(dc, old_font);
    DeleteObject(font);

    // Make the corners transparent: pixels never painted stay 0; set alpha 255 elsewhere.
    let px = std::slice::from_raw_parts_mut(bits as *mut u32, (S * S) as usize);
    for p in px.iter_mut() {
        if *p != 0 {
            *p |= 0xFF00_0000;
        }
    }
    SelectObject(dc, old);
    let mask = CreateBitmap(S, S, 1, 1, null());
    let info = ICONINFO {
        fIcon: TRUE,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color_bmp,
    };
    let icon = CreateIconIndirect(&info);
    DeleteObject(mask);
    DeleteObject(color_bmp);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
    icon
}

fn fill_tip(dst: &mut [u16], s: &str) {
    for (i, u) in s.encode_utf16().take(dst.len() - 1).enumerate() {
        dst[i] = u;
    }
}

unsafe fn notify(hwnd: HWND, action: NOTIFY_ICON_MESSAGE) {
    let (enabled, tip) = APP.with(|c| {
        let g = c.borrow();
        let app = g.as_ref().unwrap();
        let mode = if app.settings.enabled {
            app.lang.t("menu.vietnamese")
        } else {
            app.lang.t("menu.english")
        };
        let method = METHODS
            .iter()
            .find(|m| m.0 == app.settings.method())
            .map(|m| app.lang.t(m.1))
            .unwrap_or_default();
        let hk = HOTKEYS
            .iter()
            .find(|h| h.0 == app.settings.hotkey)
            .map(|h| h.1)
            .unwrap_or("");
        let hint = app.lang.t1("menu.switch_hint", hk);
        (
            app.settings.enabled,
            format!("TBitKey — {mode} · {method}\n{hint}"),
        )
    });
    let icon = tray_icon(enabled);
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    nid.uCallbackMessage = WM_TBK_TRAY;
    nid.hIcon = icon;
    fill_tip(&mut nid.szTip, &tip);
    Shell_NotifyIconW(action, &nid);
    DestroyIcon(icon);
}

pub unsafe fn add_icon(hwnd: HWND) {
    notify(hwnd, NIM_ADD);
}

pub unsafe fn remove_icon(hwnd: HWND) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ID;
    Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn append(menu: HMENU, id: usize, text: &str, checked: bool) {
    let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    AppendMenuW(menu, flags, id, wide(text).as_ptr());
}

unsafe fn submenu(parent: HMENU, sub: HMENU, text: &str) {
    AppendMenuW(parent, MF_POPUP, sub as usize, wide(text).as_ptr());
}

unsafe fn show_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    APP.with(|c| {
        let g = c.borrow();
        let app = g.as_ref().unwrap();
        let (s, l) = (&app.settings, app.lang);
        let hk = HOTKEYS
            .iter()
            .find(|h| h.0 == s.hotkey)
            .map(|h| h.1)
            .unwrap_or("");
        use super::update::Status;
        let item = match super::update::status() {
            Status::Available { version, .. } => Some((l.t1("menu.update", &version), true)),
            Status::Downloading { version, percent } => Some((
                format!("{} {percent}%", l.t1("update.downloading", &version)),
                false,
            )),
            Status::Installing => Some((l.t("update.installing"), false)),
            Status::InstallFailed { .. } => Some((l.t("menu.update_failed"), true)),
            _ => None,
        };
        if let Some((text, enabled)) = item {
            let flags = MF_STRING | if enabled { 0 } else { MF_GRAYED };
            AppendMenuW(menu, flags, CMD_UPDATE, wide(&text).as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        append(
            menu,
            CMD_TOGGLE,
            &format!("{}\t{hk}", l.t("menu.vietnamese")),
            s.enabled,
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());

        let m = CreatePopupMenu();
        for (i, (method, key)) in METHODS.iter().enumerate() {
            append(m, CMD_METHOD + i, &l.t(key), s.method() == *method);
        }
        submenu(menu, m, &l.t("menu.input_method"));

        let cs = CreatePopupMenu();
        for (i, (c, key)) in CHARSETS.iter().enumerate() {
            append(cs, CMD_CHARSET + i, &l.t(key), s.charset() == *c);
        }
        submenu(menu, cs, &l.t("menu.charset"));

        let o = CreatePopupMenu();
        append(o, CMD_MODERN, &l.t("typing.modern_tone"), s.modern_tone);
        append(o, CMD_SPELL, &l.t("typing.spell_check"), s.spell_check);
        append(o, CMD_BRACKETS, &l.t("typing.brackets"), s.telex_brackets);
        append(o, CMD_BROWSER, &l.t("typing.browser_fix"), s.browser_fix);
        append(o, CMD_MACRO, &l.t("macros.enable"), s.macro_enabled);
        append(o, CMD_PER_APP, &l.t("apps.remember"), s.remember_per_app);
        append(
            o,
            CMD_LOGIN,
            &l.t("general.launch_at_login"),
            s.launch_at_login,
        );
        AppendMenuW(o, MF_SEPARATOR, 0, null());
        let hkm = CreatePopupMenu();
        for (i, (id, label)) in HOTKEYS.iter().enumerate() {
            append(hkm, CMD_HOTKEY + i, label, s.hotkey == *id);
        }
        submenu(o, hkm, &l.t("general.hotkey"));
        let lm = CreatePopupMenu();
        append(
            lm,
            CMD_LANG,
            &l.t("general.language.system"),
            s.language == "system",
        );
        append(
            lm,
            CMD_LANG + 1,
            &l.t("general.language.vi"),
            s.language == "vi",
        );
        append(
            lm,
            CMD_LANG + 2,
            &l.t("general.language.en"),
            s.language == "en",
        );
        submenu(o, lm, &l.t("general.language"));
        submenu(menu, o, &l.t("menu.options"));

        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        append(menu, CMD_SETTINGS, &l.t("menu.settings"), false);
        append(menu, CMD_CLIPBOARD, &l.t("menu.convert_clipboard"), false);
        append(menu, CMD_OPEN_DIR, &l.t("menu.open_config"), false);
        append(menu, CMD_RELOAD, &l.t("menu.reload"), false);
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        append(menu, CMD_QUIT, &l.t("menu.quit"), false);
    });

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );
    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(menu); // also destroys submenus
    if cmd > 0 {
        command(hwnd, cmd as usize);
    }
}

pub(crate) fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|c| c.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

unsafe fn command(hwnd: HWND, cmd: usize) {
    match cmd {
        CMD_QUIT => {
            DestroyWindow(hwnd);
            return;
        }
        CMD_CLIPBOARD => {
            let from = with_app(|a| a.settings.charset()).unwrap_or(Charset::Tcvn3);
            let from = if from == Charset::Unicode {
                Charset::Tcvn3
            } else {
                from
            };
            convert_clipboard(hwnd, from);
            return;
        }
        CMD_OPEN_DIR => {
            open_config_dir();
            return;
        }
        CMD_SETTINGS => {
            PostMessageW(hwnd, WM_TBK_SETTINGS, 0, 0);
            return;
        }
        CMD_UPDATE => {
            match super::update::status() {
                super::update::Status::Available { .. } => super::update::install(hwnd),
                _ => open_update_page(),
            }
            return;
        }
        _ => {}
    }
    with_app(|app| {
        let s = &mut app.settings;
        match cmd {
            CMD_TOGGLE => {
                app.toggle();
                return;
            }
            CMD_RELOAD => {
                app.reload();
            }
            c if (CMD_METHOD..CMD_METHOD + METHODS.len()).contains(&c) => {
                s.input_method = METHODS[c - CMD_METHOD].0.name().into();
            }
            c if (CMD_CHARSET..CMD_CHARSET + CHARSETS.len()).contains(&c) => {
                s.charset = CHARSETS[c - CMD_CHARSET].0.name().into();
            }
            c if (CMD_HOTKEY..CMD_HOTKEY + HOTKEYS.len()).contains(&c) => {
                s.hotkey = HOTKEYS[c - CMD_HOTKEY].0.into();
            }
            c if (CMD_LANG..CMD_LANG + 3).contains(&c) => {
                s.language = ["system", "vi", "en"][c - CMD_LANG].into();
            }
            CMD_MODERN => s.modern_tone = !s.modern_tone,
            CMD_SPELL => s.spell_check = !s.spell_check,
            CMD_BRACKETS => s.telex_brackets = !s.telex_brackets,
            CMD_BROWSER => s.browser_fix = !s.browser_fix,
            CMD_MACRO => s.macro_enabled = !s.macro_enabled,
            CMD_PER_APP => s.remember_per_app = !s.remember_per_app,
            CMD_LOGIN => {
                s.launch_at_login = !s.launch_at_login;
                set_launch_at_login(s.launch_at_login);
            }
            _ => return,
        }
        app.changed();
    });
}

pub(crate) unsafe fn set_launch_at_login(on: bool) {
    let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    let name = wide("TBitKey");
    if on {
        let exe = std::env::current_exe()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let value = wide(&format!("\"{exe}\""));
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            REG_SZ,
            value.as_ptr() as *const core::ffi::c_void,
            (value.len() * 2) as u32,
        );
    } else {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr());
    }
}

pub(crate) unsafe fn get_clipboard_text(hwnd: HWND) -> Option<String> {
    if OpenClipboard(hwnd) == 0 {
        return None;
    }
    let mut text = None;
    let h = GetClipboardData(CF_UNICODETEXT as u32);
    if !h.is_null() {
        let p = GlobalLock(h) as *const u16;
        if !p.is_null() {
            let mut len = 0;
            while *p.add(len) != 0 {
                len += 1;
            }
            text = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)));
            GlobalUnlock(h);
        }
    }
    CloseClipboard();
    text
}

pub(crate) unsafe fn set_clipboard_text(hwnd: HWND, text: &str) {
    if OpenClipboard(hwnd) == 0 {
        return;
    }
    let out: Vec<u16> = wide(text);
    let mem = GlobalAlloc(GMEM_MOVEABLE, out.len() * 2);
    if !mem.is_null() {
        let dst = GlobalLock(mem) as *mut u16;
        if !dst.is_null() {
            std::ptr::copy_nonoverlapping(out.as_ptr(), dst, out.len());
            GlobalUnlock(mem);
            EmptyClipboard();
            SetClipboardData(CF_UNICODETEXT as u32, mem);
        }
    }
    CloseClipboard();
}

unsafe fn convert_clipboard(hwnd: HWND, from: Charset) {
    if let Some(text) = get_clipboard_text(hwnd) {
        set_clipboard_text(hwnd, &charset::convert(&text, from, Charset::Unicode));
    }
}

/// Opens the release page of an available update in the browser.
pub(crate) unsafe fn open_update_page() {
    use super::update::Status;
    if let Status::Available { url, .. } | Status::InstallFailed { url, .. } =
        super::update::status()
    {
        ShellExecuteW(
            null_mut(),
            wide("open").as_ptr(),
            wide(&url).as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
    }
}

/// First check 10 s after start, then an hourly timer that checks once a day.
pub unsafe fn start_update_timers(hwnd: HWND) {
    if crate::update::feed().is_some() {
        SetTimer(hwnd, TIMER_UPDATE_FIRST, 10_000, None);
        SetTimer(hwnd, TIMER_UPDATE, 3_600_000, None);
    }
}

pub(crate) unsafe fn open_config_dir() {
    let _ = std::fs::create_dir_all(Settings::dir());
    let dir = wide(&Settings::dir().to_string_lossy());
    ShellExecuteW(
        null_mut(),
        wide("open").as_ptr(),
        dir.as_ptr(),
        null(),
        null(),
        SW_SHOWNORMAL,
    );
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TBK_TRAY => {
            match (lparam as u32) & 0xFFFF {
                WM_LBUTTONUP => {
                    with_app(|a| a.toggle());
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => show_menu(hwnd),
                _ => {}
            }
            0
        }
        WM_TBK_SETTINGS => {
            super::settings::request_open();
            0
        }
        WM_TIMER if wparam == TIMER_UPDATE_FIRST || wparam == TIMER_UPDATE => {
            if wparam == TIMER_UPDATE_FIRST {
                KillTimer(hwnd, TIMER_UPDATE_FIRST);
            }
            if with_app(|a| a.settings.check_updates).unwrap_or(false) {
                super::update::check_if_due(hwnd);
            }
            0
        }
        WM_TBK_UPDATE => {
            if wparam == super::update::QUIT_FOR_UPDATE {
                // The installer / new exe takes over; leave right away (the
                // settings window may be running its own nested loop).
                remove_icon(hwnd);
                std::process::exit(0);
            }
            super::settings::refresh();
            0
        }
        WM_TBK_REFRESH => {
            notify(hwnd, NIM_MODIFY);
            super::settings::refresh();
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        m if m == TASKBAR_CREATED && m != 0 => {
            notify(hwnd, NIM_ADD); // Explorer restarted
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
