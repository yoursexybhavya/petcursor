#![allow(dead_code)]

use std::fs::{self, OpenOptions};
#[cfg(target_os = "windows")]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPDATE_MANIFEST_URL: &str = "https://petcursor.vercel.app/version.json";
pub const GITHUB_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/yoursexybhavya/petcursor/main/web/version.json";
pub const WEBSITE_URL: &str = "https://petcursor.vercel.app/";
pub const BUY_ME_A_COFFEE_URL: &str = "https://buymeacoffee.com/yoursexybhavya";

fn github_asset_fallback_url() -> &'static str {
    if cfg!(target_os = "macos") {
        "https://github.com/yoursexybhavya/petcursor/releases/latest/download/Pet-cursor-mac.dmg"
    } else if cfg!(target_os = "windows") {
        "https://github.com/yoursexybhavya/petcursor/releases/latest/download/Pet-cursor-windows-x64.zip"
    } else {
        "https://github.com/yoursexybhavya/petcursor/releases/latest/download/Pet-cursor-linux-x64.tar.gz"
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateState {
    Idle,
    Checking,
    UpToDate(String),
    Available { version: String, url: String },
    Downloading { version: String },
    Installing { version: String },
    Failed(String),
}

static UPDATE_STATE: OnceLock<Mutex<UpdateState>> = OnceLock::new();
static LAST_CHECK_MS: OnceLock<Mutex<f64>> = OnceLock::new();
static RESTART_REQUESTED: AtomicBool = AtomicBool::new(false);

fn state_cell() -> &'static Mutex<UpdateState> {
    UPDATE_STATE.get_or_init(|| Mutex::new(UpdateState::Idle))
}

fn last_check_cell() -> &'static Mutex<f64> {
    LAST_CHECK_MS.get_or_init(|| Mutex::new(-1e9))
}

fn set_state(next: UpdateState) {
    if let Ok(mut g) = state_cell().lock() {
        *g = next;
    }
}

pub fn current_state() -> UpdateState {
    state_cell().lock().map(|g| g.clone()).unwrap_or(UpdateState::Idle)
}

pub fn is_update_locked() -> bool {
    matches!(
        current_state(),
        UpdateState::Available { .. } | UpdateState::Downloading { .. } | UpdateState::Installing { .. }
    )
}

pub fn maybe_recheck_updates(now_ms: f64) {
    if matches!(
        current_state(),
        UpdateState::Available { .. }
            | UpdateState::Checking
            | UpdateState::Downloading { .. }
            | UpdateState::Installing { .. }
    ) {
        return;
    }
    if let Ok(mut last) = last_check_cell().lock() {
        if (now_ms - *last) < 45_000.0 {
            return;
        }
        *last = now_ms;
    } else {
        return;
    }
    check_for_updates_async();
}

#[cfg(test)]
pub fn set_state_for_test(next: UpdateState) {
    set_state(next);
}

pub fn restart_requested() -> bool {
    RESTART_REQUESTED.load(Ordering::Acquire)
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

pub fn macos_bundle_from_exe(exe: &Path) -> Option<PathBuf> {
    let macos = exe.parent()?;
    if macos.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    if contents.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let app = contents.parent()?;
    if app.extension()?.to_str()? == "app" {
        Some(app.to_path_buf())
    } else {
        None
    }
}

pub fn find_entry_named(root: &Path, exact: &str, ext_fallback: &str, want_dir: bool) -> Option<PathBuf> {
    fn walk(dir: &Path, exact: &str, ext: &str, want_dir: bool, match_exact: bool, depth: u8) -> Option<PathBuf> {
        if depth > 4 {
            return None;
        }
        let entries = fs::read_dir(dir).ok()?;
        let mut subdirs = Vec::new();
        for ent in entries.flatten() {
            let path = ent.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
            if name.starts_with("._") {
                continue;
            }
            let is_dir = path.is_dir();
            if is_dir == want_dir {
                let hit = if match_exact {
                    name == exact
                } else {
                    !ext.is_empty() && name.ends_with(ext)
                };
                if hit {
                    return Some(path);
                }
            }
            if is_dir {
                subdirs.push(path);
            }
        }
        for sub in subdirs {
            if let Some(p) = walk(&sub, exact, ext, want_dir, match_exact, depth + 1) {
                return Some(p);
            }
        }
        None
    }

    walk(root, exact, ext_fallback, want_dir, true, 0)
        .or_else(|| walk(root, exact, ext_fallback, want_dir, false, 0))
}

pub fn check_for_updates_async() {
        let mut need_spawn = false;
        {
            let Ok(mut g) = state_cell().lock() else { return };
            if matches!(
                *g,
                UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing { .. }
            ) {
                return;
            }
            if !matches!(*g, UpdateState::Available { .. }) {
                *g = UpdateState::Checking;
                need_spawn = true;
            }
        }
        if !need_spawn {
            return;
        }
    std::thread::spawn(|| {
        let next = match fetch_manifest() {
            Ok(body) => parse_manifest(&body),
            Err(err) => UpdateState::Failed(err),
        };
        set_state(next);
    });
}

pub fn install_update_async(version: String, url: String) {
    if !url.starts_with("https://") {
        set_state(UpdateState::Failed("Update URL must use HTTPS".to_string()));
        return;
    }
    {
        let Ok(mut g) = state_cell().lock() else { return };
        if matches!(
            *g,
            UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing { .. }
        ) {
            return;
        }
        *g = UpdateState::Downloading { version: version.clone() };
    }
    std::thread::spawn(move || {
        if let Err(err) = perform_self_update(&version, &url) {
            set_state(UpdateState::Failed(err));
        }
    });
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("/usr/bin/open").arg(url).spawn();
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
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

fn ensure_parent_writable(target: &Path) -> Result<(), String> {
    let parent = target.parent().ok_or_else(|| "Invalid install directory".to_string())?;
    let probe = parent.join(format!(".petcursor-upd-probe-{}", std::process::id()));
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .map_err(|_| format!("Cannot write to {} (move app to a writable folder)", parent.display()))?;
    let _ = fs::remove_file(&probe);
    Ok(())
}

fn verify_min_download(path: &Path, magic: &[u8]) -> Result<(), String> {
    let bytes = fs::read(path).map_err(|e| format!("Could not read update package: {e}"))?;
    if bytes.len() < 100_000 {
        return Err("Downloaded update package is incomplete".to_string());
    }
    if !magic.is_empty() && !bytes.starts_with(magic) {
        return Err("Downloaded file does not match expected package format".to_string());
    }
    Ok(())
}

fn perform_self_update(version: &str, url: &str) -> Result<(), String> {
    let pid = std::process::id();
    let tmp_dir = std::env::temp_dir().join(format!("petcursor-upd-{pid}"));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("Could not create temp dir: {e}"))?;

    #[cfg(target_os = "macos")]
    {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        if exe.starts_with("/Volumes/") {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Move Pet cursor.app to Applications first to auto-update.".to_string());
        }
        let bundle = macos_bundle_from_exe(&exe);
        let dst = bundle.as_deref().unwrap_or(&exe).to_path_buf();
        if let Err(e) = ensure_parent_writable(&dst) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }

        let dmg = tmp_dir.join("update.dmg");
        if let Err(e) = download_package_with_fallback(url, &dmg, b"") {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }

        set_state(UpdateState::Installing { version: version.to_string() });
        let mnt = tmp_dir.join("mnt");
        let stage = tmp_dir.join("stage");
        fs::create_dir_all(&mnt).map_err(|e| e.to_string())?;
        fs::create_dir_all(&stage).map_err(|e| e.to_string())?;

        let attach = Command::new("/usr/bin/hdiutil")
            .args(["attach"])
            .arg(&dmg)
            .args(["-nobrowse", "-readonly", "-mountpoint"])
            .arg(&mnt)
            .output()
            .map_err(|e| e.to_string())?;
        if !attach.status.success() {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Could not mount downloaded update DMG".to_string());
        }

        let staged_app = stage.join("Pet cursor.app");
        let copy_res = find_entry_named(&mnt, "Pet cursor.app", ".app", true)
            .ok_or_else(|| "Pet cursor.app missing inside DMG".to_string())
            .and_then(|src_app| {
                let st = Command::new("/usr/bin/ditto")
                    .arg(&src_app)
                    .arg(&staged_app)
                    .output()
                    .map_err(|e| e.to_string())?;
                if st.status.success() {
                    Ok(())
                } else {
                    Err("Failed to stage updated app bundle".to_string())
                }
            });
        let _ = Command::new("/usr/bin/hdiutil").args(["detach"]).arg(&mnt).arg("-quiet").status();
        let _ = fs::remove_file(&dmg);
        if let Err(e) = copy_res {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }

        let staged_bin = staged_app.join("Contents/MacOS/cat-cursor-mac");
        if staged_bin.metadata().map_or(true, |m| m.len() < 100_000) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Updated app executable missing or invalid".to_string());
        }
        let _ = Command::new("/usr/bin/xattr")
            .args(["-dr", "com.apple.quarantine"])
            .arg(&staged_app)
            .output();

        let (src, is_bundle) = if bundle.is_some() { (staged_app, "1") } else { (staged_bin, "0") };
        let script = r#"
i=0
while kill -0 "$PET_UPD_PID" 2>/dev/null && [ "$i" -lt 120 ]; do
  /bin/sleep 0.1
  i=$((i + 1))
done
rm -rf "$PET_UPD_DST.old" 2>/dev/null || true
mv "$PET_UPD_DST" "$PET_UPD_DST.old" 2>/dev/null || true
if mv "$PET_UPD_SRC" "$PET_UPD_DST" 2>/dev/null || cp -Rp "$PET_UPD_SRC" "$PET_UPD_DST"; then
  rm -rf "$PET_UPD_DST.old" 2>/dev/null || true
  if [ "$PET_UPD_BUNDLE" = "1" ]; then
    /usr/bin/open -n "$PET_UPD_DST"
  else
    chmod +x "$PET_UPD_DST"
    "$PET_UPD_DST" >/dev/null 2>&1 &
  fi
elif [ -e "$PET_UPD_DST.old" ]; then
  mv "$PET_UPD_DST.old" "$PET_UPD_DST" 2>/dev/null || true
fi
rm -rf "$PET_UPD_TMP" 2>/dev/null || true
"#;
        Command::new("/bin/sh")
            .args(["-c", script])
            .env("PET_UPD_PID", pid.to_string())
            .env("PET_UPD_DST", &dst)
            .env("PET_UPD_SRC", &src)
            .env("PET_UPD_TMP", &tmp_dir)
            .env("PET_UPD_BUNDLE", is_bundle)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn update installer: {e}"))?;

        RESTART_REQUESTED.store(true, Ordering::Release);
        return Ok(());
    }

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        let dst = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Err(e) = ensure_parent_writable(&dst) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
        let zip = tmp_dir.join("update.zip");
        let stage = tmp_dir.join("stage");
        fs::create_dir_all(&stage).map_err(|e| e.to_string())?;

        if let Err(e) = download_package_with_fallback(url, &zip, b"PK") {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }

        set_state(UpdateState::Installing { version: version.to_string() });
        let ext = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "Expand-Archive -LiteralPath $env:PET_UPD_ZIP -DestinationPath $env:PET_UPD_STAGE -Force",
            ])
            .env("PET_UPD_ZIP", &zip)
            .env("PET_UPD_STAGE", &stage)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("Failed to launch PowerShell extractor: {e}"))?;
        let _ = fs::remove_file(&zip);
        if !ext.status.success() {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Could not extract update archive".to_string());
        }

        let Some(src) = find_entry_named(&stage, "Pet cursor.exe", ".exe", false) else {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Updated Pet cursor.exe not found in archive".to_string());
        };
        if src.metadata().map_or(true, |m| m.len() < 100_000) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Updated executable is invalid".to_string());
        }

        let ps_swap = r#"
$p = [int]$env:PET_UPD_PID
try { Wait-Process -Id $p -Timeout 20 -ErrorAction SilentlyContinue } catch {}
for ($i = 0; $i -lt 25; $i++) {
  try {
    $tmpDst = "$($env:PET_UPD_DST).new"
    Copy-Item -LiteralPath $env:PET_UPD_SRC -Destination $tmpDst -Force -ErrorAction Stop
    Move-Item -LiteralPath $tmpDst -Destination $env:PET_UPD_DST -Force -ErrorAction Stop
    Start-Process -FilePath $env:PET_UPD_DST -WorkingDirectory (Split-Path -Parent $env:PET_UPD_DST)
    break
  } catch {
    Start-Sleep -Milliseconds 200
  }
}
Remove-Item -LiteralPath $env:PET_UPD_TMP -Recurse -Force -ErrorAction SilentlyContinue
"#;
        Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps_swap])
            .env("PET_UPD_PID", pid.to_string())
            .env("PET_UPD_DST", &dst)
            .env("PET_UPD_SRC", &src)
            .env("PET_UPD_TMP", &tmp_dir)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to start updater swapper: {e}"))?;

        RESTART_REQUESTED.store(true, Ordering::Release);
        return Ok(());
    }

    #[cfg(target_os = "linux")]
    {
        let dst = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Err(e) = ensure_parent_writable(&dst) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }
        let tgz = tmp_dir.join("update.tar.gz");
        let stage = tmp_dir.join("stage");
        fs::create_dir_all(&stage).map_err(|e| e.to_string())?;

        if let Err(e) = download_package_with_fallback(url, &tgz, &[0x1f, 0x8b]) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err(e);
        }

        set_state(UpdateState::Installing { version: version.to_string() });
        let untar = Command::new("tar")
            .args(["-xzf"])
            .arg(&tgz)
            .args(["-C"])
            .arg(&stage)
            .status()
            .map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tgz);
        if !untar.success() {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Failed to extract update archive".to_string());
        }

        let Some(src) = find_entry_named(&stage, "pet-cursor", "", false) else {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Updated pet-cursor binary not found in archive".to_string());
        };
        if src.metadata().map_or(true, |m| m.len() < 100_000) {
            let _ = fs::remove_dir_all(&tmp_dir);
            return Err("Updated binary is invalid".to_string());
        }

        let script = r#"
i=0
while kill -0 "$PET_UPD_PID" 2>/dev/null && [ "$i" -lt 120 ]; do
  sleep 0.1
  i=$((i + 1))
done
if cp -f "$PET_UPD_SRC" "$PET_UPD_DST.new" && chmod +x "$PET_UPD_DST.new" && mv -f "$PET_UPD_DST.new" "$PET_UPD_DST"; then
  "$PET_UPD_DST" >/dev/null 2>&1 &
fi
rm -rf "$PET_UPD_TMP" 2>/dev/null || true
"#;
        Command::new("/bin/sh")
            .args(["-c", script])
            .env("PET_UPD_PID", pid.to_string())
            .env("PET_UPD_DST", &dst)
            .env("PET_UPD_SRC", &src)
            .env("PET_UPD_TMP", &tmp_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn update installer: {e}"))?;

        RESTART_REQUESTED.store(true, Ordering::Release);
        return Ok(());
    }

    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

#[cfg(target_os = "windows")]
fn wininet_stream(
    url: &str,
    max_bytes: usize,
    mut on_chunk: impl FnMut(&[u8]) -> std::io::Result<()>,
) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("URL must use HTTPS".to_string());
    }
    unsafe {
        #[link(name = "wininet")]
        extern "system" {
            fn InternetOpenW(
                agent: *const u16,
                access: u32,
                proxy: *const u16,
                bypass: *const u16,
                flags: u32,
            ) -> *mut std::ffi::c_void;
            fn InternetOpenUrlW(
                net: *mut std::ffi::c_void,
                url: *const u16,
                hdrs: *const u16,
                hdr_len: u32,
                flags: u32,
                ctx: usize,
            ) -> *mut std::ffi::c_void;
            fn HttpQueryInfoW(
                req: *mut std::ffi::c_void,
                level: u32,
                buf: *mut std::ffi::c_void,
                len: *mut u32,
                index: *mut u32,
            ) -> i32;
            fn InternetReadFile(
                file: *mut std::ffi::c_void,
                buf: *mut u8,
                to_read: u32,
                read: *mut u32,
            ) -> i32;
            fn InternetCloseHandle(h: *mut std::ffi::c_void) -> i32;
        }
        let agent: Vec<u16> = "PetCursor\0".encode_utf16().collect();
        let net = InternetOpenW(agent.as_ptr(), 1, std::ptr::null(), std::ptr::null(), 0);
        if net.is_null() {
            return Err("WinINet init failed".to_string());
        }
        let url_w: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
        // INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE | INTERNET_FLAG_SECURE
        let flags = 0x8480_0000u32;
        let h_url = InternetOpenUrlW(net, url_w.as_ptr(), std::ptr::null(), 0, flags, 0);
        if h_url.is_null() {
            InternetCloseHandle(net);
            return Err("Could not reach update server".to_string());
        }
        let mut status: u32 = 0;
        let mut slen: u32 = 4;
        let mut idx: u32 = 0;
        // HTTP_QUERY_STATUS_CODE (19) | HTTP_QUERY_FLAG_NUMBER (0x20000000)
        if HttpQueryInfoW(
            h_url,
            0x2000_0013,
            (&mut status as *mut u32).cast(),
            &mut slen,
            &mut idx,
        ) != 0
            && status >= 400
        {
            InternetCloseHandle(h_url);
            InternetCloseHandle(net);
            return Err(format!("HTTP error {status}"));
        }
        let mut total = 0usize;
        let mut chunk = [0u8; 8192];
        loop {
            let mut n = 0u32;
            if InternetReadFile(h_url, chunk.as_mut_ptr(), chunk.len() as u32, &mut n) == 0 {
                InternetCloseHandle(h_url);
                InternetCloseHandle(net);
                return Err("Download interrupted".to_string());
            }
            if n == 0 {
                break;
            }
            total += n as usize;
            if total > max_bytes {
                InternetCloseHandle(h_url);
                InternetCloseHandle(net);
                return Err("Response exceeded maximum update size".to_string());
            }
            if let Err(e) = on_chunk(&chunk[..n as usize]) {
                InternetCloseHandle(h_url);
                InternetCloseHandle(net);
                return Err(e.to_string());
            }
        }
        InternetCloseHandle(h_url);
        InternetCloseHandle(net);
        Ok(())
    }
}

fn download_single_file(url: &str, dest: &Path) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Update URL must use HTTPS".to_string());
    }
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("/usr/bin/curl")
            .args(["-fsSL", "--max-time", "120", "-o"])
            .arg(dest)
            .arg(url)
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("Download failed ({})", out.status));
        }
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        let mut file = fs::File::create(dest).map_err(|e| e.to_string())?;
        return wininet_stream(url, 64 * 1024 * 1024, |chunk| file.write_all(chunk));
    }
    #[cfg(target_os = "linux")]
    {
        let ok = Command::new("curl")
            .args(["-fsSL", "--max-time", "120", "-o"])
            .arg(dest)
            .arg(url)
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
            || Command::new("wget")
                .args(["-qO"])
                .arg(dest)
                .args(["-T", "120"])
                .arg(url)
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
        return if ok { Ok(()) } else { Err("Download failed".to_string()) };
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

fn download_package_with_fallback(primary_url: &str, dest: &Path, magic: &[u8]) -> Result<(), String> {
    let fallback = github_asset_fallback_url();
    let urls: &[&str] = if primary_url == fallback {
        &[primary_url]
    } else {
        &[primary_url, fallback]
    };
    let mut last_err = "Download failed".to_string();
    for &candidate in urls {
        let _ = fs::remove_file(dest);
        match download_single_file(candidate, dest).and_then(|()| verify_min_download(dest, magic)) {
            Ok(()) => return Ok(()),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}

fn fetch_text_url(manifest_url: &str) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let out = Command::new("/usr/bin/curl")
            .args(["-fsSL", "--max-time", "6", manifest_url])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("HTTP check failed ({})", out.status));
        }
        return String::from_utf8(out.stdout).map_err(|e| e.to_string());
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("curl")
            .args(["-fsSL", "--max-time", "6", manifest_url])
            .output()
        {
            if out.status.success() {
                return String::from_utf8(out.stdout).map_err(|e| e.to_string());
            }
        }
        let out = Command::new("wget")
            .args(["-qO-", "-T", "6", manifest_url])
            .output()
            .map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("HTTP check failed ({})", out.status));
        }
        return String::from_utf8(out.stdout).map_err(|e| e.to_string());
    }
    #[cfg(target_os = "windows")]
    {
        let mut bytes = Vec::new();
        wininet_stream(manifest_url, 32 * 1024, |c| {
            bytes.extend_from_slice(c);
            Ok(())
        })?;
        return String::from_utf8(bytes).map_err(|e| e.to_string());
    }
    #[allow(unreachable_code)]
    Err("Unsupported platform".to_string())
}

fn fetch_manifest() -> Result<String, String> {
    let mut last_err = "Could not reach update manifest".to_string();
    for url in [UPDATE_MANIFEST_URL, GITHUB_MANIFEST_URL] {
        match fetch_text_url(url) {
            Ok(body) if extract_json_str(&body, "version").is_some() => return Ok(body),
            Ok(_) => last_err = "Invalid update manifest".to_string(),
            Err(e) => last_err = e,
        }
    }
    Err(last_err)
}
