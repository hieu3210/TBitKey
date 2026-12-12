//! In-app updates from GitHub releases over WinHTTP: check, download, verify
//! against the release's SHA256SUMS.txt, then install (MSI) or swap the exe (portable).
//! With automatic updates on, a found update installs itself once the user has
//! been idle for a while.

use super::wide;
use crate::update::{self, Release};
use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::System::SystemInformation::GetTickCount;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// `WM_TBK_UPDATE` with this `wparam` asks the app to quit for the installer.
pub const QUIT_FOR_UPDATE: usize = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    Latest,
    Failed,
    Available { version: String, url: String },
    Downloading { version: String, percent: u8 },
    Installing,
    InstallFailed { version: String, url: String },
}

static STATUS: Mutex<Status> = Mutex::new(Status::Idle);
static RELEASE: Mutex<Option<Release>> = Mutex::new(None);
static LAST_CHECK: Mutex<Option<Instant>> = Mutex::new(None);

pub fn status() -> Status {
    STATUS.lock().map(|s| s.clone()).unwrap_or(Status::Idle)
}

fn set_status(s: Status, hwnd: isize) {
    if let Ok(mut g) = STATUS.lock() {
        *g = s;
    }
    unsafe { PostMessageW(hwnd as HWND, super::tray::WM_TBK_UPDATE, 0, 0) };
}

const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 3600);
/// No keyboard or mouse input for this long before installing by itself.
const IDLE_BEFORE_INSTALL_MS: u32 = 120_000;

/// Periodic timer (every minute): check every few hours; install a found
/// update once the user is idle.
pub fn tick(hwnd: HWND) {
    let due = LAST_CHECK
        .lock()
        .map(|l| l.is_none_or(|t| t.elapsed() > CHECK_INTERVAL))
        .unwrap_or(false);
    if due {
        check(hwnd);
    } else if matches!(status(), Status::Available { .. }) && idle_ms() >= IDLE_BEFORE_INSTALL_MS {
        install(hwnd);
    }
}

/// Milliseconds since the last keyboard or mouse input in this session.
fn idle_ms() -> u32 {
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return 0;
    }
    unsafe { GetTickCount() }.wrapping_sub(info.dwTime)
}

fn busy(s: &Status) -> bool {
    matches!(
        s,
        Status::Checking | Status::Downloading { .. } | Status::Installing
    )
}

/// Starts a check on a worker thread; posts `WM_TBK_UPDATE` to `hwnd` when done.
pub fn check(hwnd: HWND) {
    let Some(feed) = update::feed() else { return };
    {
        let Ok(mut s) = STATUS.lock() else { return };
        if busy(&s) {
            return;
        }
        *s = Status::Checking;
    }
    if let Ok(mut l) = LAST_CHECK.lock() {
        *l = Some(Instant::now());
    }
    let hwnd = hwnd as isize; // raw handles are not Send
    std::thread::spawn(move || {
        let found = unsafe { http_get(&update::list_url(feed), API_LIMIT, &mut |_| {}) }
            .map(|body| update::pick(&update::parse_releases(&body), env!("CARGO_PKG_VERSION")));
        let status = match found {
            None => Status::Failed,
            Some(None) => Status::Latest,
            Some(Some(r)) => {
                let s = Status::Available {
                    version: r.version.clone(),
                    url: r.page.clone(),
                };
                if let Ok(mut g) = RELEASE.lock() {
                    *g = Some(r);
                }
                s
            }
        };
        set_status(status, hwnd);
    });
}

/// Downloads, verifies and installs the available update; the app quits when
/// the new version is ready to take over.
pub fn install(hwnd: HWND) {
    let Some(release) = RELEASE.lock().ok().and_then(|g| g.clone()) else {
        return;
    };
    {
        let Ok(mut s) = STATUS.lock() else { return };
        if busy(&s) {
            return;
        }
        *s = Status::Downloading {
            version: release.version.clone(),
            percent: 0,
        };
    }
    let hwnd = hwnd as isize;
    std::thread::spawn(move || {
        unsafe { PostMessageW(hwnd as HWND, super::tray::WM_TBK_UPDATE, 0, 0) };
        match download_and_install(&release, hwnd) {
            Some(()) => {
                set_status(Status::Installing, hwnd);
                unsafe {
                    PostMessageW(hwnd as HWND, super::tray::WM_TBK_UPDATE, QUIT_FOR_UPDATE, 0)
                };
            }
            None => set_status(
                Status::InstallFailed {
                    version: release.version.clone(),
                    url: release.page.clone(),
                },
                hwnd,
            ),
        }
    });
}

const API_LIMIT: usize = 4 << 20;
const ASSET_LIMIT: usize = 64 << 20;

fn arch() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        "x64"
    }
}

/// Installed by the per-user MSI (vs. the portable zip)?
fn installed_by_msi(exe: &Path) -> bool {
    let Some(local) = std::env::var_os("LOCALAPPDATA") else {
        return false;
    };
    let base = Path::new(&local).join("Programs").join("TBitKey");
    let lower = |p: &Path| p.to_string_lossy().to_lowercase();
    lower(exe).starts_with(&lower(&base))
}

fn download_and_install(release: &Release, hwnd: isize) -> Option<()> {
    let exe = std::env::current_exe().ok()?;
    let msi = installed_by_msi(&exe);
    let suffix = if msi {
        format!("-windows-{}.msi", arch())
    } else {
        format!("-windows-{}-portable.zip", arch())
    };
    let asset = release.asset(&suffix)?;
    let sums = release.asset("SHA256SUMS.txt")?;
    let sums = unsafe { http_get(&sums.url, 1 << 20, &mut |_| {}) }?;
    let expected = update::checksum_for(&String::from_utf8_lossy(&sums), &asset.name)?;

    let total = asset.size.max(1);
    let mut last = 0u8;
    let data = unsafe {
        http_get(&asset.url, ASSET_LIMIT, &mut |got| {
            let pct = ((got as u64 * 100) / total).min(100) as u8;
            if pct != last {
                last = pct;
                if let Ok(mut s) = STATUS.lock() {
                    *s = Status::Downloading {
                        version: release.version.clone(),
                        percent: pct,
                    };
                }
                PostMessageW(hwnd as HWND, super::tray::WM_TBK_UPDATE, 0, 0);
            }
        })
    }?;
    if update::sha256_hex(&data) != expected {
        return None;
    }

    let dir = std::env::temp_dir().join("TBitKey-update");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).ok()?;
    let file = dir.join(&asset.name);
    std::fs::write(&file, &data).ok()?;

    if msi {
        // Basic UI: a progress bar only; the MSI relaunches TBitKey when done.
        Command::new("msiexec.exe")
            .arg("/i")
            .arg(&file)
            .arg("/passive")
            .spawn()
            .ok()?;
        return Some(());
    }

    // Portable: unzip (tar.exe ships with Windows 10+), then swap the exe.
    let out = dir.join("x");
    std::fs::create_dir_all(&out).ok()?;
    let ok = Command::new("tar.exe")
        .arg("-xf")
        .arg(&file)
        .arg("-C")
        .arg(&out)
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .ok()?
        .success();
    let new_exe = out.join("TBitKey.exe");
    if !ok || !new_exe.is_file() {
        return None;
    }
    let old = old_path(&exe);
    let _ = std::fs::remove_file(&old);
    // A running exe can be renamed, not overwritten.
    std::fs::rename(&exe, &old).ok()?;
    if std::fs::copy(&new_exe, &exe).is_err() {
        let _ = std::fs::rename(&old, &exe);
        return None;
    }
    if Command::new(&exe).arg("--after-update").spawn().is_err() {
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::rename(&old, &exe);
        return None;
    }
    Some(())
}

fn old_path(exe: &Path) -> PathBuf {
    exe.with_extension("exe.old")
}

/// Removes what a previous portable update left behind.
pub fn cleanup() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(old_path(&exe));
    }
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join("TBitKey-update"));
}

struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// HTTPS GET (redirects followed, e.g. to GitHub's asset CDN). `progress` gets
/// the bytes received so far. `None` on any error, non-200 or over `limit`.
unsafe fn http_get(url: &str, limit: usize, progress: &mut dyn FnMut(usize)) -> Option<Vec<u8>> {
    let wurl = wide(url);
    let mut host = [0u16; 256];
    let mut path = [0u16; 2048];
    let mut uc: URL_COMPONENTS = std::mem::zeroed();
    uc.dwStructSize = std::mem::size_of::<URL_COMPONENTS>() as u32;
    uc.lpszHostName = host.as_mut_ptr();
    uc.dwHostNameLength = host.len() as u32;
    uc.lpszUrlPath = path.as_mut_ptr();
    uc.dwUrlPathLength = path.len() as u32;
    // The query string must travel with the path.
    let mut extra = [0u16; 512];
    uc.lpszExtraInfo = extra.as_mut_ptr();
    uc.dwExtraInfoLength = extra.len() as u32;
    if WinHttpCrackUrl(wurl.as_ptr(), 0, 0, &mut uc) == 0
        || uc.nScheme != WINHTTP_INTERNET_SCHEME_HTTPS
    {
        return None;
    }
    let mut object: Vec<u16> = path[..uc.dwUrlPathLength as usize].to_vec();
    object.extend_from_slice(&extra[..uc.dwExtraInfoLength as usize]);
    object.push(0);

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
    WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 30_000);
    let conn = Handle(WinHttpConnect(session.0, host.as_ptr(), uc.nPort, 0));
    if conn.0.is_null() {
        return None;
    }
    let req = Handle(WinHttpOpenRequest(
        conn.0,
        wide("GET").as_ptr(),
        object.as_ptr(),
        null(),
        null(),
        null(),
        WINHTTP_FLAG_SECURE,
    ));
    if req.0.is_null() {
        return None;
    }
    let headers = wide("Accept: application/vnd.github+json, application/octet-stream");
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
        if avail == 0 {
            break;
        }
        if body.len() + avail as usize > limit {
            return None;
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
        progress(body.len());
    }
    Some(body)
}
