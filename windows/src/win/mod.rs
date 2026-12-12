//! Win32 side: low-level keyboard/mouse hooks, SendInput, foreground-app
//! tracking and the tray icon. Everything runs on the main thread's message loop.

mod settings;
mod tray;
mod update;

use crate::config::Settings;
use crate::i18n::Lang;
use std::cell::RefCell;
use std::ptr::null_mut;
use tbitkey_core::{Engine, Output};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// Apps that auto-complete inline while typing (browser address bars, Excel
/// cells): corrections first type a placeholder that replaces the suggestion.
const AUTOCOMPLETE_APPS: [&str; 11] = [
    "excel.exe",
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "browser.exe",
    "coccoc.exe",
    "arc.exe",
    "zen.exe",
];

/// Apps that may cover the whole screen but are used for typing: never
/// treated as full-screen games (besides the browsers above).
const FULLSCREEN_TYPING_APPS: [&str; 30] = [
    "explorer.exe",
    "winword.exe",
    "powerpnt.exe",
    "onenote.exe",
    "outlook.exe",
    "olk.exe",
    "code.exe",
    "windowsterminal.exe",
    "notepad.exe",
    "applicationframehost.exe",
    "discord.exe",
    "slack.exe",
    "ms-teams.exe",
    "teams.exe",
    "zalo.exe",
    "telegram.exe",
    "notion.exe",
    "obsidian.exe",
    "acrobat.exe",
    "acrord32.exe",
    "sumatrapdf.exe",
    "vlc.exe",
    "potplayermini64.exe",
    "mpc-hc64.exe",
    "wmplayer.exe",
    "mstsc.exe",
    "msrdc.exe",
    "vmware.exe",
    "virtualboxvm.exe",
    "msedgewebview2.exe",
];

/// Marks input we inject so the hook lets it through ("TBKY").
const MARKER: usize = 0x5442_4B59;

pub(crate) struct App {
    pub engine: Engine,
    pub settings: Settings,
    pub lang: Lang,
    pub hwnd: HWND,
    pub current_app: String,
    /// The foreground app runs elevated and we do not: Windows (UIPI) drops
    /// the keys we would send, so typing passes through untouched.
    blocked: bool,
    hotkey_armed: bool,
    /// A full-screen app (a game, most likely) is in front.
    fullscreen: bool,
    fullscreen_checked: Option<std::time::Instant>,
}

thread_local! {
    pub(crate) static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn system_is_vietnamese() -> bool {
    // LANGID primary language 0x2A = Vietnamese.
    unsafe { GetUserDefaultUILanguage() & 0x3FF == 0x2A }
}

impl App {
    fn new(settings: Settings) -> Self {
        let mut engine = Engine::new(settings.engine_config());
        engine.macros.load_text(&Settings::load_macros());
        engine.emoji.load_text(&Settings::load_emoji());
        let lang = Lang::resolve(&settings.language, system_is_vietnamese());
        let mut app = App {
            engine,
            settings,
            lang,
            hwnd: null_mut(),
            current_app: String::new(),
            blocked: false,
            hotkey_armed: false,
            fullscreen: false,
            fullscreen_checked: None,
        };
        app.apply();
        app
    }

    /// Push settings into the engine and refresh language.
    pub fn apply(&mut self) {
        self.engine.config = self.settings.engine_config();
        self.lang = Lang::resolve(&self.settings.language, system_is_vietnamese());
        let excluded = self
            .settings
            .excluded_apps
            .iter()
            .any(|a| a.eq_ignore_ascii_case(&self.current_app));
        let game = self.settings.auto_english_fullscreen && self.fullscreen;
        self.engine
            .set_enabled(self.settings.enabled && !excluded && !game);
    }

    /// Re-check (at most twice a second) whether a full-screen game is in front.
    fn check_fullscreen(&mut self, force: bool) {
        if !self.settings.auto_english_fullscreen {
            return;
        }
        let due = force
            || self
                .fullscreen_checked
                .is_none_or(|t| t.elapsed() > std::time::Duration::from_millis(500));
        if !due {
            return;
        }
        self.fullscreen_checked = Some(std::time::Instant::now());
        let fs = foreground_is_fullscreen_game(&self.current_app);
        if fs != self.fullscreen {
            self.fullscreen = fs;
            self.apply();
        }
    }

    pub fn changed(&mut self) {
        self.settings.save();
        self.apply();
        unsafe { PostMessageW(self.hwnd, tray::WM_TBK_REFRESH, 0, 0) };
    }

    pub fn toggle(&mut self) {
        self.settings.enabled = !self.settings.enabled;
        if self.settings.remember_per_app && !self.current_app.is_empty() {
            self.settings
                .app_states
                .insert(self.current_app.clone(), self.settings.enabled);
        }
        self.changed();
    }

    fn app_activated(&mut self, exe: String) {
        self.engine.reset();
        self.current_app = exe;
        self.fullscreen = false;
        self.check_fullscreen(true);
        if self.settings.remember_per_app {
            if let Some(&on) = self.settings.app_states.get(&self.current_app) {
                if on != self.settings.enabled {
                    self.settings.enabled = on;
                    self.changed();
                    return;
                }
            }
        }
        self.apply();
    }
}

// ------------------------------------------------------------------ input --

fn key_down(vk: u16) -> bool {
    unsafe { GetAsyncKeyState(vk as i32) as u16 & 0x8000 != 0 }
}

fn send(backspaces: usize, text: &str, browser_fix: bool) {
    let mut inputs: Vec<INPUT> = Vec::with_capacity(backspaces * 2 + text.len() * 2);
    let key = |vk: u16, scan: u16, flags: u32| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: MARKER,
            },
        },
    };
    let mut backspaces = backspaces;
    if browser_fix && backspaces > 0 {
        // A selected inline suggestion is replaced by this character,
        // which one extra Backspace then removes.
        inputs.push(key(0, 0x202F, KEYEVENTF_UNICODE));
        inputs.push(key(0, 0x202F, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
        backspaces += 1;
    }
    // Include Backspace's scan code (0x0E): apps that read scan codes
    // (remote desktops, games, some Electron apps) ignore a bare virtual key.
    for _ in 0..backspaces {
        inputs.push(key(VK_BACK, 0x0E, 0));
        inputs.push(key(VK_BACK, 0x0E, KEYEVENTF_KEYUP));
    }
    for unit in text.encode_utf16() {
        inputs.push(key(0, unit, KEYEVENTF_UNICODE));
        inputs.push(key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
    if !inputs.is_empty() {
        unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
    }
}

/// The character this key produces with the current layout, Shift and Caps Lock.
fn key_char(vk: u32, scan: u32) -> Option<char> {
    let mut state = [0u8; 256];
    if key_down(VK_SHIFT) {
        state[VK_SHIFT as usize] = 0x80;
    }
    if unsafe { GetKeyState(VK_CAPITAL as i32) } & 1 != 0 {
        state[VK_CAPITAL as usize] = 0x01;
    }
    let mut buf = [0u16; 4];
    let layout = unsafe {
        let fg = GetForegroundWindow();
        GetKeyboardLayout(GetWindowThreadProcessId(fg, null_mut()))
    };
    // Flag 0x4: do not change the keyboard state (keeps dead keys working).
    let n = unsafe { ToUnicodeEx(vk, scan, state.as_ptr(), buf.as_mut_ptr(), 4, 0x4, layout) };
    if n == 1 {
        char::from_u32(buf[0] as u32)
    } else {
        None
    }
}

fn is_shift(vk: u16) -> bool {
    matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT)
}
fn is_ctrl(vk: u16) -> bool {
    matches!(vk, VK_CONTROL | VK_LCONTROL | VK_RCONTROL)
}
fn is_alt(vk: u16) -> bool {
    matches!(vk, VK_MENU | VK_LMENU | VK_RMENU)
}

enum Verdict {
    Pass,
    Swallow,
}

fn on_key(app: &mut App, msg: u32, kb: &KBDLLHOOKSTRUCT) -> Verdict {
    let vk = kb.vkCode as u16;
    let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let hotkey = app.settings.hotkey.clone();
    let hotkey = hotkey.as_str();
    if app.blocked {
        // Keys we send would be dropped by Windows; leave typing alone.
        return Verdict::Pass;
    }

    // Modifier-only hotkeys (Ctrl+Shift, Alt+Shift): toggle on release.
    let pair = match hotkey {
        "ctrl+shift" => Some((is_ctrl as fn(u16) -> bool, VK_CONTROL)),
        "alt+shift" => Some((is_alt as fn(u16) -> bool, VK_MENU)),
        _ => None,
    };
    if let Some((is_other, other_vk)) = pair {
        let involved = is_shift(vk) || is_other(vk);
        if down && involved {
            let other_down = if is_shift(vk) {
                key_down(other_vk)
            } else {
                key_down(VK_SHIFT)
            };
            app.hotkey_armed = other_down;
            // Shift is part of typing capitals ("Gias" → "Giá"); only Ctrl/Alt end the word.
            if !is_shift(vk) {
                app.engine.reset();
            }
            return Verdict::Pass;
        }
        if !down && involved {
            if app.hotkey_armed {
                app.hotkey_armed = false;
                app.engine.reset();
                app.toggle();
            }
            return Verdict::Pass;
        }
    }
    if !down {
        return Verdict::Pass;
    }
    app.hotkey_armed = false;
    // Games switch to full screen after they start, so this is checked while typing.
    app.check_fullscreen(false);

    let ctrl = key_down(VK_CONTROL);
    let alt = key_down(VK_MENU);
    let win = key_down(VK_LWIN) || key_down(VK_RWIN);
    if (hotkey == "ctrl+space" && vk == VK_SPACE && ctrl && !alt)
        || (hotkey == "alt+z" && vk == VK_Z && alt && !ctrl)
    {
        app.toggle();
        return Verdict::Swallow;
    }
    if is_shift(vk) || is_ctrl(vk) || is_alt(vk) || vk == VK_CAPITAL {
        return Verdict::Pass;
    }
    if ctrl || alt || win {
        app.engine.reset();
        return Verdict::Pass;
    }

    let out = match vk {
        VK_BACK => app.engine.process_backspace(),
        VK_RETURN | VK_TAB | VK_ESCAPE | VK_DELETE | VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN
        | VK_HOME | VK_END | VK_PRIOR | VK_NEXT | VK_INSERT => {
            app.engine.reset();
            return Verdict::Pass;
        }
        _ => match key_char(kb.vkCode, kb.scanCode) {
            Some(c) => app.engine.process_char(c),
            None => {
                app.engine.reset();
                return Verdict::Pass;
            }
        },
    };
    match out {
        Output::PassThrough => Verdict::Pass,
        Output::Replace { backspaces, text } => {
            let fix =
                app.settings.browser_fix && AUTOCOMPLETE_APPS.contains(&app.current_app.as_str());
            send(backspaces, &text, fix);
            Verdict::Swallow
        }
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
        let injected_by_us = kb.flags & LLKHF_INJECTED != 0 && kb.dwExtraInfo == MARKER;
        if !injected_by_us {
            let verdict = APP.with(|cell| match cell.try_borrow_mut() {
                Ok(mut guard) => guard.as_mut().map(|app| on_key(app, wparam as u32, kb)),
                Err(_) => None,
            });
            if let Some(Verdict::Swallow) = verdict {
                return 1;
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32
        && matches!(
            wparam as u32,
            WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN
        )
    {
        APP.with(|cell| {
            if let Ok(mut g) = cell.try_borrow_mut() {
                if let Some(app) = g.as_mut() {
                    app.engine.reset();
                }
            }
        });
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Is the foreground window a full-screen game? Exclusive Direct3D full
/// screen, or a borderless, non-maximized window covering its whole monitor
/// (maximized windows with an auto-hidden taskbar do not count).
fn foreground_is_fullscreen_game(exe: &str) -> bool {
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_RUNNING_D3D_FULL_SCREEN,
    };
    if exe.is_empty()
        || exe == "tbitkey.exe"
        || AUTOCOMPLETE_APPS.contains(&exe)
        || FULLSCREEN_TYPING_APPS.contains(&exe)
    {
        return false;
    }
    unsafe {
        let mut state = 0;
        if SHQueryUserNotificationState(&mut state) == 0 && state == QUNS_RUNNING_D3D_FULL_SCREEN {
            return true;
        }
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() || IsZoomed(hwnd) != 0 {
            return false;
        }
        let mut class = [0u16; 32];
        let n = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
            return false;
        }
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if style & WS_CAPTION == WS_CAPTION {
            return false;
        }
        let mut r: RECT = std::mem::zeroed();
        GetWindowRect(hwnd, &mut r);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 {
            return false;
        }
        let m = mi.rcMonitor;
        r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom
    }
}

/// Executable name (e.g. "code.exe") of the window's process.
/// Exe name (lowercase) of the window's process, and whether that process is
/// out of reach for our injected keys (elevated while we are not).
fn window_process(hwnd: HWND) -> (String, bool) {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            // Protected or elevated processes may refuse even this.
            return (String::new(), !self_elevated());
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len);
        let blocked = !self_elevated() && process_elevated(h).unwrap_or(true);
        CloseHandle(h);
        if ok == 0 {
            return (String::new(), blocked);
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let exe = path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        (exe, blocked)
    }
}

/// `Some(true)` if the process token is elevated; `None` if it can't be read.
unsafe fn process_elevated(process: HANDLE) -> Option<bool> {
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    let mut token: HANDLE = null_mut();
    if OpenProcessToken(process, TOKEN_QUERY, &mut token) == 0 {
        return None;
    }
    let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
    let mut len = 0u32;
    let ok = GetTokenInformation(
        token,
        TokenElevation,
        &mut elevation as *mut TOKEN_ELEVATION as *mut core::ffi::c_void,
        std::mem::size_of::<TOKEN_ELEVATION>() as u32,
        &mut len,
    );
    CloseHandle(token);
    (ok != 0).then_some(elevation.TokenIsElevated != 0)
}

fn self_elevated() -> bool {
    use std::sync::OnceLock;
    static SELF: OnceLock<bool> = OnceLock::new();
    *SELF.get_or_init(|| unsafe { process_elevated(GetCurrentProcess()).unwrap_or(false) })
}

unsafe extern "system" fn foreground_proc(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let (exe, blocked) = window_process(hwnd);
    if exe == "tbitkey.exe" {
        return;
    }
    APP.with(|cell| {
        if let Ok(mut g) = cell.try_borrow_mut() {
            if let Some(app) = g.as_mut() {
                app.blocked = blocked;
                if exe.is_empty() {
                    app.engine.reset();
                } else {
                    app.app_activated(exe);
                }
            }
        }
    });
}

pub fn run() {
    unsafe {
        // One instance only.
        // After a self-update the old process may still be exiting: wait for it.
        let after_update = std::env::args().any(|a| a == "--after-update");
        let name = wide("Local\\TBitKey.SingleInstance");
        let mut tries = if after_update { 50 } else { 1 };
        loop {
            let mutex = CreateMutexW(null_mut(), 1, name.as_ptr());
            if GetLastError() != ERROR_ALREADY_EXISTS {
                break;
            }
            CloseHandle(mutex);
            tries -= 1;
            if tries == 0 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        update::cleanup();

        // Crisp tray menu and settings window on high-DPI screens.
        windows_sys::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(
            windows_sys::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
        );
        let hinstance = GetModuleHandleW(null_mut());
        let settings = Settings::load();
        settings.save(); // write defaults on first run
        APP.with(|c| *c.borrow_mut() = Some(App::new(settings)));

        let hwnd = tray::create_window(hinstance);
        APP.with(|c| {
            if let Some(app) = c.borrow_mut().as_mut() {
                app.hwnd = hwnd;
            }
        });
        tray::add_icon(hwnd);
        tray::start_update_timers(hwnd);

        let kb = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinstance, 0);
        let mouse = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hinstance, 0);
        let fg = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(foreground_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
            // The settings window runs its own (nested) event loop, started
            // here rather than inside a window procedure.
            if let Some(mode) = settings::take_open_request() {
                settings::open(mode);
            }
        }

        windows_sys::Win32::UI::Accessibility::UnhookWinEvent(fg);
        UnhookWindowsHookEx(kb);
        UnhookWindowsHookEx(mouse);
        tray::remove_icon(hwnd);
    }
}
