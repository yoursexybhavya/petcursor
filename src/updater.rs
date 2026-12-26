#![allow(dead_code)]

use std::sync::{Mutex, OnceLock};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPDATE_MANIFEST_URL: &str = "https://petcursor.vercel.app/version.json";
pub const WEBSITE_URL: &str = "https://petcursor.vercel.app/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate(String),
    Available { version: String, url: String },
    Failed(String),
}

static UPDATE_STATE: OnceLock<Mutex<UpdateState>> = OnceLock::new();

fn state_cell() -> &'static Mutex<UpdateState> {
    UPDATE_STATE.get_or_init(|| Mutex::new(UpdateState::Idle))
}

pub fn current_state() -> UpdateState {
    state_cell().lock().map(|g| g.clone()).unwrap_or(UpdateState::Idle)
}

pub fn is_newer(remote: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut it = s.trim().trim_start_matches('v').split('.');
        let a = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let b = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let c = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        (a, b, c)
    };
    parse(remote) > parse(current)
}

pub fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let pos = json.find(&pat)?;
    let rest = &json[pos + pat.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    let inner = after.strip_prefix('"')?;
    let mut out = String::new();
    let mut esc = false;
    for ch in inner.chars() {
        if esc {
            out.push(ch);
            esc = false;
        } else if ch == '\\' {
            esc = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

pub fn platform_download_key() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac_url"
    } else if cfg!(target_os = "windows") {
        "windows_url"
    } else {
        "linux_url"
    }
}

pub fn parse_manifest(body: &str) -> UpdateState {
    let Some(ver) = extract_json_str(body, "version") else {
        return UpdateState::Failed("Invalid update manifest".to_string());
    };
    if is_newer(&ver, APP_VERSION) {
        let url = extract_json_str(body, platform_download_key())
            .or_else(|| extract_json_str(body, "release_url"))
            .unwrap_or_else(|| WEBSITE_URL.to_string());
        UpdateState::Available { version: ver, url }
    } else {
        UpdateState::UpToDate(APP_VERSION.to_string())
    }
}

pub fn check_for_updates_async() {
    {
        let Ok(mut g) = state_cell().lock() else { return };
        if matches!(*g, UpdateState::Checking) {
            return;
        }
        *g = UpdateState::Checking;
    }
    std::thread::spawn(|| {
        let next = match fetch_manifest() {
            Ok(body) => parse_manifest(&body),
            Err(err) => UpdateState::Failed(err),
        };
        if let Ok(mut g) = state_cell().lock() {
            *g = next;
        }
    });
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("/usr/bin/open").arg(url).spawn();
    }
    #[cfg(target_os = "windows")]
    unsafe {
        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: *mut std::ffi::c_void,
                op: *const u16,
                file: *const u16,
                params: *const u16,
                dir: *const u16,
                show: i32,
            ) -> isize;
        }
        let op: Vec<u16> = "open\0".encode_utf16().collect();
        let u: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        let _ = ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), u.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn fetch_manifest() -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/curl")
            .args(["-fsSL", "--max-time", "6", UPDATE_MANIFEST_URL])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("HTTP check failed ({})", out.status));
        }
        return String::from_utf8(out.stdout).map_err(|e| e.to_string());
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = std::process::Command::new("curl")
            .args(["-fsSL", "--max-time", "6", UPDATE_MANIFEST_URL])
            .output()
        {
            if out.status.success() {
                return String::from_utf8(out.stdout).map_err(|e| e.to_string());
            }
        }
        let out = std::process::Command::new("wget")
            .args(["-qO-", "-T", "6", UPDATE_MANIFEST_URL])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("HTTP check failed ({})", out.status));
        }
        return String::from_utf8(out.stdout).map_err(|e| e.to_string());
    }
    #[cfg(target_os = "windows")]
    unsafe {
        #[link(name = "wininet")]
        extern "system" {
            fn InternetOpenW(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> *mut std::ffi::c_void;
            fn InternetOpenUrlW(net: *mut std::ffi::c_void, url: *const u16, hdrs: *const u16, hdr_len: u32, flags: u32, ctx: usize) -> *mut std::ffi::c_void;
            fn InternetReadFile(file: *mut std::ffi::c_void, buf: *mut u8, to_read: u32, read: *mut u32) -> i32;
            fn InternetCloseHandle(h: *mut std::ffi::c_void) -> i32;
        }
        let agent: Vec<u16> = "PetCursor\0".encode_utf16().collect();
        let net = InternetOpenW(agent.as_ptr(), 1, std::ptr::null(), std::ptr::null(), 0);
        if net.is_null() {
            return Err("WinINet init failed".to_string());
        }
        let url_w: Vec<u16> = UPDATE_MANIFEST_URL.encode_utf16().chain(std::iter::once(0)).collect();
        let flags = 0x8400_0000u32; // INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE
        let h_url = InternetOpenUrlW(net, url_w.as_ptr(), std::ptr::null(), 0, flags, 0);
        if h_url.is_null() {
            InternetCloseHandle(net);
            return Err("Could not reach update server".to_string());
        }
        let mut bytes = Vec::new();
        let mut chunk = [0u8; 2048];
        loop {
            let mut n = 0u32;
            if InternetReadFile(h_url, chunk.as_mut_ptr(), chunk.len() as u32, &mut n) == 0 || n == 0 {
                break;
            }
            bytes.extend_from_slice(&chunk[..n as usize]);
            if bytes.len() > 32 * 1024 {
                break;
            }
        }
        InternetCloseHandle(h_url);
        InternetCloseHandle(net);
        return String::from_utf8(bytes).map_err(|e| e.to_string());
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}
