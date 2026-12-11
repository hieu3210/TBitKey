//! Background update check over WinHTTP (no extra dependencies).

use super::wide;
use crate::update;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    Latest,
    Failed,
    Available { version: String, url: String },
}

static STATUS: Mutex<Status> = Mutex::new(Status::Idle);
static LAST_CHECK: Mutex<Option<Instant>> = Mutex::new(None);

pub fn status() -> Status {
    STATUS.lock().map(|s| s.clone()).unwrap_or(Status::Idle)
}

/// Check unless one ran in the last day (for the periodic timer).
pub fn check_if_due(hwnd: HWND) {
    let due = LAST_CHECK
        .lock()
        .map(|l| l.is_none_or(|t| t.elapsed() > Duration::from_secs(86_000)))
        .unwrap_or(false);
    if due {
        check(hwnd);
    }
}

/// Starts a check on a worker thread; posts `WM_TBK_UPDATE` to `hwnd` when done.
pub fn check(hwnd: HWND) {
    let Some(feed) = update::feed() else { return };
    {
        let Ok(mut s) = STATUS.lock() else { return };
        if *s == Status::Checking {
            return;
        }
        *s = Status::Checking;
    }
    if let Ok(mut l) = LAST_CHECK.lock() {
        *l = Some(Instant::now());
    }
    let hwnd = hwnd as isize; // raw handles are not Send
    std::thread::spawn(move || {
        let result = unsafe { http_get(feed) }
            .and_then(|body| update::parse_release(&body))
            .map(|(version, url)| {
                if update::is_newer(&version, env!("CARGO_PKG_VERSION")) {
                    Status::Available { version, url }
                } else {
                    Status::Latest
                }
            })
            .unwrap_or(Status::Failed);
        if let Ok(mut s) = STATUS.lock() {
            *s = result;
        }
        unsafe { PostMessageW(hwnd as HWND, super::tray::WM_TBK_UPDATE, 0, 0) };
    });
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

unsafe fn http_get(url: &str) -> Option<Vec<u8>> {
    let wurl = wide(url);
    let mut host = [0u16; 256];
    let mut path = [0u16; 2048];
    let mut uc: URL_COMPONENTS = std::mem::zeroed();
    uc.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
    uc.lpszHostName = host.as_mut_ptr();
    uc.dwHostNameLength = host.len() as u32;
    uc.lpszUrlPath = path.as_mut_ptr();
    uc.dwUrlPathLength = path.len() as u32;
    if WinHttpCrackUrl(wurl.as_ptr(), 0, 0, &mut uc) == 0
        || uc.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS
    {
        return None;
    }

    let agent = wide(concat!("TBitKey/", env!("CARGO_PKG_VERSION")));
    let session = Handle(WinHttpOpen(
        agent.as_ptr(),
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        null(),
        null(),
        0,
    ));
    if session.0.is_null() {
        return None;
    }
    WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 20_000);
    let conn = Handle(WinHttpConnect(session.0, host.as_ptr(), uc.nPort, 0));
    if conn.0.is_null() {
        return None;
    }
    let req = Handle(WinHttpOpenRequest(
        conn.0,
        wide("GET").as_ptr(),
        path.as_ptr(),
        null(),
        null(),
        null(),
        WINHTTP_FLAG_SECURE,
    ));
    if req.0.is_null() {
        return None;
    }
    let headers = wide("Accept: application/vnd.github+json");
    if WinHttpSendRequest(req.0, headers.as_ptr(), u32::MAX, null(), 0, 0, 0) == 0
        || WinHttpReceiveResponse(req.0, null_mut()) == 0
    {
        return None;
    }
    let mut code: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    if WinHttpQueryHeaders(
        req.0,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        null(),
        &mut code as *mut u32 as *mut c_void,
        &mut len,
        null_mut(),
    ) == 0
        || code != 200
    {
        return None;
    }
    let mut body = Vec::new();
    loop {
        let mut avail = 0u32;
        if WinHttpQueryDataAvailable(req.0, &mut avail) == 0 {
            return None;
        }
        if avail == 0 || body.len() > 1 << 20 {
            break;
        }
        let start = body.len();
        body.resize(start + avail as usize, 0);
        let mut read = 0u32;
        if WinHttpReadData(
            req.0,
            body[start..].as_mut_ptr() as *mut c_void,
            avail,
            &mut read,
        ) == 0
        {
            return None;
        }
        body.truncate(start + read as usize);
    }
    Some(body)
}
