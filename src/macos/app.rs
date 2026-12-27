use crate::audio::AudioEngine;
use crate::clips::ClipId;
use crate::controller::{
    app_is_excluded_fullscreen, is_browser, is_dedicated_video_player, title_indicates_video,
    MediaRetreatTracker, PetController, PetState, SwatSide,
};
use crate::macos::metal::{
    pet_tight_rect, yarn_tight_rect, GpuDotUniforms, MetalContext, MetalSurface,
};
use crate::macos::objc::{
    audio_output_is_running, audio_output_volume_and_mute, ca_transaction_begin_no_actions,
    ca_transaction_commit, cf_str, cfstring_to_string, cgs_current_cursor_seed, class_addMethod, cls,
    is_system_cursor_blank, msg0, msg1, msg2, msg3, msg4, ns_string, nsimage_from_bgra,
    objc_allocateClassPair, objc_registerClassPair, sel, AXIsProcessTrusted,
    AXIsProcessTrustedWithOptions, AutoreleasePool, BlockDescriptor, CACurrentMediaTime,
    CFArrayGetCount, CFArrayGetValueAtIndex, CFDictionaryGetCount, CFDictionaryGetKeysAndValues,
    CFDictionaryGetValue, CFEqual, CFMachPortCreateRunLoopSource, CFMachPortInvalidate,
    CFNumberGetValue, CFRelease, CFRunLoopAddSource, CFRunLoopGetMain, CGDisplayHideCursor,
    CGDisplayShowCursor, CGEventCreate, CGEventGetDoubleValueField, CGEventGetFlags,
    CGEventGetIntegerValueField, CGEventGetLocation, CGEventRef, CGEventSourceButtonState,
    CGEventSourceCounterForEventType, CGEventSourceFlagsState,
    CGEventSourceSecondsSinceLastEventType, CGEventTapCreate, CGEventTapEnable, CGMainDisplayID,
    CGPoint, CGPreflightListenEventAccess, CGRect, CGRectMakeWithDictionaryRepresentation,
    CGRequestListenEventAccess, CGSMainConnectionID, CGSSetConnectionProperty,
    CGWindowLevelForKey, CGWindowListCopyWindowInfo, Class, GlobalBlock, GlobalMonitorBlock,
    HardwareDotCursor, IOPMCopyAssertionsByProcess, Id, Sel, sls_cursor_is_visible, kCFBooleanTrue,
    kCFRunLoopCommonModes, kCGWindowAlpha, kCGWindowBounds, kCGWindowLayer, kCGWindowName,
    kCGWindowOwnerName, kCGWindowOwnerPID, _NSConcreteGlobalBlock, NIL, NO, YES,
};
use crate::macos::studio::{StudioCommand, StudioTab, StudioWindow};
use crate::math::SIN_E;
use crate::pose::{PetAppearance, PetCategory, SpeciesId};
use crate::rig::{pack_appearance_frame_opts, scene_signature, GpuFrame};
use crate::updater::{
    check_for_updates_async, current_state, is_update_locked, maybe_recheck_updates, open_url,
    UpdateState, APP_VERSION, BUY_ME_A_COFFEE_URL,
};
use crate::yarn::YarnBall;
use std::ffi::c_void;
use std::fs::{self, File, OpenOptions};
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

static SIGNAL_EXIT: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn CFAbsoluteTimeGetCurrent() -> f64;
    fn CFRunLoopTimerCreate(
        allocator: *const c_void,
        fire_date: f64,
        interval: f64,
        flags: usize,
        order: isize,
        callout: extern "C" fn(*mut c_void, *mut c_void),
        context: *mut CFRunLoopTimerContext,
    ) -> *mut c_void;
    fn CFRunLoopTimerSetNextFireDate(timer: *mut c_void, fire_date: f64);
    fn CFRunLoopTimerInvalidate(timer: *mut c_void);
    fn CFRunLoopAddTimer(rl: *mut c_void, timer: *mut c_void, mode: *const c_void);
    fn signal(sig: i32, handler: extern "C" fn(i32));
    fn flock(fd: i32, op: i32) -> i32;
    fn proc_listallpids(buffer: *mut c_void, buffersize: i32) -> i32;
    fn proc_name(pid: i32, buffer: *mut c_void, buffersize: u32) -> i32;
}

fn petcursor_support_file(name: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("PetCursor")
            .join(name),
    )
}

unsafe fn acquire_single_instance_or_activate() -> Option<File> {
    let lock_path = petcursor_support_file("instance.lock")?;
    if let Some(dir) = lock_path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let file = OpenOptions::new().read(true).write(true).create(true).open(&lock_path).ok()?;
    if flock(file.as_raw_fd(), 2 | 4) != 0 {
        drop(file);
        if let Some(flag) = petcursor_support_file("show_studio.flag") {
            let _ = fs::write(flag, b"1");
        }
        let my_pid = std::process::id() as i32;
        let running: Id = msg1(
            cls(c"NSRunningApplication"),
            c"runningApplicationsWithBundleIdentifier:",
            ns_string("dev.petcursor.mac"),
        );
        if !running.is_null() {
            let n: usize = msg0(running, c"count");
            for i in 0..n {
                let ra: Id = msg1(running, c"objectAtIndex:", i);
                let pid: i32 = msg0(ra, c"processIdentifier");
                if pid != my_pid {
                    let _: i8 = msg1(ra, c"activateWithOptions:", 3usize);
                }
            }
        }
        return None;
    }
    Some(file)
}

#[repr(C)]
struct CFRunLoopTimerContext {
    version: isize,
    info: *mut c_void,
    retain: *const c_void,
    release: *const c_void,
    copy_description: *const c_void,
}

extern "C" fn on_sig(_: i32) {
    SIGNAL_EXIT.store(true, Ordering::SeqCst);
}

#[derive(Clone)]
struct Prefs {
    appearance: PetAppearance,
    cursor_replace: bool,
    scale: f32,
    sound: bool,
    volume: f32,
    yarn: bool,
    reduced_motion: bool,
    show_bones: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            appearance: PetAppearance::default(),
            cursor_replace: true, // Replace OS arrow with signature black/white #dot cursor by default
            scale: 1.0,
            sound: true,
            volume: 0.5,
            yarn: false,
            reduced_motion: false,
            show_bones: false,
        }
    }
}

impl Prefs {
    fn app_support_dir(name: &str) -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join(name)
                .join("prefs.ini"),
        )
    }

    fn path() -> Option<PathBuf> {
        Self::app_support_dir("PetCursor")
    }

    fn load() -> Self {
        let mut p = Self::default();
        let Some(path) = Self::path() else { return p };
        let (txt, migrated) = if let Ok(s) = fs::read_to_string(&path) {
            (s, false)
        } else if let Some(s) = Self::app_support_dir("PatCursor").and_then(|lp| fs::read_to_string(lp).ok()) {
            (s, true)
        } else if let Some(s) = Self::app_support_dir("CatCursor").and_then(|lp| fs::read_to_string(lp).ok()) {
            (s, true)
        } else {
            return p;
        };
        if !txt.lines().any(|l| {
            let t = l.trim();
            t == "v=4" || t == "v=5"
        }) {
            return p;
        }
        for line in txt.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if p.appearance.apply_ini_kv(k, v) {
                continue;
            }
            match k {
                "cursor_replace" => p.cursor_replace = v == "1",
                "scale" => {
                    if let Ok(s) = v.parse::<f32>() {
                        p.scale = s.clamp(0.5, 2.5);
                    }
                }
                "sound" => p.sound = v != "0",
                "volume" => {
                    if let Ok(vol) = v.parse::<f32>() {
                        p.volume = vol.clamp(0.0, 1.0);
                    }
                }
                "yarn" => p.yarn = v == "1",
                "reduced_motion" => p.reduced_motion = v == "1",
                "show_bones" => p.show_bones = v == "1",
                _ => {}
            }
        }
        if migrated {
            p.save();
        }
        p
    }

    fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let body = format!(
            "v=5\n{}\ncursor_replace={}\nscale={:.2}\nsound={}\nvolume={:.2}\nyarn={}\nreduced_motion={}\nshow_bones={}\n",
            self.appearance.format_ini(),
            if self.cursor_replace { 1 } else { 0 },
            self.scale,
            if self.sound { 1 } else { 0 },
            self.volume,
            if self.yarn { 1 } else { 0 },
            if self.reduced_motion { 1 } else { 0 },
            if self.show_bones { 1 } else { 0 },
        );
        let _ = fs::write(path, body);
    }
}

struct CursorGuard {
    hidden: bool,
    hide_count: u32,
    bg_set: bool,
    front_pid: i32,
    last_pid_poll_ms: f64,
    last_zone: u8,
    last_refresh_ms: f64,
    hw: HardwareDotCursor,
    self_seed_until_ms: f64,
}

impl CursorGuard {
    fn new() -> Self {
        let mut hw = HardwareDotCursor::new();
        hw.restore_stale_if_needed();
        Self {
            hidden: false,
            hide_count: 0,
            bg_set: false,
            front_pid: -1,
            last_pid_poll_ms: -1e9,
            last_zone: 0,
            last_refresh_ms: -1e9,
            hw,
            self_seed_until_ms: -1e9,
        }
    }

    fn hw_active(&self) -> bool {
        self.hw.is_active()
    }

    fn is_display_hidden(&self) -> bool {
        self.hidden || self.hide_count > 0
    }

    unsafe fn current_front_pid() -> i32 {
        let ws: Id = msg0(cls(c"NSWorkspace"), c"sharedWorkspace");
        let app: Id = msg0(ws, c"frontmostApplication");
        if app.is_null() {
            -1
        } else {
            msg0(app, c"processIdentifier")
        }
    }

    fn maintain_hidden(&mut self, hide_to_dot: bool, hide_blank_retreat: bool, zone: u8, now_ms: f64) {
        unsafe {
            let did = CGMainDisplayID();
            if !self.bg_set && (hide_to_dot || hide_blank_retreat) {
                let key = cf_str("SetsCursorInBackground");
                let cid = CGSMainConnectionID();
                CGSSetConnectionProperty(cid, cid, key, kCFBooleanTrue);
                CFRelease(key);
                self.bg_set = true;
            }

            if hide_blank_retreat {
                if (now_ms - self.last_pid_poll_ms) >= 350.0 || !self.hidden {
                    self.last_pid_poll_ms = now_ms;
                    let cur_front = Self::current_front_pid();
                    if !self.hidden {
                        CGDisplayHideCursor(did);
                        self.hide_count = 1;
                        self.hidden = true;
                        self.front_pid = cur_front;
                        self.last_zone = zone;
                        self.last_refresh_ms = now_ms;
                        return;
                    }
                    if cur_front != self.front_pid {
                        CGDisplayShowCursor(did);
                        CGDisplayHideCursor(did);
                        self.front_pid = cur_front;
                        self.last_zone = zone;
                        self.last_refresh_ms = now_ms;
                        return;
                    }
                }
                if (zone != self.last_zone && zone != 0)
                    || (now_ms - self.last_refresh_ms) >= 1500.0
                {
                    CGDisplayShowCursor(did);
                    CGDisplayHideCursor(did);
                    self.last_refresh_ms = now_ms;
                }
                self.last_zone = zone;
                return;
            }

            if self.hidden || self.hide_count > 0 {
                while self.hide_count > 0 {
                    CGDisplayShowCursor(did);
                    self.hide_count -= 1;
                }
                self.hidden = false;
                self.front_pid = -1;
                self.last_zone = 0;
            }

            if hide_to_dot {
                if !self.hw.is_active() {
                    if self.hw.apply() {
                        self.self_seed_until_ms = now_ms + 300.0;
                    }
                }
            } else if self.hw.is_active() {
                self.hw.restore();
                self.self_seed_until_ms = now_ms + 300.0;
            }
        }
    }
}

impl Drop for CursorGuard {
    fn drop(&mut self) {
        self.maintain_hidden(false, false, 0, 0.0);
    }
}

#[derive(Copy, Clone)]
struct HitRipple {
    x: f32,
    y: f32,
    t: f32,
    s: f32,
}

pub struct AppState {
    prefs: Prefs,
    paused: bool,
    menu_open: bool,
    menu_shrink: f32,
    inside_studio: bool,
    tap_verified: bool,
    listen_access_ok: bool,
    demo_mode: bool,
    demo_start_s: f64,
    demo_stage: u32,

    controller: PetController,
    yarn: YarnBall,
    yarn_held: bool,
    prev_cat_pos: Option<(f32, f32)>,
    ripples: Option<HitRipple>,
    audio: AudioEngine,
    cursor: CursorGuard,

    metal: MetalContext,
    overlay_panel: Id,
    overlay_surface: MetalSurface,
    overlay_visible: bool,
    overlay_cg_rect: CGRect,
    last_overlay_sig: u64,

    dot_panel: Id,
    dot_view: Id,
    dot_img_up: Id,
    dot_img_down: Id,
    dot_pressed_shown: bool,
    dot_visible: bool,
    last_dot_origin: (f64, f64),

    yarn_panel: Id,
    yarn_surface: MetalSurface,
    yarn_visible: bool,
    yarn_cg_rect: CGRect,
    last_yarn_sig: u64,

    screen_cocoa_rect: CGRect,
    screen_top: (f32, f32, f32, f32),
    screen_scale: f64,

    yarn_hit_panel: Id,
    yarn_hit_visible: bool,
    last_yarn_hit_rect: CGRect,
    last_yarn_hover: bool,

    studio: Box<StudioWindow>,

    _status_item: Id,
    menu: Id,
    handler_obj: Id,
    drag_pb: Id,
    _scroll_global_mon: Id,
    _scroll_local_mon: Id,
    gpu_frame: Box<GpuFrame>,

    event_tap: *mut c_void,
    key_tap: *mut c_void,
    timer: *mut c_void,
    last_tick_s: f64,
    last_input_ms: f64,
    last_listen_check_ms: f64,
    last_scroll_ev_ms: f64,
    last_tap_scroll_ms: f64,
    last_fallback_scroll_ms: f64,
    last_poll_pos: (f32, f32),
    prev_btns: [bool; 3],
    prev_ev_counts: [u32; 4],
    last_tap_ev_ms: [f64; 4],
    last_press_ms: [f64; 3],
    idle_drag_cc: isize,
    desktop_file_drag: bool,
    dot_pressed: bool,
    max_fps: f64,
    screenshot_ui_active: bool,
    last_capture_check_ms: f64,
    retreat_tracker: MediaRetreatTracker,
    last_media_probe_ms: f64,
    cached_media_playback: bool,
    last_cursor_seed: u32,
    last_cursor_check_ms: f64,
    cached_cursor_blank: bool,
    last_upd_check_poll_ms: f64,
    last_upd_state: UpdateState,
    manual_upd_pending: bool,
    was_upd_locked: bool,
    last_sys_vol: Option<(f32, bool)>,
    last_tap_vol_ms: f64,
    last_vol_poll_ms: f64,
    last_flag_check_ms: f64,
    _instance_lock_file: Option<File>,
}

impl AppState {
    fn primary_screen_height() -> f64 {
        unsafe {
            let screens: Id = msg0(cls(c"NSScreen"), c"screens");
            let count: usize = msg0(screens, c"count");
            if count == 0 {
                return 900.0;
            }
            let s0: Id = msg1(screens, c"objectAtIndex:", 0usize);
            let frame: CGRect = msg0(s0, c"frame");
            frame.size.height
        }
    }

    fn active_screen_info(gx: f32, gy: f32) -> (CGRect, f32, f32, f64, f64) {
        unsafe {
            let screens: Id = msg0(cls(c"NSScreen"), c"screens");
            let count: usize = msg0(screens, c"count");
            if count == 0 {
                return (CGRect::new(0.0, 0.0, 1440.0, 900.0), 0.0, 0.0, 2.0, 60.0);
            }
            let s0: Id = msg1(screens, c"objectAtIndex:", 0usize);
            let f0: CGRect = msg0(s0, c"frame");
            let prim_h = f0.size.height;
            let cx = gx as f64;
            let cy = prim_h - gy as f64;
            let mut chosen = s0;
            for i in 0..count {
                let s: Id = msg1(screens, c"objectAtIndex:", i);
                let f: CGRect = msg0(s, c"frame");
                if cx >= f.origin.x
                    && cx <= f.origin.x + f.size.width
                    && cy >= f.origin.y
                    && cy <= f.origin.y + f.size.height
                {
                    chosen = s;
                    break;
                }
            }
            let frame: CGRect = msg0(chosen, c"frame");
            let backing: f64 = msg0(chosen, c"backingScaleFactor");
            let fps: isize = msg0(chosen, c"maximumFramesPerSecond");
            let top_x = frame.origin.x as f32;
            let top_y = (prim_h - (frame.origin.y + frame.size.height)) as f32;
            (frame, top_x, top_y, backing.max(1.0), (fps as f64).clamp(60.0, 60.0))
        }
    }

    fn system_reduce_motion() -> bool {
        unsafe {
            let ws: Id = msg0(cls(c"NSWorkspace"), c"sharedWorkspace");
            let rm: i8 = msg0(ws, c"accessibilityDisplayShouldReduceMotion");
            rm != 0
        }
    }

    fn cursor_zone(&self) -> u8 {
        if self.inside_studio || self.paused || !self.prefs.cursor_replace {
            return 0;
        }
        let (_, sy, _, sh) = self.screen_top;
        let gy = self.last_poll_pos.1;
        if gy < sy + 42.0 {
            1
        } else if gy > sy + sh - 86.0 {
            2
        } else {
            0
        }
    }

    fn detect_capture_ui_active() -> bool {
        unsafe {
            static CAPTURE_NAMES: OnceLock<[usize; 5]> = OnceLock::new();
            let names = CAPTURE_NAMES.get_or_init(|| {
                [
                    cf_str("Screenshot") as usize,
                    cf_str("screencaptureui") as usize,
                    cf_str("screencapture") as usize,
                    cf_str("CleanShot X") as usize,
                    cf_str("Shottr") as usize,
                ]
            });

            // Fast zero-IPC kernel scan via libproc; only query SkyLight window list when a capture tool is running.
            let est_bytes = proc_listallpids(null_mut(), 0);
            if est_bytes <= 0 {
                return false;
            }
            let cap = (est_bytes as usize / std::mem::size_of::<i32>()) + 64;
            let mut pids = vec![0i32; cap];
            let bytes = proc_listallpids(
                pids.as_mut_ptr() as *mut c_void,
                (pids.len() * std::mem::size_of::<i32>()) as i32,
            );
            if bytes <= 0 {
                return false;
            }
            let n_pids = (bytes as usize / std::mem::size_of::<i32>()).min(pids.len());
            let mut cap_pids = [0i64; 8];
            let mut cap_pid_n = 0usize;
            let mut name_buf = [0u8; 40];
            for &pid in &pids[..n_pids] {
                if pid <= 0 {
                    continue;
                }
                let nl = proc_name(pid, name_buf.as_mut_ptr() as *mut c_void, name_buf.len() as u32);
                if nl <= 0 {
                    continue;
                }
                let s = std::str::from_utf8(&name_buf[..(nl as usize).min(name_buf.len())]).unwrap_or("");
                let low = s.to_ascii_lowercase();
                if low.starts_with("screencapture")
                    || low.starts_with("screenshot")
                    || low.starts_with("cleanshot")
                    || low.starts_with("shottr")
                {
                    if cap_pid_n < cap_pids.len() {
                        cap_pids[cap_pid_n] = pid as i64;
                        cap_pid_n += 1;
                    }
                }
            }
            if cap_pid_n == 0 {
                return false;
            }

            let arr = CGWindowListCopyWindowInfo(1 | 16, 0);
            let mut found = false;
            if !arr.is_null() {
                let count = CFArrayGetCount(arr);
                for i in 0..count {
                    let dict = CFArrayGetValueAtIndex(arr, i);
                    if dict.is_null() {
                        continue;
                    }
                    let alpha_ref = CFDictionaryGetValue(dict, kCGWindowAlpha);
                    if !alpha_ref.is_null() {
                        let mut alpha = 1.0f64;
                        if CFNumberGetValue(alpha_ref, 6, &mut alpha as *mut f64 as *mut c_void) != 0
                            && alpha <= 0.01
                        {
                            continue;
                        }
                    }
                    let pid_ref = CFDictionaryGetValue(dict, kCGWindowOwnerPID);
                    let mut pid = 0i64;
                    if !pid_ref.is_null()
                        && CFNumberGetValue(pid_ref, 4, &mut pid as *mut i64 as *mut c_void) != 0
                        && cap_pids[..cap_pid_n].contains(&pid)
                    {
                        found = true;
                        break;
                    }
                    let owner_ref = CFDictionaryGetValue(dict, kCGWindowOwnerName);
                    if !owner_ref.is_null() {
                        for &nm in names {
                            if CFEqual(owner_ref, nm as *const c_void) != 0 {
                                found = true;
                                break;
                            }
                        }
                        if found {
                            break;
                        }
                    }
                }
                CFRelease(arr);
            }
            found
        }
    }

    fn frontmost_video_playback(&self, sx: f32, sy: f32, sw: f32, sh: f32) -> bool {
        let _ = (sx, sy);
        unsafe {
            let ws: Id = msg0(cls(c"NSWorkspace"), c"sharedWorkspace");
            let app: Id = if !ws.is_null() { msg0(ws, c"frontmostApplication") } else { NIL };
            let front_pid: i32 = if !app.is_null() { msg0(app, c"processIdentifier") } else { 0 };
            if front_pid == std::process::id() as i32 || front_pid <= 0 {
                return false;
            }
            let mut front_names = String::new();
            if !app.is_null() {
                let bid: Id = msg0(app, c"bundleIdentifier");
                if let Some(s) = cfstring_to_string(bid as *const c_void) {
                    front_names.push_str(&s.to_ascii_lowercase());
                    front_names.push(' ');
                }
                let lname: Id = msg0(app, c"localizedName");
                if let Some(s) = cfstring_to_string(lname as *const c_void) {
                    front_names.push_str(&s.to_ascii_lowercase());
                }
            }
            if app_is_excluded_fullscreen(&front_names) {
                return false;
            }
            let dedicated = is_dedicated_video_player(&front_names);
            let browser = !dedicated && is_browser(&front_names);
            if !dedicated && !browser {
                return false;
            }

            let mut front_fullscreen = false;
            let mut front_title = String::new();
            let arr = CGWindowListCopyWindowInfo(1 | 16, 0);
            if !arr.is_null() {
                let count = CFArrayGetCount(arr);
                for i in 0..count {
                    let dict = CFArrayGetValueAtIndex(arr, i);
                    if dict.is_null() {
                        continue;
                    }
                    let pid_ref = CFDictionaryGetValue(dict, kCGWindowOwnerPID);
                    let mut pid = 0i64;
                    if pid_ref.is_null()
                        || CFNumberGetValue(pid_ref, 4, &mut pid as *mut i64 as *mut c_void) == 0
                        || pid as i32 != front_pid
                    {
                        continue;
                    }
                    let layer_ref = CFDictionaryGetValue(dict, kCGWindowLayer);
                    let mut layer = 0i64;
                    if !layer_ref.is_null()
                        && CFNumberGetValue(layer_ref, 4, &mut layer as *mut i64 as *mut c_void) != 0
                        && layer != 0
                    {
                        continue;
                    }
                    let b_ref = CFDictionaryGetValue(dict, kCGWindowBounds);
                    let mut r = CGRect::default();
                    if b_ref.is_null() || CGRectMakeWithDictionaryRepresentation(b_ref, &mut r) == 0 {
                        continue;
                    }
                    if r.size.width < 120.0 || r.size.height < 90.0 {
                        continue;
                    }
                    if front_title.is_empty() {
                        let nm_ref = CFDictionaryGetValue(dict, kCGWindowName);
                        if let Some(t) = cfstring_to_string(nm_ref) {
                            front_title = t.to_ascii_lowercase();
                        }
                    }
                    if r.size.width >= sw as f64 - 4.0 && r.size.height >= sh as f64 - 44.0 {
                        front_fullscreen = true;
                        break;
                    }
                }
                CFRelease(arr);
            }

            if app_is_excluded_fullscreen(&front_title) {
                return false;
            }

            let title_video = title_indicates_video(&front_title);
            let mut has_video_disp_lock = false;
            let mut has_front_sleep_lock = false;
            let is_safari = front_names.contains("safari");

            let mut pwr_dict: *const c_void = std::ptr::null();
            if IOPMCopyAssertionsByProcess(&mut pwr_dict) == 0 && !pwr_dict.is_null() {
                let k_true_type = cf_str("AssertionTrueType");
                let k_type = cf_str("AssertType");
                let k_name = cf_str("AssertName");
                let k_behalf = cf_str("AssertionOnBehalfOfPID");
                let n = (CFDictionaryGetCount(pwr_dict).clamp(0, 128)) as usize;
                let mut keys: Vec<*const c_void> = vec![std::ptr::null(); n];
                let mut vals: Vec<*const c_void> = vec![std::ptr::null(); n];
                CFDictionaryGetKeysAndValues(pwr_dict, keys.as_mut_ptr(), vals.as_mut_ptr());
                for idx in 0..n {
                    let mut apid = 0i32;
                    if !keys[idx].is_null() {
                        let _ = CFNumberGetValue(keys[idx], 3, &mut apid as *mut i32 as *mut c_void);
                    }
                    let mut proc_nm = String::new();
                    if is_safari && apid > 0 && apid != front_pid {
                        let mut buf = [0u8; 40];
                        let nl = proc_name(apid, buf.as_mut_ptr() as *mut c_void, buf.len() as u32);
                        if nl > 0 {
                            proc_nm = std::str::from_utf8(&buf[..(nl as usize).min(buf.len())])
                                .unwrap_or("")
                                .to_ascii_lowercase();
                        }
                    }
                    let arr = vals[idx];
                    if arr.is_null() {
                        continue;
                    }
                    let m = CFArrayGetCount(arr);
                    for j in 0..m {
                        let item = CFArrayGetValueAtIndex(arr, j);
                        if item.is_null() {
                            continue;
                        }
                        let ty = cfstring_to_string(CFDictionaryGetValue(item, k_true_type))
                            .or_else(|| cfstring_to_string(CFDictionaryGetValue(item, k_type)))
                            .unwrap_or_default();
                        let aname = cfstring_to_string(CFDictionaryGetValue(item, k_name))
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        if aname == "electron" {
                            continue;
                        }
                        let mut behalf = 0i32;
                        let bref = CFDictionaryGetValue(item, k_behalf);
                        if !bref.is_null() {
                            let _ = CFNumberGetValue(bref, 3, &mut behalf as *mut i32 as *mut c_void);
                        }
                        let belongs_to_front = apid == front_pid
                            || behalf == front_pid
                            || (is_safari && proc_nm.contains("webkit"));
                        if !belongs_to_front {
                            continue;
                        }
                        let is_disp = ty == "PreventUserIdleDisplaySleep" || ty == "NoDisplaySleepAssertion";
                        let is_sys = ty == "PreventUserIdleSystemSleep" || ty == "NoIdleSleepAssertion";
                        if is_disp || is_sys {
                            has_front_sleep_lock = true;
                        }
                        if is_disp
                            && (dedicated
                                || aname.contains("video")
                                || aname.contains("playback")
                                || aname.contains("coremedia")
                                || aname.contains("webcore")
                                || aname.contains("media"))
                        {
                            has_video_disp_lock = true;
                        }
                    }
                }
                CFRelease(k_true_type);
                CFRelease(k_type);
                CFRelease(k_name);
                CFRelease(k_behalf);
                CFRelease(pwr_dict);
            }

            if has_video_disp_lock {
                return true;
            }
            let audio_running = audio_output_is_running();
            if dedicated {
                return front_fullscreen || (audio_running && has_front_sleep_lock);
            }
            title_video && (audio_running || has_front_sleep_lock)
        }
    }

    fn update_media_retreat(&mut self, now_ms: f64) {
        let external_desktop = !self.paused
            && !is_update_locked()
            && !self.inside_studio
            && !self.menu_open
            && !self.screenshot_ui_active;
        let (s_rect, top_x, top_y, _, _) =
            Self::active_screen_info(self.last_poll_pos.0, self.last_poll_pos.1);
        let sw = s_rect.size.width as f32;
        let sh = s_rect.size.height as f32;

        let (player_cursor_hidden, media_active) = if external_desktop {
            let seed = unsafe { cgs_current_cursor_seed() };
            if now_ms < self.cursor.self_seed_until_ms {
                self.last_cursor_seed = seed;
            } else if seed != self.last_cursor_seed || self.last_cursor_seed == 0 || (now_ms - self.last_cursor_check_ms) >= 220.0 {
                self.last_cursor_seed = seed;
                self.last_cursor_check_ms = now_ms;
                let sls_hidden = !self.cursor.is_display_hidden() && !unsafe { sls_cursor_is_visible() };
                self.cached_cursor_blank = sls_hidden || unsafe { is_system_cursor_blank() };
            }
            if (now_ms - self.last_media_probe_ms) >= 250.0 {
                self.last_media_probe_ms = now_ms;
                self.cached_media_playback = self.frontmost_video_playback(top_x, top_y, sw, sh);
            }
            (self.cached_cursor_blank, self.cached_media_playback)
        } else {
            self.last_media_probe_ms = -1e9;
            self.cached_media_playback = false;
            self.cached_cursor_blank = false;
            (false, false)
        };

        let btn_or_scroll = self.dot_pressed
            || self.yarn_held
            || (now_ms - self.last_scroll_ev_ms) < 120.0
            || (now_ms - self.last_fallback_scroll_ms) < 120.0
            || self.last_press_ms.iter().any(|&t| (now_ms - t) < 120.0);
        let hid_idle = unsafe { CGEventSourceSecondsSinceLastEventType(1, 0xFFFF_FFFF) };
        let hid_active = external_desktop && self.retreat_tracker.active && hid_idle >= 0.0 && hid_idle < 0.08 && !self.cached_cursor_blank;
        let want_retreat = self.retreat_tracker.update(
            self.last_poll_pos.0,
            self.last_poll_pos.1,
            btn_or_scroll || hid_active,
            external_desktop,
            player_cursor_hidden,
            media_active,
            now_ms,
        );
        self.controller.set_media_retreat(want_retreat, top_x, top_y, sw, sh);
    }

    fn sync_cursor_visibility(&mut self, allow_show_panels: bool, now_ms: f64) {
        let upd_locked = is_update_locked();
        let retreat_active = self.retreat_tracker.active;
        let retreat_offscreen = retreat_active && self.controller.is_offscreen();
        let should_hide_overlay =
            self.paused || upd_locked || self.inside_studio || self.screenshot_ui_active || retreat_offscreen;
        let studio_play_dot = self.inside_studio && self.studio.wants_play_dot();
        let hide_to_dot = self.prefs.cursor_replace
            && !self.paused
            && !upd_locked
            && !self.screenshot_ui_active
            && !self.menu_open
            && !retreat_active
            && (!self.inside_studio || studio_play_dot);
        let hide_blank_retreat = retreat_active
            && !self.cached_cursor_blank
            && !self.paused
            && !upd_locked
            && !self.inside_studio
            && !self.screenshot_ui_active
            && !self.menu_open;
        let zone = self.cursor_zone();
        self.cursor.maintain_hidden(hide_to_dot, hide_blank_retreat, zone, now_ms);
        let soft_play_dot = studio_play_dot && !self.menu_open && !self.cursor.hw_active();
        self.studio.set_play_cursor_hidden(soft_play_dot, soft_play_dot);

        unsafe {
            if should_hide_overlay {
                if self.overlay_visible {
                    self.overlay_visible = false;
                    let _: () = msg1(self.overlay_panel, c"orderOut:", NIL);
                }
                if self.dot_visible {
                    self.dot_visible = false;
                    let _: () = msg1(self.dot_panel, c"orderOut:", NIL);
                }
                if self.yarn_visible {
                    self.yarn_visible = false;
                    let _: () = msg1(self.yarn_panel, c"orderOut:", NIL);
                }
                if self.yarn_hit_visible {
                    self.yarn_hit_visible = false;
                    let _: () = msg1(self.yarn_hit_panel, c"orderOut:", NIL);
                }
            } else if allow_show_panels {
                if !self.overlay_visible {
                    self.overlay_visible = true;
                    let _: () = msg1(self.overlay_panel, c"orderFrontRegardless", NIL);
                }
                if self.prefs.yarn {
                    if !self.yarn_visible {
                        self.yarn_visible = true;
                        let _: () = msg1(self.yarn_panel, c"orderFrontRegardless", NIL);
                    }
                    if !self.yarn_hit_visible {
                        self.yarn_hit_visible = true;
                        let _: () = msg1(self.yarn_hit_panel, c"orderFrontRegardless", NIL);
                    }
                } else {
                    if self.yarn_visible {
                        self.yarn_visible = false;
                        let _: () = msg1(self.yarn_panel, c"orderOut:", NIL);
                    }
                    if self.yarn_hit_visible {
                        self.yarn_hit_visible = false;
                        let _: () = msg1(self.yarn_hit_panel, c"orderOut:", NIL);
                    }
                }
            } else if !self.prefs.yarn {
                if self.yarn_visible {
                    self.yarn_visible = false;
                    let _: () = msg1(self.yarn_panel, c"orderOut:", NIL);
                }
                if self.yarn_hit_visible {
                    self.yarn_hit_visible = false;
                    let _: () = msg1(self.yarn_hit_panel, c"orderOut:", NIL);
                }
            }
        }
    }

    fn sync_yarn_bounds(&mut self, reset: bool) {
        let (_, tx, ty, _, _) = Self::active_screen_info(self.last_poll_pos.0, self.last_poll_pos.1);
        let sw = self.screen_cocoa_rect.size.width as f32;
        let sh = self.screen_cocoa_rect.size.height as f32;
        self.yarn.set_bounds(tx, tx + sw, ty + 38.0, ty + sh - 28.0, self.prefs.scale, reset);
    }

    fn sync_scale(&mut self) {
        let s = self.prefs.scale * (1.0 - 0.42 * self.menu_shrink);
        self.controller.set_scale(s);
    }

    fn apply_studio_commands(&mut self) {
        let cmd = self.studio.pending_cmd;
        self.studio.pending_cmd = StudioCommand::None;
        if matches!(cmd, StudioCommand::None) {
            return;
        }
        match cmd {
            StudioCommand::None => {}
            StudioCommand::ToggleDesktopPause => {
                self.paused = !self.paused;
                self.sync_cursor_visibility(true, unsafe { CACurrentMediaTime() * 1000.0 });
                self.rebuild_menu();
            }
            StudioCommand::ToggleDesktopReplace => {
                self.prefs.cursor_replace = !self.prefs.cursor_replace;
                self.prefs.save();
                self.sync_cursor_visibility(true, unsafe { CACurrentMediaTime() * 1000.0 });
                self.rebuild_menu();
            }
            StudioCommand::ToggleSound => {
                self.prefs.sound = !self.prefs.sound;
                self.audio.set_enabled(self.prefs.sound);
                self.prefs.save();
                self.rebuild_menu();
            }
            StudioCommand::SetVolume(vol) => {
                self.prefs.volume = vol.clamp(0.0, 1.0);
                self.prefs.sound = vol > 0.01;
                self.audio.set_enabled(self.prefs.sound);
                self.audio.set_volume(self.prefs.volume);
                self.prefs.save();
                self.rebuild_menu();
            }
            StudioCommand::SetAppearance(app) => {
                self.prefs.appearance = app;
                self.controller.set_appearance(app);
                self.audio.set_appearance(app);
                self.prefs.save();
                self.rebuild_menu();
            }
            StudioCommand::RequestScrollPermission => {
                self.request_global_scroll_access();
            }
            StudioCommand::CheckUpdates => {
                self.trigger_update_action(true);
            }
            StudioCommand::OpenSupport => {
                open_url(BUY_ME_A_COFFEE_URL);
            }
        }
        self.studio.sync_header_state(
            &self.metal,
            self.prefs.appearance,
            self.paused,
            self.prefs.cursor_replace,
            self.prefs.sound,
            self.prefs.volume,
            self.listen_access_ok,
        );
    }

    fn trigger_update_action(&mut self, interactive: bool) {
        match current_state() {
            UpdateState::Available { version, url } => {
                self.manual_upd_pending = interactive;
                crate::updater::install_update_async(version, url);
                self.rebuild_menu();
            }
            UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing { .. } => {
                if interactive {
                    self.manual_upd_pending = true;
                }
            }
            UpdateState::Idle | UpdateState::UpToDate(_) | UpdateState::Failed(_) => {
                if interactive {
                    self.manual_upd_pending = true;
                }
                check_for_updates_async();
                self.rebuild_menu();
            }
        }
        self.studio.sync_header_state(
            &self.metal,
            self.prefs.appearance,
            self.paused,
            self.prefs.cursor_replace,
            self.prefs.sound,
            self.prefs.volume,
            self.listen_access_ok,
        );
    }

    fn show_update_alert(title: &str, body: &str) {
        unsafe {
            let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
            let _: i8 = msg1(app, c"activateIgnoringOtherApps:", YES);
            let alert: Id = msg0(cls(c"NSAlert"), c"new");
            let _: () = msg1(alert, c"setMessageText:", ns_string(title));
            let _: () = msg1(alert, c"setInformativeText:", ns_string(body));
            let _: Id = msg1(alert, c"addButtonWithTitle:", ns_string("OK"));
            let _: isize = msg0(alert, c"runModal");
            let _: () = msg0(alert, c"release");
        }
    }

    fn request_global_scroll_access(&mut self) {
        unsafe {
            let _ = CGRequestListenEventAccess();
            let k = cf_str("AXTrustedCheckOptionPrompt");
            let dict = crate::macos::objc::CFDictionaryCreate(
                null_mut(),
                &k,
                &kCFBooleanTrue,
                1,
                null_mut(),
                null_mut(),
            );
            let _ = AXIsProcessTrustedWithOptions(dict);
            CFRelease(dict);
            CFRelease(k);

            let ws: Id = msg0(cls(c"NSWorkspace"), c"sharedWorkspace");
            let url: Id = msg1(
                cls(c"NSURL"),
                c"URLWithString:",
                ns_string("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent"),
            );
            let _: i8 = msg1(ws, c"openURL:", url);
        }
    }

    fn poll_pointer_and_buttons(&mut self, now_ms: f64) {
        unsafe {
            let ev = CGEventCreate(null_mut());
            if !ev.is_null() {
                let loc = CGEventGetLocation(ev);
                CFRelease(ev);
                let lx = loc.x as f32;
                let ly = loc.y as f32;
                if (lx - self.last_poll_pos.0).abs() > 0.25 || (ly - self.last_poll_pos.1).abs() > 0.25 {
                    self.last_poll_pos = (lx, ly);
                    self.last_input_ms = now_ms;
                    if !self.inside_studio && !self.paused {
                        self.controller.pointer_move(lx, ly, now_ms);
                    }
                }
            }
            let prim_h = Self::primary_screen_height();
            self.inside_studio = self.studio.is_cursor_inside(
                self.last_poll_pos.0 as f64,
                prim_h - self.last_poll_pos.1 as f64,
                prim_h,
            );
            if self.inside_studio {
                self.studio.sync_pointer_from_screen(
                    self.last_poll_pos.0 as f64,
                    prim_h - self.last_poll_pos.1 as f64,
                    now_ms,
                );
            }

            // Poll both instantaneous button state and OS HID event counters (no Accessibility needed)
            // so even sub-tick trackpad clicks across every app trigger reliably without double-firing.
            let b0 = CGEventSourceButtonState(0, 0) != 0 || CGEventSourceButtonState(1, 0) != 0;
            let b1 = CGEventSourceButtonState(0, 1) != 0 || CGEventSourceButtonState(1, 1) != 0;
            let b2 = CGEventSourceButtonState(0, 2) != 0 || CGEventSourceButtonState(1, 2) != 0;
            let next_btns = [b0, b1, b2];
            self.dot_pressed = b0 || b1 || b2;
            if self.dot_pressed {
                self.last_input_ms = now_ms;
            }

            // Detect Finder/Desktop/App drags ONLY when primary button is held (no per-frame pboardd IPC otherwise)
            if !b0 || self.inside_studio || self.paused || self.menu_open || self.yarn_held {
                if !b0 && self.prev_btns[0] && !self.drag_pb.is_null() {
                    self.idle_drag_cc = msg0(self.drag_pb, c"changeCount");
                }
                if self.desktop_file_drag {
                    self.desktop_file_drag = false;
                    self.controller.drop();
                }
            } else if !self.desktop_file_drag && !self.drag_pb.is_null() {
                let cur_cc: isize = msg0(self.drag_pb, c"changeCount");
                if cur_cc != self.idle_drag_cc {
                    let types: Id = msg0(self.drag_pb, c"types");
                    let n_types: usize = if !types.is_null() { msg0(types, c"count") } else { 0 };
                    if n_types > 0 {
                        self.desktop_file_drag = true;
                        self.controller.grab(16.0, 0.0, None);
                    }
                }
            }

            let c_l = CGEventSourceCounterForEventType(0, 1);
            let c_r = CGEventSourceCounterForEventType(0, 3);
            let c_m = CGEventSourceCounterForEventType(0, 25);
            // Read HID system scroll counter directly so Electron/browser apps never swallow fallback detection
            let c_s = CGEventSourceCounterForEventType(1, 22);
            let ctrl = (CGEventSourceFlagsState(0) & 0x0004_0000) != 0;

            if !self.inside_studio && !self.paused && !self.menu_open {
                let (lx, ly) = self.last_poll_pos;
                let tap_fresh = |slot: usize| (now_ms - self.last_tap_ev_ms[slot]) <= 45.0;
                let fire_l = !tap_fresh(0)
                    && (now_ms - self.last_press_ms[0]) > 80.0
                    && (c_l != self.prev_ev_counts[0]
                        || (!self.tap_verified && c_l == self.prev_ev_counts[0] && next_btns[0] && !self.prev_btns[0]));
                if fire_l && !self.yarn_held && !self.last_yarn_hover {
                    self.last_press_ms[0] = now_ms;
                    self.controller.press(if ctrl { SwatSide::Right } else { SwatSide::Left }, lx, ly, now_ms);
                    self.last_input_ms = now_ms;
                }
                let fire_r = !tap_fresh(1)
                    && (now_ms - self.last_press_ms[1]) > 80.0
                    && (c_r != self.prev_ev_counts[1]
                        || (!self.tap_verified && c_r == self.prev_ev_counts[1] && next_btns[1] && !self.prev_btns[1]));
                if fire_r {
                    self.last_press_ms[1] = now_ms;
                    self.controller.press(SwatSide::Right, lx, ly, now_ms);
                    self.last_input_ms = now_ms;
                }
                let fire_m = !tap_fresh(2)
                    && (now_ms - self.last_press_ms[2]) > 80.0
                    && (c_m != self.prev_ev_counts[2]
                        || (!self.tap_verified && c_m == self.prev_ev_counts[2] && next_btns[2] && !self.prev_btns[2]));
                if fire_m {
                    self.last_press_ms[2] = now_ms;
                    self.controller.press(SwatSide::Both, lx, ly, now_ms);
                    self.last_input_ms = now_ms;
                }
                if c_s != self.prev_ev_counts[3] {
                    if (now_ms - self.last_scroll_ev_ms) <= 120.0 {
                        self.prev_ev_counts[3] = c_s;
                    } else if (now_ms - self.last_fallback_scroll_ms) >= 40.0 {
                        let d_cnt = c_s.wrapping_sub(self.prev_ev_counts[3]).clamp(1, 4) as f32;
                        self.prev_ev_counts[3] = c_s;
                        self.last_fallback_scroll_ms = now_ms;
                        self.last_input_ms = now_ms;
                        self.controller.scroll(0.0, -85.0 * d_cnt, now_ms);
                        if !self.timer.is_null() {
                            CFRunLoopTimerSetNextFireDate(self.timer, CFAbsoluteTimeGetCurrent());
                        }
                    }
                }
            } else {
                self.prev_ev_counts[3] = c_s;
            }
            self.prev_ev_counts[0] = c_l;
            self.prev_ev_counts[1] = c_r;
            self.prev_ev_counts[2] = c_m;
            self.prev_btns = next_btns;
        }
    }

    fn tick(&mut self) {
        let _pool = AutoreleasePool::new();
        if SIGNAL_EXIT.load(Ordering::SeqCst) {
            self.cursor.maintain_hidden(false, false, 0, 0.0);
            unsafe {
                let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
                let _: () = msg1(app, c"terminate:", NIL);
            }
            return;
        }

        let now_s = unsafe { CACurrentMediaTime() };
        let mut dt = (now_s - self.last_tick_s) as f32;
        self.last_tick_s = now_s;
        if !(dt > 0.0 && dt < 0.5) {
            dt = 1.0 / 60.0;
        }
        let now_ms = now_s * 1000.0;
        maybe_recheck_updates(now_ms);
        let upd_locked = is_update_locked();
        if upd_locked && !self.was_upd_locked {
            self.studio.show_and_focus();
        }
        self.was_upd_locked = upd_locked;

        if (now_ms - self.last_vol_poll_ms) >= 120.0 {
            self.last_vol_poll_ms = now_ms;
            let cur_vol = unsafe { audio_output_volume_and_mute() };
            if let (Some((pv, pm)), Some((cv, cm))) = (self.last_sys_vol, cur_vol) {
                if (now_ms - self.last_tap_vol_ms) > 400.0
                    && !upd_locked
                    && ((cv - pv).abs() > 0.005 || cm != pm)
                {
                    let loud = if cm && !pm {
                        0.0
                    } else if cv > pv + 0.005 || (!cm && pm) {
                        1.0
                    } else {
                        0.0
                    };
                    if self.inside_studio {
                        self.studio.trigger_volume_key(loud);
                    } else if !self.paused {
                        self.last_input_ms = now_ms;
                        self.controller.meow(loud);
                    }
                }
            }
            self.last_sys_vol = cur_vol;
        }

        if (now_ms - self.last_listen_check_ms) >= 500.0 {
            self.last_listen_check_ms = now_ms;
            let new_listen = unsafe { AXIsProcessTrusted() != 0 || CGPreflightListenEventAccess() != 0 };
            if new_listen != self.listen_access_ok {
                self.listen_access_ok = new_listen;
                self.rebuild_menu();
                self.studio.sync_header_state(
                    &self.metal,
                    self.prefs.appearance,
                    self.paused,
                    self.prefs.cursor_replace,
                    self.prefs.sound,
                    self.prefs.volume,
                    self.listen_access_ok,
                );
            }
        }
        if crate::updater::restart_requested() {
            self.paused = true;
            let now = unsafe { CACurrentMediaTime() * 1000.0 };
            self.sync_cursor_visibility(false, now);
            unsafe {
                let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
                let _: () = msg1(app, c"terminate:", NIL);
            }
            return;
        }
        self.apply_studio_commands();
        self.poll_pointer_and_buttons(now_ms);

        // Scripted visual showcase when launched with --demo (tests Play -> Sprite sheet -> Desktop Cursor)
        if self.demo_mode {
            let t = now_s - self.demo_start_s;
            let cx = self.screen_top.0 + self.screen_top.2 * 0.5;
            let cy = self.screen_top.1 + self.screen_top.3 * 0.54;
            if self.demo_stage == 0 && t > 0.3 {
                self.demo_stage = 1;
                self.studio.show_and_focus();
                self.studio.set_tab(StudioTab::Play);
                self.studio.demo_configure_v2(false, false, false);
                self.studio.trigger_volume_key(1.0);
            } else if self.demo_stage == 1 && t > 1.8 {
                self.demo_stage = 2;
                let mut panda = PetAppearance::from_species(SpeciesId::RedPanda);
                panda.custom_coat_rgb = Some([225, 86, 48]);
                self.prefs.appearance = panda;
                self.controller.set_appearance(panda);
                self.studio.sync_header_state(
                    &self.metal,
                    panda,
                    self.paused,
                    self.prefs.cursor_replace,
                    self.prefs.sound,
                    self.prefs.volume,
                    self.listen_access_ok,
                );
                self.studio.demo_configure_v2(true, false, false);
                self.studio.trigger_volume_key(1.0);
            } else if self.demo_stage == 2 && t > 3.6 {
                self.demo_stage = 3;
                let spider = PetAppearance::from_species(SpeciesId::JumpingSpider);
                self.prefs.appearance = spider;
                self.controller.set_appearance(spider);
                self.studio.sync_header_state(
                    &self.metal,
                    spider,
                    self.paused,
                    self.prefs.cursor_replace,
                    self.prefs.sound,
                    self.prefs.volume,
                    self.listen_access_ok,
                );
                self.studio.demo_configure_v2(false, true, true);
                self.studio.trigger_dock_action(4);
            } else if self.demo_stage == 3 && t > 5.4 {
                self.demo_stage = 4;
                let tiger = PetAppearance::from_species(SpeciesId::Tiger);
                self.prefs.appearance = tiger;
                self.controller.set_appearance(tiger);
                self.studio.sync_header_state(
                    &self.metal,
                    tiger,
                    self.paused,
                    self.prefs.cursor_replace,
                    self.prefs.sound,
                    self.prefs.volume,
                    self.listen_access_ok,
                );
                self.studio.demo_configure_v2(false, false, false);
                self.studio.set_tab(StudioTab::SpriteSheet);
                self.studio.set_sheet_preview(ClipId::Walk, true, 0.45);
            } else if self.demo_stage == 4 && t > 7.2 {
                self.demo_stage = 5;
                self.studio.visible = false;
                self.studio.pointer_inside = false;
                unsafe {
                    let _: () = msg1(self.studio.window, c"orderOut:", NIL);
                }
                self.inside_studio = false;
                self.prefs.cursor_replace = true;
                self.controller.pointer_move(cx - 180.0, 14.0, now_ms);
                self.controller.trigger(ClipId::Meow);
            } else if self.demo_stage == 5 && t > 8.8 {
                self.demo_stage = 6;
                self.prefs.cursor_replace = false;
                self.controller.pointer_move(cx + 120.0, cy + 20.0, now_ms);
                self.controller.scroll(0.0, -90.0, now_ms);
            } else if self.demo_stage == 6 && t > 10.2 {
                self.demo_stage = 7;
                self.prefs.yarn = true;
                self.sync_yarn_bounds(true);
                self.controller.trigger(ClipId::SpinFall);
            }
            if self.demo_stage >= 5 {
                self.inside_studio = false;
            }
        }

        if (!self.paused && !self.inside_studio) || self.screenshot_ui_active {
            let interval = if self.screenshot_ui_active { 60.0 } else { 150.0 };
            if (now_ms - self.last_capture_check_ms).abs() >= interval {
                self.last_capture_check_ms = now_ms;
                let active = Self::detect_capture_ui_active();
                if active != self.screenshot_ui_active {
                    self.screenshot_ui_active = active;
                    self.sync_cursor_visibility(true, now_ms);
                }
            }
        }
        if (now_ms - self.last_flag_check_ms).abs() >= 250.0 {
            self.last_flag_check_ms = now_ms;
            if let Some(flag) = petcursor_support_file("show_studio.flag") {
                if flag.exists() {
                    let _ = fs::remove_file(flag);
                    self.studio.show_and_focus();
                }
            }
        }
        if (now_ms - self.last_upd_check_poll_ms).abs() >= 250.0 {
            self.last_upd_check_poll_ms = now_ms;
            let st = current_state();
            if st != self.last_upd_state {
                self.last_upd_state = st.clone();
                self.rebuild_menu();
                self.studio.sync_header_state(
                    &self.metal,
                    self.prefs.appearance,
                    self.paused,
                    self.prefs.cursor_replace,
                    self.prefs.sound,
                    self.prefs.volume,
                    self.listen_access_ok,
                );
                if self.manual_upd_pending {
                    match &st {
                        UpdateState::Available { version, url } => {
                            self.manual_upd_pending = false;
                            unsafe {
                                let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
                                let _: i8 = msg1(app, c"activateIgnoringOtherApps:", YES);
                                let alert: Id = msg0(cls(c"NSAlert"), c"new");
                                let _: () = msg1(alert, c"setMessageText:", ns_string("Pet cursor Update Available"));
                                let _: () = msg1(
                                    alert,
                                    c"setInformativeText:",
                                    ns_string(&format!("Version v{version} is ready (current: v{APP_VERSION}).\n\nInstall and relaunch automatically inside the app?")),
                                );
                                let _: Id = msg1(alert, c"addButtonWithTitle:", ns_string("Install & Restart"));
                                let _: Id = msg1(alert, c"addButtonWithTitle:", ns_string("Later"));
                                let resp: isize = msg0(alert, c"runModal");
                                let _: () = msg0(alert, c"release");
                                if resp == 1000 {
                                    crate::updater::install_update_async(version.clone(), url.clone());
                                    self.rebuild_menu();
                                }
                            }
                        }
                        UpdateState::UpToDate(v) => {
                            self.manual_upd_pending = false;
                            Self::show_update_alert(
                                "Pet cursor is up to date",
                                &format!("You are running the latest version (v{v})."),
                            );
                        }
                        UpdateState::Failed(err) => {
                            self.manual_upd_pending = false;
                            unsafe {
                                let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
                                let _: i8 = msg1(app, c"activateIgnoringOtherApps:", YES);
                                let alert: Id = msg0(cls(c"NSAlert"), c"new");
                                let _: () = msg1(alert, c"setMessageText:", ns_string("Update Issue"));
                                let _: () = msg1(
                                    alert,
                                    c"setInformativeText:",
                                    ns_string(&format!("Automatic update failed: {err}")),
                                );
                                let _: Id = msg1(alert, c"addButtonWithTitle:", ns_string("OK"));
                                let _: Id = msg1(alert, c"addButtonWithTitle:", ns_string("Open Download Page"));
                                let resp: isize = msg0(alert, c"runModal");
                                let _: () = msg0(alert, c"release");
                                if resp == 1001 {
                                    open_url(crate::updater::WEBSITE_URL);
                                }
                            }
                        }
                        UpdateState::Idle
                        | UpdateState::Checking
                        | UpdateState::Downloading { .. }
                        | UpdateState::Installing { .. } => {}
                    }
                }
            }
        }

        self.update_media_retreat(now_ms);
        self.sync_cursor_visibility(false, now_ms);

        let studio_on_screen = self.studio.is_on_screen();
        let studio_owns_audio = studio_on_screen && !upd_locked && (self.inside_studio || self.paused || self.screenshot_ui_active);
        if studio_on_screen {
            self.studio.tick(dt, now_ms, &self.metal, &mut self.audio, studio_owns_audio);
        }

        let mut desktop_state = PetState::Sleep;
        let mut desktop_away = 0.0f32;

        if !self.paused && !upd_locked && !self.inside_studio && !self.screenshot_ui_active {
            let (s_rect, top_x, top_y, backing, fps) =
                Self::active_screen_info(self.last_poll_pos.0, self.last_poll_pos.1);
            self.max_fps = fps;
            if (s_rect.origin.x - self.screen_cocoa_rect.origin.x).abs() > 0.5
                || (s_rect.origin.y - self.screen_cocoa_rect.origin.y).abs() > 0.5
                || (s_rect.size.width - self.screen_cocoa_rect.size.width).abs() > 0.5
                || (s_rect.size.height - self.screen_cocoa_rect.size.height).abs() > 0.5
                || (backing - self.screen_scale).abs() > 0.01
            {
                self.screen_cocoa_rect = s_rect;
                self.screen_top = (top_x, top_y, s_rect.size.width as f32, s_rect.size.height as f32);
                self.screen_scale = backing;
                self.sync_yarn_bounds(false);
            }

            let target_shrink = if self.menu_open { 1.0 } else { 0.0 };
            if (self.menu_shrink - target_shrink).abs() > 0.005 {
                self.menu_shrink += (target_shrink - self.menu_shrink) * (1.0 - (-dt / 0.07).exp());
                self.sync_scale();
            } else if self.menu_shrink != target_shrink {
                self.menu_shrink = target_shrink;
                self.sync_scale();
            }

            let out = self.controller.update(dt, Some(now_ms));
            desktop_state = out.state;
            desktop_away = out.away;

            if out.offscreen {
                if !studio_owns_audio {
                    self.audio.update_loops(PetState::Idle, now_ms);
                }
                if self.dot_visible {
                    self.dot_visible = false;
                    unsafe {
                        let _: () = msg1(self.dot_panel, c"orderOut:", NIL);
                    }
                }
            } else {

            if let Some((prev, next)) = out.state_change {
                self.audio.on_state_change(prev, next, now_ms);
            }
            if let Some(loud) = out.meow_event {
                self.audio.play_meow(loud, now_ms);
            }
            if let Some(hit) = out.hit {
                self.audio.play_paw(hit.side);
                if !self.prefs.reduced_motion {
                    self.ripples = Some(HitRipple {
                        x: (hit.x - out.x) / out.scale,
                        y: (hit.y - out.y) / out.scale,
                        t: 0.0,
                        s: if hit.side == SwatSide::Both { 1.4 } else { 1.0 },
                    });
                }
                if self.prefs.yarn {
                    let dx = self.yarn.x - hit.x;
                    let dz = self.yarn.z - hit.y / SIN_E;
                    let dist = dx.hypot(dz);
                    if dist <= self.yarn.r + 26.0 * out.scale {
                        let yaw_w = if hit.side == SwatSide::Both {
                            0.0
                        } else if hit.side == SwatSide::Left {
                            -0.22
                        } else {
                            0.22
                        };
                        let b = out.pose.root.yaw + yaw_w;
                        let q = if dist > 4.0 { 0.45 / dist } else { 0.0 };
                        let ix = b.sin() + dx * q;
                        let iz = b.cos() + dz * q;
                        let il = ix.hypot(iz).max(1.0);
                        let spd = (760.0 + 160.0 * out.scale) * if hit.side == SwatSide::Both { 1.4 } else { 1.0 };
                        self.yarn.vx *= 0.2;
                        self.yarn.vz *= 0.2;
                        self.yarn.push(ix / il * spd, iz / il * spd, 210.0);
                    }
                }
            }
            self.audio.update_loops(out.state, now_ms);

            if self.prefs.yarn {
                if self.yarn_held {
                    let g = out.grip.map_or(0.0, |gr| gr.g);
                    let hx = out.hotspot_x;
                    let hy = out.hotspot_y + self.yarn.r * crate::math::COS_E;
                    let gx = out.grip.map_or(0.0, |gr| gr.x + out.pose.root.yaw.sin() * self.yarn.r * 0.85);
                    let gy = out.grip.map_or(0.0, |gr| gr.y + out.pose.root.yaw.cos() * self.yarn.r * 0.85 * SIN_E);
                    let u = hx + (gx - hx) * g;
                    let m = hy + (gy - hy) * g;
                    let k = (1.0 - (-dt / 0.035).exp()).max(0.2);
                    self.yarn.carry(
                        self.yarn.x + (u - self.yarn.x) * k,
                        self.yarn.z + (m / SIN_E - self.yarn.z) * k,
                        dt,
                    );
                    self.prev_cat_pos = None;
                } else {
                    let yaw = out.pose.root.yaw;
                    let cp = out.y / SIN_E;
                    let tx = out.x + yaw.sin() * 6.0 * out.scale;
                    let tz = cp + yaw.cos() * 6.0 * out.scale;
                    let (cvx, cvz) = self
                        .prev_cat_pos
                        .map_or((0.0, 0.0), |(px, pz)| ((out.x - px) / dt, (cp - pz) / dt));
                    self.prev_cat_pos = Some((out.x, cp));
                    if self.yarn.y <= self.yarn.r * 1.5 {
                        let dx = self.yarn.x - tx;
                        let dz = self.yarn.z - tz;
                        let dist = dx.hypot(dz).max(1.0);
                        let min_d = 13.0 * out.scale + self.yarn.r;
                        if dist < min_d {
                            let ex = dx / dist;
                            let ez = dz / dist;
                            let rel = (cvx - self.yarn.vx) * ex + (cvz - self.yarn.vz) * ez;
                            self.yarn.x += ex * (min_d - dist);
                            self.yarn.z += ez * (min_d - dist);
                            if rel > 0.0 {
                                self.yarn.push(ex * rel * 1.12, ez * rel * 1.12, if rel > 500.0 { 90.0 } else { 0.0 });
                            }
                        }
                    }
                }
                self.yarn.step(dt, self.yarn_held);

                let (ycx, ycy) = self.yarn.center_2d();
                let hover = self.yarn_held || (out.hotspot_x - ycx).hypot(out.hotspot_y - ycy) <= self.yarn.r + 18.0;
                if hover != self.last_yarn_hover {
                    self.last_yarn_hover = hover;
                    unsafe {
                        let _: () = msg1(self.yarn_hit_panel, c"setIgnoresMouseEvents:", if hover { NO } else { YES });
                    }
                }
                let hr_s = (self.yarn.r * 2.4).ceil().max(72.0) as f64;
                let prim_h = Self::primary_screen_height();
                let h_left = ycx as f64 - hr_s * 0.5;
                let h_bottom = prim_h - (ycy as f64 + hr_s * 0.5);
                if (h_left - self.last_yarn_hit_rect.origin.x).abs() >= 0.5
                    || (h_bottom - self.last_yarn_hit_rect.origin.y).abs() >= 0.5
                {
                    let hrect = CGRect::new(h_left, h_bottom, hr_s, hr_s);
                    self.last_yarn_hit_rect = hrect;
                    unsafe {
                        ca_transaction_begin_no_actions();
                        let _: () = msg2(self.yarn_hit_panel, c"setFrame:display:", hrect, NO);
                        ca_transaction_commit();
                    }
                }
            }

            let ripple_info = if let Some(mut rp) = self.ripples {
                rp.t += dt;
                if rp.t >= 0.5 {
                    self.ripples = None;
                    None
                } else {
                    self.ripples = Some(rp);
                    Some((rp.x, rp.y, rp.t / 0.5, rp.s))
                }
            } else {
                None
            };

            // Compact deadband Metal overlay around the pet (~19x fewer pixels than full-screen -> minimal GPU & WindowServer work)
            let prim_h = Self::primary_screen_height();
            let eff_scale = self.prefs.scale.max(1.0);
            let ov_sz = (280.0 * eff_scale).ceil() as f64;
            let ideal_cg_x = (out.x as f64 - ov_sz * 0.5).round();
            let ideal_cg_y = (out.y as f64 - ov_sz * 0.62).round();
            let cur_x = self.overlay_cg_rect.origin.x;
            let cur_y = self.overlay_cg_rect.origin.y;
            let cur_w = self.overlay_cg_rect.size.width;
            let need_shift = cur_w < 10.0
                || (cur_w - ov_sz).abs() > 0.5
                || (self.screen_scale - self.overlay_surface.scale).abs() > 0.01
                || (out.x as f64 - cur_x) < 100.0 * eff_scale as f64
                || (out.x as f64 - cur_x) > ov_sz - 100.0 * eff_scale as f64
                || (out.y as f64 - cur_y) < 135.0 * eff_scale as f64
                || (out.y as f64 - cur_y) > ov_sz - 60.0 * eff_scale as f64;
            let (ov_cg_x, ov_cg_y) = if need_shift {
                (ideal_cg_x, ideal_cg_y)
            } else {
                (cur_x, cur_y)
            };

            let vp_sz = ov_sz as f32;
            let anchor_local_x = out.x - ov_cg_x as f32;
            let anchor_local_y = out.y - ov_cg_y as f32;

            pack_appearance_frame_opts(
                &mut self.gpu_frame,
                self.prefs.appearance,
                &out.pose,
                out.scale,
                vp_sz,
                vp_sz,
                anchor_local_x,
                anchor_local_y,
                ripple_info,
                self.prefs.show_bones,
            );
            let dot_local_x = out.hotspot_x - ov_cg_x as f32;
            let dot_local_y = out.hotspot_y - ov_cg_y as f32;
            let want_dot = self.prefs.cursor_replace
                && !self.menu_open
                && !self.retreat_tracker.active
                && !self.cursor.hw_active();
            let dot_in_ov = want_dot
                && dot_local_x >= 12.0
                && dot_local_x <= vp_sz - 12.0
                && dot_local_y >= 12.0
                && dot_local_y <= vp_sz - 12.0;

            let dot_opt = if dot_in_ov {
                Some(GpuDotUniforms {
                    geom: [dot_local_x, dot_local_y, 4.4, 2.5],
                    opts: [1.0, if self.dot_pressed { 0.84 } else { 1.0 }, 0.18, 0.0],
                })
            } else {
                None
            };
            let dot_sig = dot_opt.as_ref().map(|d| [
                d.geom[0], d.geom[1], d.geom[2], d.geom[3],
                d.opts[0], d.opts[1], d.opts[2], d.opts[3],
            ]);
            let sig = scene_signature(Some(&self.gpu_frame), dot_sig, None);
            if need_shift || sig != self.last_overlay_sig || !self.overlay_visible {
                self.last_overlay_sig = sig;
                let pet_rect = pet_tight_rect(&self.gpu_frame, vp_sz, vp_sz);
                unsafe {
                    if need_shift {
                        self.overlay_cg_rect = CGRect::new(ov_cg_x, ov_cg_y, ov_sz, ov_sz);
                        let cocoa_rect = CGRect::new(ov_cg_x, prim_h - (ov_cg_y + ov_sz), ov_sz, ov_sz);
                        self.overlay_surface.set_presents_with_tx(true);
                        ca_transaction_begin_no_actions();
                        let _: () = msg2(self.overlay_panel, c"setFrame:display:", cocoa_rect, NO);
                        self.overlay_surface.resize(ov_sz, ov_sz, self.screen_scale);
                        self.metal.render_scene(
                            &mut self.overlay_surface,
                            [0.0, 0.0, 0.0, 0.0],
                            &[],
                            &[(&self.gpu_frame, pet_rect)],
                            dot_opt.as_ref(),
                        );
                        ca_transaction_commit();
                    } else {
                        self.overlay_surface.set_presents_with_tx(false);
                        self.metal.render_scene(
                            &mut self.overlay_surface,
                            [0.0, 0.0, 0.0, 0.0],
                            &[],
                            &[(&self.gpu_frame, pet_rect)],
                            dot_opt.as_ref(),
                        );
                    }
                }
            }

            // Fallback standalone dot panel only during long dashes when pointer separates from pet window
            if want_dot && !dot_in_ov {
                unsafe {
                    let img = if self.dot_pressed { self.dot_img_down } else { self.dot_img_up };
                    if self.dot_pressed != self.dot_pressed_shown {
                        self.dot_pressed_shown = self.dot_pressed;
                        let _: () = msg1(self.dot_view, c"setImage:", img);
                    }
                    let dx = (out.hotspot_x as f64 - 12.0).round();
                    let dy = (prim_h - (out.hotspot_y as f64 + 12.0)).round();
                    let moved_d = (dx - self.last_dot_origin.0).abs() >= 0.5 || (dy - self.last_dot_origin.1).abs() >= 0.5;
                    if moved_d || !self.dot_visible {
                        self.last_dot_origin = (dx, dy);
                        ca_transaction_begin_no_actions();
                        let _: () = msg2(
                            self.dot_panel,
                            c"setFrame:display:",
                            CGRect::new(dx, dy, 24.0, 24.0),
                            NO,
                        );
                        if !self.dot_visible {
                            self.dot_visible = true;
                            let _: () = msg1(self.dot_panel, c"orderFrontRegardless", NIL);
                        }
                        ca_transaction_commit();
                    }
                }
            } else if self.dot_visible {
                self.dot_visible = false;
                unsafe {
                    let _: () = msg1(self.dot_panel, c"orderOut:", NIL);
                }
            }

            if self.prefs.yarn {
                let (ycx, ycy) = self.yarn.center_2d();
                let y_sz = 300.0f64;
                let y_ideal_x = (ycx as f64 - y_sz * 0.5).round();
                let y_ideal_y = (ycy as f64 - y_sz * 0.5).round();
                let y_moved = self.yarn_cg_rect.size.width < 10.0
                    || (self.screen_scale - self.yarn_surface.scale).abs() > 0.01
                    || (y_ideal_x - self.yarn_cg_rect.origin.x).abs() >= 0.5
                    || (y_ideal_y - self.yarn_cg_rect.origin.y).abs() >= 0.5;
                let yu = self.yarn.pack_uniforms(y_sz as f32, y_sz as f32, y_ideal_x as f32, y_ideal_y as f32);
                let y_sig = scene_signature(None, None, Some(&yu));
                if y_moved || y_sig != self.last_yarn_sig || !self.yarn_visible {
                    self.last_yarn_sig = y_sig;
                    let y_rect = yarn_tight_rect(&yu, y_sz as f32, y_sz as f32);
                    unsafe {
                        if y_moved {
                            self.yarn_cg_rect = CGRect::new(y_ideal_x, y_ideal_y, y_sz, y_sz);
                            let cocoa_y = CGRect::new(y_ideal_x, prim_h - (y_ideal_y + y_sz), y_sz, y_sz);
                            self.yarn_surface.set_presents_with_tx(true);
                            ca_transaction_begin_no_actions();
                            let _: () = msg2(self.yarn_panel, c"setFrame:display:", cocoa_y, NO);
                            self.yarn_surface.resize(y_sz, y_sz, self.screen_scale);
                            self.metal.render_scene(
                                &mut self.yarn_surface,
                                [0.0, 0.0, 0.0, 0.0],
                                &[(&yu, y_rect)],
                                &[],
                                None,
                            );
                            ca_transaction_commit();
                        } else {
                            self.yarn_surface.set_presents_with_tx(false);
                            self.metal.render_scene(
                                &mut self.yarn_surface,
                                [0.0, 0.0, 0.0, 0.0],
                                &[(&yu, y_rect)],
                                &[],
                                None,
                            );
                        }
                    }
                }
            }
            }
        } else if !studio_owns_audio {
            self.audio.update_loops(PetState::Idle, now_ms);
        }

        self.sync_cursor_visibility(true, now_ms);

        // Adaptive frame pacing: smooth 60 Hz active motion, 15 Hz settled Idle/Sit, 8 Hz Sleep/Offscreen
        let input_active = (now_ms - self.last_input_ms) < 500.0 || self.dot_pressed;
        let yarn_moving = self.yarn_held
            || (self.prefs.yarn && (self.yarn.vx.hypot(self.yarn.vz) > 4.0 || self.yarn.y > 0.5));
        let desktop_hz = if self.paused || self.inside_studio || self.screenshot_ui_active {
            8.0
        } else if self.retreat_tracker.active {
            if self.controller.is_offscreen() { 8.0 } else { self.max_fps }
        } else if input_active || desktop_away > 1.0 || self.ripples.is_some() || yarn_moving {
            self.max_fps
        } else {
            match desktop_state {
                PetState::Sleep => 8.0,
                PetState::Idle | PetState::Sit => 15.0,
                _ => self.max_fps,
            }
        };
        let target_hz = if studio_on_screen {
            self.studio.desired_hz().max(desktop_hz).min(self.max_fps)
        } else {
            desktop_hz.min(self.max_fps)
        };
        if !self.timer.is_null() {
            unsafe {
                CFRunLoopTimerSetNextFireDate(self.timer, CFAbsoluteTimeGetCurrent() + 1.0 / target_hz);
            }
        }
    }

    fn rebuild_menu(&mut self) {
        unsafe {
            let _: () = msg0(self.menu, c"removeAllItems");
            let add_item = |menu: Id, title: &str, action: Option<&std::ffi::CStr>, tag: isize, checked: bool, key: &str| -> Id {
                let act = action.map_or(null_mut(), |s| sel(s));
                let item: Id = msg3(
                    msg0::<Id>(cls(c"NSMenuItem"), c"alloc"),
                    c"initWithTitle:action:keyEquivalent:",
                    ns_string(title),
                    act,
                    ns_string(key),
                );
                if action.is_some() {
                    let _: () = msg1(item, c"setTarget:", self.handler_obj);
                }
                let _: () = msg1(item, c"setTag:", tag);
                if checked {
                    let _: () = msg1(item, c"setState:", 1isize);
                }
                let _: () = msg1(menu, c"addItem:", item);
                let _: () = msg0(item, c"release");
                item
            };

            add_item(self.menu, "Open Pet cursor Window", Some(c"onOpenStudio:"), 0, false, "");
            if !self.listen_access_ok {
                add_item(
                    self.menu,
                    "Enable Global Scroll & Keys...",
                    Some(c"onRequestScrollPermission:"),
                    0,
                    false,
                    "",
                );
            }
            let _: () = msg1(self.menu, c"addItem:", msg0::<Id>(cls(c"NSMenuItem"), c"separatorItem"));

            add_item(self.menu, "Active on Desktop", Some(c"onTogglePause:"), 0, !self.paused, "");
            add_item(
                self.menu,
                "Hide Arrow (Minimal Dot)",
                Some(c"onToggleCursorReplace:"),
                0,
                self.prefs.cursor_replace,
                "",
            );
            add_item(
                self.menu,
                "Desktop Yarn Ball",
                Some(c"onToggleYarn:"),
                0,
                self.prefs.yarn,
                "",
            );

            let _: () = msg1(self.menu, c"addItem:", msg0::<Id>(cls(c"NSMenuItem"), c"separatorItem"));

            let pet_parent = add_item(
                self.menu,
                &format!("Animal: {}", self.prefs.appearance.species.label()),
                None,
                0,
                false,
                "",
            );
            let pet_sub: Id = msg0(cls(c"NSMenu"), c"new");
            for &cat in &PetCategory::ALL {
                let c_active = self.prefs.appearance.species.category() == cat;
                let cat_item = add_item(pet_sub, cat.label(), None, 0, c_active, "");
                let cat_menu: Id = msg0(cls(c"NSMenu"), c"new");
                for &sp in cat.species() {
                    add_item(
                        cat_menu,
                        sp.label(),
                        Some(c"onSelectSpecies:"),
                        sp as isize,
                        sp == self.prefs.appearance.species,
                        "",
                    );
                }
                let _: () = msg1(cat_item, c"setSubmenu:", cat_menu);
                let _: () = msg0(cat_menu, c"release");
            }
            let _: () = msg1(pet_sub, c"addItem:", msg0::<Id>(cls(c"NSMenuItem"), c"separatorItem"));
            add_item(
                pet_sub,
                "Shading: Soft light and shadow",
                Some(c"onToggleShading:"),
                0,
                self.prefs.appearance.shading,
                "",
            );
            let _: () = msg1(pet_parent, c"setSubmenu:", pet_sub);
            let _: () = msg0(pet_sub, c"release");

            let size_parent = add_item(self.menu, &format!("Size: {:.2}x", self.prefs.scale), None, 0, false, "");
            let size_sub: Id = msg0(cls(c"NSMenu"), c"new");
            for (idx, (lbl, s)) in [
                ("Small (0.85x)", 0.85f32),
                ("Normal (1.00x)", 1.00),
                ("Large (1.30x)", 1.30),
                ("Giant (1.65x)", 1.65),
            ]
            .into_iter()
            .enumerate()
            {
                add_item(
                    size_sub,
                    lbl,
                    Some(c"onSelectSize:"),
                    idx as isize,
                    (self.prefs.scale - s).abs() < 0.08,
                    "",
                );
            }
            let _: () = msg1(size_parent, c"setSubmenu:", size_sub);
            let _: () = msg0(size_sub, c"release");

            let snd_lbl = if self.prefs.sound {
                format!("Sound: On ({}%)", (self.prefs.volume * 100.0).round() as i32)
            } else {
                "Sound: Muted".to_string()
            };
            let snd_parent = add_item(self.menu, &snd_lbl, None, 0, false, "");
            let snd_sub: Id = msg0(cls(c"NSMenu"), c"new");
            add_item(snd_sub, "Sound Enabled", Some(c"onToggleSound:"), 0, self.prefs.sound, "");
            let _: () = msg1(snd_sub, c"addItem:", msg0::<Id>(cls(c"NSMenuItem"), c"separatorItem"));
            for (idx, pct) in [25i32, 50, 75, 100].into_iter().enumerate() {
                add_item(
                    snd_sub,
                    &format!("Volume {pct}%"),
                    Some(c"onSelectVolume:"),
                    idx as isize,
                    ((self.prefs.volume * 100.0).round() as i32 - pct).abs() <= 5,
                    "",
                );
            }
            let _: () = msg1(snd_parent, c"setSubmenu:", snd_sub);
            let _: () = msg0(snd_sub, c"release");

            let _: () = msg1(self.menu, c"addItem:", msg0::<Id>(cls(c"NSMenuItem"), c"separatorItem"));
            let upd_title = match current_state() {
                UpdateState::Available { version, .. } => format!("Install Update v{version}..."),
                UpdateState::Checking => "Checking for Updates...".to_string(),
                UpdateState::Downloading { version } => format!("Downloading v{version}..."),
                UpdateState::Installing { version } => format!("Installing v{version}..."),
                _ => format!("Check for Updates (v{APP_VERSION})..."),
            };
            add_item(self.menu, "Buy me a coffee...", Some(c"onOpenSupport:"), 0, false, "");
            add_item(self.menu, &upd_title, Some(c"onCheckUpdates:"), 0, false, "");
            add_item(self.menu, "Quit Pet cursor", Some(c"onQuit:"), 0, false, "q");
        }
    }
}

extern "C" fn timer_callout(_timer: *mut c_void, info: *mut c_void) {
    if info.is_null() {
        return;
    }
    let state = unsafe { &mut *(info as *mut AppState) };
    state.tick();
}

unsafe fn dispatch_scroll_event(ev: Id, is_global: bool) {
    if ev.is_null() {
        return;
    }
    let precise: i8 = msg0(ev, c"hasPreciseScrollingDeltas");
    let dx: f64 = msg0(ev, c"scrollingDeltaX");
    let dy: f64 = msg0(ev, c"scrollingDeltaY");
    let mul = if precise != 0 { 1.5 } else { 18.0 };
    let sx = (-dx * mul) as f32;
    let sy = (-dy * mul) as f32;
    if sx.abs() < 0.01 && sy.abs() < 0.01 {
        return;
    }
    let now_ms = CACurrentMediaTime() * 1000.0;
    with_state(|st| {
        if st.studio.visible && st.studio.pointer_inside {
            st.last_input_ms = now_ms;
            st.last_scroll_ev_ms = now_ms;
            if !is_global && st.studio.tab() == StudioTab::SpriteSheet {
                st.studio.on_scroll(sx, sy, now_ms);
            }
        } else if !st.paused && !st.inside_studio && (!is_global || (now_ms - st.last_tap_scroll_ms) > 100.0) {
            st.last_input_ms = now_ms;
            st.last_scroll_ev_ms = now_ms;
            st.prev_ev_counts[3] = CGEventSourceCounterForEventType(1, 22);
            st.last_tap_ev_ms[3] = now_ms;
            st.controller.scroll(sx, sy, now_ms);
            if !st.timer.is_null() {
                CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
            }
        }
    });
}

unsafe extern "C" fn on_global_scroll_block(_block: *const c_void, ev: Id) {
    dispatch_scroll_event(ev, true);
}

unsafe extern "C" fn on_local_scroll_block(_block: *const c_void, ev: Id) -> Id {
    dispatch_scroll_event(ev, false);
    ev
}

static SCROLL_DESC: BlockDescriptor = BlockDescriptor {
    reserved: 0,
    size: std::mem::size_of::<GlobalBlock>(),
};

static LOCAL_SCROLL_DESC: BlockDescriptor = BlockDescriptor {
    reserved: 0,
    size: std::mem::size_of::<GlobalMonitorBlock>(),
};

unsafe extern "C" fn event_tap_cb(
    _proxy: *mut c_void,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef {
    if user_info.is_null() || event.is_null() {
        return event;
    }
    let st = &mut *(user_info as *mut AppState);
    if event_type == 0xFFFF_FFFE || event_type == 0xFFFF_FFFF {
        if !st.event_tap.is_null() {
            CGEventTapEnable(st.event_tap, true);
        }
        if !st.key_tap.is_null() {
            CGEventTapEnable(st.key_tap, true);
        }
        return event;
    }

    let now_ms = CACurrentMediaTime() * 1000.0;
    if event_type == 10 {
        let flags = CGEventGetFlags(event);
        let cmd = (flags & 0x0010_0000) != 0;
        let opt = (flags & 0x0008_0000) != 0;
        if cmd && opt {
            match CGEventGetIntegerValueField(event, 9) {
                8 => {
                    st.paused = !st.paused;
                    st.sync_cursor_visibility(true, now_ms);
                    st.rebuild_menu();
                }
                46 => {
                    st.prefs.cursor_replace = !st.prefs.cursor_replace;
                    st.prefs.save();
                    st.sync_cursor_visibility(true, now_ms);
                    st.rebuild_menu();
                }
                16 => {
                    st.prefs.yarn = !st.prefs.yarn;
                    if st.prefs.yarn {
                        st.sync_yarn_bounds(true);
                    }
                    st.prefs.save();
                    st.sync_cursor_visibility(true, now_ms);
                    st.rebuild_menu();
                }
                _ => {}
            }
        }
        return event;
    }

    if event_type == 14 {
        let _pool = AutoreleasePool::new();
        let nsev: Id = msg1(cls(c"NSEvent"), c"eventWithCGEvent:", event);
        if !nsev.is_null() {
            let sub: i16 = msg0(nsev, c"subtype");
            if sub == 8 {
                let d1: isize = msg0(nsev, c"data1");
                let key_code = (d1 >> 16) & 0xFFFF;
                let key_down = ((d1 >> 8) & 0xFF) == 0x0A;
                if key_down && !is_update_locked() && (key_code == 0 || key_code == 1 || key_code == 7) {
                    let loud = if key_code == 0 { 1.0 } else { 0.0 };
                    st.last_tap_vol_ms = now_ms;
                    if st.inside_studio {
                        st.studio.trigger_volume_key(loud);
                    } else if !st.paused {
                        st.last_input_ms = now_ms;
                        st.controller.meow(loud);
                    }
                }
            }
        }
        return event;
    }

    if st.paused || st.inside_studio || is_update_locked() {
        return event;
    }

    let loc = CGEventGetLocation(event);
    let x = loc.x as f32;
    let y = loc.y as f32;
    st.last_poll_pos = (x, y);

    match event_type {
        5 | 6 | 7 | 27 => {
            st.last_input_ms = now_ms;
            st.controller.pointer_move(x, y, now_ms);
            let now_s = CACurrentMediaTime();
            if !st.timer.is_null() && now_s - st.last_tick_s >= 1.0 / st.max_fps.max(60.0) {
                CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
            }
        }
        1 => {
            st.tap_verified = true;
            st.last_input_ms = now_ms;
            st.prev_btns[0] = true;
            st.prev_ev_counts[0] = CGEventSourceCounterForEventType(0, 1);
            st.last_tap_ev_ms[0] = now_ms;
            st.last_press_ms[0] = now_ms;
            let ctrl = (CGEventGetFlags(event) & 0x0004_0000) != 0;
            if !st.yarn_held {
                st.controller.press(if ctrl { SwatSide::Right } else { SwatSide::Left }, x, y, now_ms);
            }
            if !st.timer.is_null() {
                CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
            }
        }
        3 => {
            st.tap_verified = true;
            st.last_input_ms = now_ms;
            st.prev_btns[1] = true;
            st.prev_ev_counts[1] = CGEventSourceCounterForEventType(0, 3);
            st.last_tap_ev_ms[1] = now_ms;
            st.last_press_ms[1] = now_ms;
            st.controller.press(SwatSide::Right, x, y, now_ms);
            if !st.timer.is_null() {
                CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
            }
        }
        25 => {
            st.tap_verified = true;
            st.last_input_ms = now_ms;
            st.prev_btns[2] = true;
            st.prev_ev_counts[2] = CGEventSourceCounterForEventType(0, 25);
            st.last_tap_ev_ms[2] = now_ms;
            st.last_press_ms[2] = now_ms;
            if CGEventGetIntegerValueField(event, 3) == 2 {
                st.controller.press(SwatSide::Both, x, y, now_ms);
            }
            if !st.timer.is_null() {
                CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
            }
        }
        22 => {
            let continuous = CGEventGetIntegerValueField(event, 88) != 0;
            let (sx, sy) = if continuous {
                let mut dy = CGEventGetIntegerValueField(event, 96) as f32;
                let mut dx = CGEventGetIntegerValueField(event, 97) as f32;
                if dy.abs() < 0.01 && dx.abs() < 0.01 {
                    dy = CGEventGetDoubleValueField(event, 93) as f32 * 10.0;
                    dx = CGEventGetDoubleValueField(event, 94) as f32 * 10.0;
                }
                (-dx * 1.5, -dy * 1.5)
            } else {
                let mut dy = CGEventGetDoubleValueField(event, 93) as f32 * 18.0;
                let mut dx = CGEventGetDoubleValueField(event, 94) as f32 * 18.0;
                if dy.abs() < 0.01 && dx.abs() < 0.01 {
                    dy = CGEventGetIntegerValueField(event, 11) as f32 * 18.0;
                    dx = CGEventGetIntegerValueField(event, 12) as f32 * 18.0;
                }
                if dy.abs() < 0.01 && dx.abs() < 0.01 {
                    dy = CGEventGetIntegerValueField(event, 96) as f32 * 1.8;
                    dx = CGEventGetIntegerValueField(event, 97) as f32 * 1.8;
                }
                (-dx, -dy)
            };
            if sx.abs() >= 0.01 || sy.abs() >= 0.01 {
                st.last_input_ms = now_ms;
                st.last_scroll_ev_ms = now_ms;
                st.last_tap_scroll_ms = now_ms;
                st.prev_ev_counts[3] = CGEventSourceCounterForEventType(1, 22);
                st.last_tap_ev_ms[3] = now_ms;
                st.controller.scroll(sx, sy, now_ms);
                if !st.timer.is_null() {
                    CFRunLoopTimerSetNextFireDate(st.timer, CFAbsoluteTimeGetCurrent());
                }
            }
        }
        _ => {}
    }
    event
}

static mut GLOBAL_STATE: *mut AppState = null_mut();

unsafe fn with_state<F: FnOnce(&mut AppState)>(f: F) {
    if !GLOBAL_STATE.is_null() {
        f(&mut *GLOBAL_STATE);
    }
}

extern "C" fn app_reopen(_self: Id, _sel: *mut c_void, _app: Id, _has_visible: i8) -> i8 {
    unsafe {
        with_state(|st| {
            st.studio.show_and_focus();
        });
    }
    YES
}

extern "C" fn app_will_terminate(_self: Id, _sel: *mut c_void, _notif: Id) {
    unsafe {
        with_state(|st| {
            st.cursor.maintain_hidden(false, false, 0, 0.0);
        });
    }
}

extern "C" fn menu_will_open(_self: Id, _sel: *mut c_void, _menu: Id) {
    unsafe {
        with_state(|st| {
            st.menu_open = true;
            st.sync_cursor_visibility(true, CACurrentMediaTime() * 1000.0);
            st.rebuild_menu();
        });
    }
}

extern "C" fn menu_did_close(_self: Id, _sel: *mut c_void, _menu: Id) {
    unsafe {
        with_state(|st| {
            st.menu_open = false;
            st.sync_cursor_visibility(true, CACurrentMediaTime() * 1000.0);
        });
    }
}

extern "C" fn on_open_studio(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.studio.show_and_focus();
        });
    }
}

extern "C" fn on_request_scroll_permission(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.request_global_scroll_access();
        });
    }
}

extern "C" fn on_toggle_pause(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.paused = !st.paused;
            st.sync_cursor_visibility(true, CACurrentMediaTime() * 1000.0);
            st.rebuild_menu();
        });
    }
}

extern "C" fn on_toggle_cursor_replace(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.prefs.cursor_replace = !st.prefs.cursor_replace;
            st.prefs.save();
            st.sync_cursor_visibility(true, CACurrentMediaTime() * 1000.0);
            st.rebuild_menu();
        });
    }
}

extern "C" fn on_toggle_yarn(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.prefs.yarn = !st.prefs.yarn;
            if st.prefs.yarn {
                st.sync_yarn_bounds(true);
            }
            st.prefs.save();
            st.sync_cursor_visibility(true, CACurrentMediaTime() * 1000.0);
            st.rebuild_menu();
        });
    }
}

extern "C" fn on_select_species(_self: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag: isize = msg0(sender, c"tag");
        with_state(|st| {
            if let Some(sp) = SpeciesId::from_index(tag as usize) {
                let app = PetAppearance::from_species(sp).with_shading(st.prefs.appearance.shading);
                st.prefs.appearance = app;
                st.controller.set_appearance(app);
                st.audio.set_appearance(app);
                st.prefs.save();
                st.rebuild_menu();
                st.studio.sync_header_state(
                    &st.metal,
                    app,
                    st.paused,
                    st.prefs.cursor_replace,
                    st.prefs.sound,
                    st.prefs.volume,
                    st.listen_access_ok,
                );
            }
        });
    }
}

extern "C" fn on_toggle_shading(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.prefs.appearance.shading = !st.prefs.appearance.shading;
            let app = st.prefs.appearance;
            st.controller.set_appearance(app);
            st.prefs.save();
            st.rebuild_menu();
            st.studio.sync_header_state(
                &st.metal,
                app,
                st.paused,
                st.prefs.cursor_replace,
                st.prefs.sound,
                st.prefs.volume,
                st.listen_access_ok,
            );
        });
    }
}

extern "C" fn on_select_size(_self: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag: isize = msg0(sender, c"tag");
        const SIZES: [f32; 4] = [0.85, 1.00, 1.30, 1.65];
        with_state(|st| {
            if let Some(&s) = SIZES.get(tag as usize) {
                st.prefs.scale = s;
                st.sync_scale();
                st.sync_yarn_bounds(false);
                st.prefs.save();
                st.rebuild_menu();
            }
        });
    }
}

extern "C" fn on_toggle_sound(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.prefs.sound = !st.prefs.sound;
            st.audio.set_enabled(st.prefs.sound);
            st.prefs.save();
            st.rebuild_menu();
        });
    }
}

extern "C" fn on_select_volume(_self: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag: isize = msg0(sender, c"tag");
        const VOLS: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
        with_state(|st| {
            if let Some(&v) = VOLS.get(tag as usize) {
                st.prefs.sound = true;
                st.prefs.volume = v;
                st.audio.set_enabled(true);
                st.audio.set_volume(v);
                st.controller.meow(if v > 0.5 { 1.0 } else { 0.0 });
                st.prefs.save();
                st.rebuild_menu();
            }
        });
    }
}

extern "C" fn on_quit(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.cursor.maintain_hidden(false, false, 0, 0.0);
            st._instance_lock_file.take();
            if !st.timer.is_null() {
                CFRunLoopTimerInvalidate(st.timer);
            }
            if !st.event_tap.is_null() {
                CFMachPortInvalidate(st.event_tap);
            }
            if !st.key_tap.is_null() {
                CFMachPortInvalidate(st.key_tap);
            }
        });
        let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
        let _: () = msg1(app, c"terminate:", NIL);
    }
}

extern "C" fn on_check_updates(_self: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        with_state(|st| {
            st.trigger_update_action(true);
        });
    }
}

extern "C" fn on_open_support(_self: Id, _sel: *mut c_void, _sender: Id) {
    open_url(BUY_ME_A_COFFEE_URL);
}

extern "C" fn yarn_mouse_down(_self: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        let loc: CGPoint = msg0(cls(c"NSEvent"), c"mouseLocation");
        let sh = AppState::primary_screen_height();
        let gx = loc.x as f32;
        let gy = (sh - loc.y) as f32;
        with_state(|st| {
            let (ycx, ycy) = st.yarn.center_2d();
            if (gx - ycx).hypot(gy - ycy) <= st.yarn.r + 22.0 {
                st.yarn_held = true;
                st.controller.pointer_move(gx, gy, CACurrentMediaTime() * 1000.0);
                st.controller.grab(
                    st.yarn.r * 1.45 / st.prefs.scale,
                    st.yarn.r * crate::math::COS_E,
                    None,
                );
            }
        });
    }
}

extern "C" fn yarn_mouse_dragged(_self: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        let loc: CGPoint = msg0(cls(c"NSEvent"), c"mouseLocation");
        let sh = AppState::primary_screen_height();
        let gx = loc.x as f32;
        let gy = (sh - loc.y) as f32;
        with_state(|st| {
            if st.yarn_held {
                st.controller.pointer_move(gx, gy, CACurrentMediaTime() * 1000.0);
            }
        });
    }
}

extern "C" fn yarn_mouse_up(_self: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        with_state(|st| {
            if st.yarn_held {
                st.yarn_held = false;
                st.controller.drop();
                let spd = st.yarn.vx.hypot(st.yarn.vz);
                let cap = if spd < 60.0 { 0.0 } else { (1100.0 / spd).min(1.0) };
                st.yarn.vx *= cap;
                st.yarn.vz *= cap;
            }
        });
    }
}

extern "C" fn overlay_constrain_frame(_self: Id, _sel: Sel, rect: CGRect, _screen: Id) -> CGRect {
    rect
}

extern "C" fn overlay_ret_no(_self: Id, _sel: Sel) -> i8 {
    NO
}

unsafe fn register_classes() -> (Class, Class, Class) {
    let h_cls = objc_allocateClassPair(cls(c"NSObject"), c"CatMenuHandler".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"applicationShouldHandleReopen:hasVisibleWindows:", app_reopen as *const c_void, c"c@:@c"),
        (c"applicationWillTerminate:", app_will_terminate as *const c_void, c"v@:@"),
        (c"menuWillOpen:", menu_will_open as *const c_void, c"v@:@"),
        (c"menuDidClose:", menu_did_close as *const c_void, c"v@:@"),
        (c"onOpenStudio:", on_open_studio as *const c_void, c"v@:@"),
        (c"onRequestScrollPermission:", on_request_scroll_permission as *const c_void, c"v@:@"),
        (c"onTogglePause:", on_toggle_pause as *const c_void, c"v@:@"),
        (c"onToggleCursorReplace:", on_toggle_cursor_replace as *const c_void, c"v@:@"),
        (c"onToggleYarn:", on_toggle_yarn as *const c_void, c"v@:@"),
        (c"onSelectSpecies:", on_select_species as *const c_void, c"v@:@"),
        (c"onToggleShading:", on_toggle_shading as *const c_void, c"v@:@"),
        (c"onSelectSize:", on_select_size as *const c_void, c"v@:@"),
        (c"onToggleSound:", on_toggle_sound as *const c_void, c"v@:@"),
        (c"onSelectVolume:", on_select_volume as *const c_void, c"v@:@"),
        (c"onCheckUpdates:", on_check_updates as *const c_void, c"v@:@"),
        (c"onOpenSupport:", on_open_support as *const c_void, c"v@:@"),
        (c"onQuit:", on_quit as *const c_void, c"v@:@"),
    ] {
        class_addMethod(h_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(h_cls);

    let y_cls = objc_allocateClassPair(cls(c"NSView"), c"CatYarnView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"mouseDown:", yarn_mouse_down as *const c_void, c"v@:@"),
        (c"mouseDragged:", yarn_mouse_dragged as *const c_void, c"v@:@"),
        (c"mouseUp:", yarn_mouse_up as *const c_void, c"v@:@"),
    ] {
        class_addMethod(y_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(y_cls);

    let p_cls = objc_allocateClassPair(cls(c"NSPanel"), c"CatOverlayPanel".as_ptr(), 0);
    objc_registerClassPair(p_cls);
    let _ = class_addMethod(
        p_cls,
        sel(c"constrainFrameRect:toScreen:"),
        overlay_constrain_frame as *const c_void,
        c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}@".as_ptr(),
    );
    let _ = class_addMethod(p_cls, sel(c"canBecomeKeyWindow"), overlay_ret_no as *const c_void, c"c@:".as_ptr());
    let _ = class_addMethod(p_cls, sel(c"canBecomeMainWindow"), overlay_ret_no as *const c_void, c"c@:".as_ptr());

    (h_cls, y_cls, p_cls)
}

unsafe fn make_overlay_panel(panel_cls: Class, rect: CGRect, level: isize, ignores_mouse: bool, custom_view_cls: Option<Class>) -> Id {
    // Nonactivating borderless NSPanel without setFloatingPanel: preserves true kCGMaximumWindowLevel (2147483631)
    let panel: Id = msg4(
        msg0::<Id>(panel_cls, c"alloc"),
        c"initWithContentRect:styleMask:backing:defer:",
        rect,
        1usize << 7,
        2usize,
        NO,
    );
    let _: () = msg1(panel, c"setOpaque:", NO);
    let clear: Id = msg0(cls(c"NSColor"), c"clearColor");
    let _: () = msg1(panel, c"setBackgroundColor:", clear);
    let _: () = msg1(panel, c"setHasShadow:", NO);
    let _: () = msg1(panel, c"setLevel:", level);
    let _: () = msg1(panel, c"setIgnoresMouseEvents:", if ignores_mouse { YES } else { NO });
    let _: () = msg1(panel, c"setHidesOnDeactivate:", NO);
    let _: () = msg1(panel, c"setCanHide:", NO);
    let _: () = msg1(panel, c"setExcludedFromWindowsMenu:", YES);
    let _: () = msg1(panel, c"setWorksWhenModal:", YES);
    let _: () = msg1(panel, c"setCollectionBehavior:", 1usize | 16 | 64 | 256);

    if let Some(vcls) = custom_view_cls {
        let view: Id = msg1(
            msg0::<Id>(vcls, c"alloc"),
            c"initWithFrame:",
            CGRect::new(0.0, 0.0, rect.size.width, rect.size.height),
        );
        let _: () = msg1(panel, c"setContentView:", view);
        let _: () = msg0(view, c"release");
    }
    panel
}

pub fn run_app() {
    unsafe {
        let _pool = AutoreleasePool::new();
        signal(2, on_sig);
        signal(15, on_sig);

        let demo_mode = std::env::args().any(|a| a == "--demo");
        let lock_file = if demo_mode {
            None
        } else {
            match acquire_single_instance_or_activate() {
                Some(f) => Some(f),
                None => return,
            }
        };
        check_for_updates_async();

        let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
        let _: i8 = msg1(app, c"setActivationPolicy:", 0isize);

        let (handler_cls, yarn_view_cls, overlay_panel_cls) = register_classes();
        let handler_obj: Id = msg0(handler_cls, c"new");
        let _: () = msg1(app, c"setDelegate:", handler_obj);

        // Standard Cocoa app menu so Cmd+W closes Studio (to Desktop Mode) and Cmd+Q quits cleanly
        let main_bar: Id = msg0(cls(c"NSMenu"), c"new");
        let app_item: Id = msg0(cls(c"NSMenuItem"), c"new");
        let app_menu: Id = msg0(cls(c"NSMenu"), c"new");
        let close_it: Id = msg3(
            msg0::<Id>(cls(c"NSMenuItem"), c"alloc"),
            c"initWithTitle:action:keyEquivalent:",
            ns_string("Close Studio"),
            sel(c"performClose:"),
            ns_string("w"),
        );
        let _: () = msg1(app_menu, c"addItem:", close_it);
        let quit_it: Id = msg3(
            msg0::<Id>(cls(c"NSMenuItem"), c"alloc"),
            c"initWithTitle:action:keyEquivalent:",
            ns_string("Quit Pet cursor"),
            sel(c"onQuit:"),
            ns_string("q"),
        );
        let _: () = msg1(quit_it, c"setTarget:", handler_obj);
        let _: () = msg1(app_menu, c"addItem:", quit_it);
        let _: () = msg1(app_item, c"setSubmenu:", app_menu);
        let _: () = msg1(main_bar, c"addItem:", app_item);
        let _: () = msg1(app, c"setMainMenu:", main_bar);
        for obj in [close_it, quit_it, app_menu, app_item, main_bar] {
            let _: () = msg0(obj, c"release");
        }

        let metal = MetalContext::new().expect("Metal initialization failed");
        let prefs = Prefs::load();
        let sys_rm = AppState::system_reduce_motion();
        let rm = prefs.reduced_motion || sys_rm;

        let ev0 = CGEventCreate(null_mut());
        let (init_x, init_y) = if !ev0.is_null() {
            let p = CGEventGetLocation(ev0);
            CFRelease(ev0);
            (p.x as f32, p.y as f32)
        } else {
            (720.0, 450.0)
        };

        let (s_rect, top_x, top_y, backing, max_fps) = AppState::active_screen_info(init_x, init_y);

        let mut controller = PetController::new_pet(prefs.appearance, init_x, init_y, prefs.scale, rm);
        controller.set_bounds(0.0, 0.0);

        let mut yarn = YarnBall::new();
        yarn.set_bounds(
            top_x,
            top_x + s_rect.size.width as f32,
            top_y + 38.0,
            top_y + s_rect.size.height as f32 - 28.0,
            prefs.scale,
            true,
        );

        // Compact floating Metal overlay around the pet (~19x fewer pixels than fullscreen -> minimal GPU & WindowServer work)
        // Use kCGCursorWindowLevel (2147483630) so it stays above Dock/MenuBar while yielding to system screenshot pickers.
        let max_level = CGWindowLevelForKey(19) as isize;
        let ov_sz = (280.0 * prefs.scale.max(1.0)).ceil() as f64;
        let ov_init = CGRect::new(0.0, 0.0, ov_sz, ov_sz);
        let overlay_panel = make_overlay_panel(overlay_panel_cls, ov_init, max_level, true, None);
        let overlay_view: Id = msg0(overlay_panel, c"contentView");
        let overlay_surface = metal.create_surface(overlay_view, ov_sz, ov_sz, backing);

        let dot_panel = make_overlay_panel(overlay_panel_cls, CGRect::new(0.0, 0.0, 24.0, 24.0), max_level, true, None);
        let dot_view: Id = msg1(msg0::<Id>(cls(c"NSImageView"), c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 24.0, 24.0));
        let _: () = msg1(dot_panel, c"setContentView:", dot_view);
        let dot_bgra_up = metal.render_dot_offscreen_bgra(
            24.0,
            24.0,
            &GpuDotUniforms { geom: [12.0, 12.0, 4.4, 2.5], opts: [1.0, 1.0, 0.18, 0.0] },
            48,
            48,
        );
        let dot_bgra_down = metal.render_dot_offscreen_bgra(
            24.0,
            24.0,
            &GpuDotUniforms { geom: [12.0, 12.0, 4.4, 2.5], opts: [1.0, 0.84, 0.18, 0.0] },
            48,
            48,
        );
        let dot_img_up = nsimage_from_bgra(48, 48, &dot_bgra_up, 24.0, 24.0);
        let dot_img_down = nsimage_from_bgra(48, 48, &dot_bgra_down, 24.0, 24.0);
        if !dot_img_up.is_null() {
            let _: () = msg1(dot_view, c"setImage:", dot_img_up);
        }

        let yarn_panel = make_overlay_panel(overlay_panel_cls, CGRect::new(0.0, 0.0, 300.0, 300.0), max_level - 1, true, None);
        let yarn_view: Id = msg0(yarn_panel, c"contentView");
        let yarn_surface = metal.create_surface(yarn_view, 300.0, 300.0, backing);

        let yarn_hit_panel = make_overlay_panel(
            overlay_panel_cls,
            CGRect::new(0.0, 0.0, 80.0, 80.0),
            max_level - 1,
            true,
            Some(yarn_view_cls),
        );

        // Status bar icon + menu
        let status_bar: Id = msg0(cls(c"NSStatusBar"), c"systemStatusBar");
        let status_item: Id = msg1(status_bar, c"statusItemWithLength:", -1.0f64);
        let btn: Id = msg0(status_item, c"button");
        let sym: Id = msg2(
            cls(c"NSImage"),
            c"imageWithSystemSymbolName:accessibilityDescription:",
            ns_string("pawprint.fill"),
            ns_string("Pet cursor"),
        );
        if !sym.is_null() {
            let _: () = msg1(sym, c"setTemplate:", YES);
            let _: () = msg1(btn, c"setImage:", sym);
        } else {
            let _: () = msg1(btn, c"setTitle:", ns_string("Pet"));
        }
        let menu: Id = msg0(cls(c"NSMenu"), c"new");
        let _: () = msg1(menu, c"setDelegate:", handler_obj);
        let _: () = msg1(status_item, c"setMenu:", menu);

        let mut studio = StudioWindow::create(&metal, prefs.appearance, backing);
        if demo_mode {
            studio.visible = true;
        }
        let audio = AudioEngine::new_pet(prefs.appearance, prefs.sound, prefs.volume);

        let scroll_global_block = Box::leak(Box::new(GlobalBlock {
            isa: &raw const _NSConcreteGlobalBlock as *const c_void,
            flags: 1 << 28,
            reserved: 0,
            invoke: on_global_scroll_block,
            descriptor: &SCROLL_DESC,
        }));
        let scroll_global_mon: Id = msg2(
            cls(c"NSEvent"),
            c"addGlobalMonitorForEventsMatchingMask:handler:",
            1u64 << 22,
            scroll_global_block as *mut GlobalBlock as Id,
        );

        let scroll_local_block = Box::leak(Box::new(GlobalMonitorBlock {
            isa: &raw const _NSConcreteGlobalBlock as *const c_void,
            flags: 1 << 28,
            reserved: 0,
            invoke: on_local_scroll_block,
            descriptor: &LOCAL_SCROLL_DESC,
        }));
        let scroll_local_mon: Id = msg2(
            cls(c"NSEvent"),
            c"addLocalMonitorForEventsMatchingMask:handler:",
            1u64 << 22,
            scroll_local_block as *mut GlobalMonitorBlock as Id,
        );

        let drag_pb: Id = msg1(
            cls(c"NSPasteboard"),
            c"pasteboardWithName:",
            ns_string("Apple CFPasteboard drag"),
        );
        if !drag_pb.is_null() {
            let _: Id = msg0(drag_pb, c"retain");
        }
        let idle_drag_cc = if !drag_pb.is_null() {
            msg0(drag_pb, c"changeCount")
        } else {
            0
        };
        let listen_ok = AXIsProcessTrusted() != 0 || CGPreflightListenEventAccess() != 0;
        let state = Box::new(AppState {
            prefs: prefs.clone(),
            paused: false,
            menu_open: false,
            menu_shrink: 0.0,
            inside_studio: false,
            tap_verified: false,
            listen_access_ok: listen_ok,
            demo_mode,
            demo_start_s: CACurrentMediaTime(),
            demo_stage: 0,
            controller,
            yarn,
            yarn_held: false,
            prev_cat_pos: None,
            ripples: None,
            audio,
            cursor: CursorGuard::new(),
            metal,
            overlay_panel,
            overlay_surface,
            overlay_visible: false,
            overlay_cg_rect: CGRect::default(),
            last_overlay_sig: 0,
            dot_panel,
            dot_view,
            dot_img_up,
            dot_img_down,
            dot_pressed_shown: false,
            dot_visible: false,
            last_dot_origin: (0.0, 0.0),
            yarn_panel,
            yarn_surface,
            yarn_visible: false,
            yarn_cg_rect: CGRect::default(),
            last_yarn_sig: 0,
            screen_cocoa_rect: s_rect,
            screen_top: (top_x, top_y, s_rect.size.width as f32, s_rect.size.height as f32),
            screen_scale: backing,
            yarn_hit_panel,
            yarn_hit_visible: false,
            last_yarn_hit_rect: CGRect::default(),
            last_yarn_hover: false,
            studio,
            _status_item: status_item,
            menu,
            handler_obj,
            drag_pb,
            _scroll_global_mon: scroll_global_mon,
            _scroll_local_mon: scroll_local_mon,
            gpu_frame: Box::new(GpuFrame::default()),
            event_tap: null_mut(),
            key_tap: null_mut(),
            timer: null_mut(),
            last_tick_s: CACurrentMediaTime(),
            last_input_ms: CACurrentMediaTime() * 1000.0,
            last_listen_check_ms: CACurrentMediaTime() * 1000.0,
            last_scroll_ev_ms: -1e9,
            last_tap_scroll_ms: -1e9,
            last_fallback_scroll_ms: -1e9,
            last_poll_pos: (init_x, init_y),
            prev_btns: [false; 3],
            prev_ev_counts: [
                CGEventSourceCounterForEventType(0, 1),
                CGEventSourceCounterForEventType(0, 3),
                CGEventSourceCounterForEventType(0, 25),
                CGEventSourceCounterForEventType(1, 22),
            ],
            last_tap_ev_ms: [-1e9; 4],
            last_press_ms: [-1e9; 3],
            idle_drag_cc,
            desktop_file_drag: false,
            dot_pressed: false,
            max_fps,
            screenshot_ui_active: false,
            last_capture_check_ms: -1e9,
            retreat_tracker: MediaRetreatTracker::new(),
            last_media_probe_ms: -1e9,
            cached_media_playback: false,
            last_cursor_seed: 0,
            last_cursor_check_ms: -1e9,
            cached_cursor_blank: false,
            last_upd_check_poll_ms: -1e9,
            last_upd_state: UpdateState::Idle,
            manual_upd_pending: false,
            was_upd_locked: false,
            last_sys_vol: audio_output_volume_and_mute(),
            last_tap_vol_ms: -1e9,
            last_vol_poll_ms: -1e9,
            last_flag_check_ms: -1e9,
            _instance_lock_file: lock_file,
        });

        let state_ptr = Box::into_raw(state);
        GLOBAL_STATE = state_ptr;

        let pointer_mask: u64 = (1 << 1)
            | (1 << 3)
            | (1 << 5)
            | (1 << 6)
            | (1 << 7)
            | (1 << 22)
            | (1 << 25)
            | (1 << 27);
        let tap = CGEventTapCreate(1, 0, 1, pointer_mask, event_tap_cb, state_ptr as *mut c_void);
        if !tap.is_null() {
            (*state_ptr).event_tap = tap;
            let src = CFMachPortCreateRunLoopSource(null_mut(), tap, 0);
            CFRunLoopAddSource(CFRunLoopGetMain(), src, kCFRunLoopCommonModes);
            CFRelease(src);
        }
        let key_mask: u64 = (1 << 10) | (1 << 14);
        let ktap = CGEventTapCreate(1, 0, 1, key_mask, event_tap_cb, state_ptr as *mut c_void);
        if !ktap.is_null() {
            (*state_ptr).key_tap = ktap;
            let src = CFMachPortCreateRunLoopSource(null_mut(), ktap, 0);
            CFRunLoopAddSource(CFRunLoopGetMain(), src, kCFRunLoopCommonModes);
            CFRelease(src);
        }

        let mut ctx = CFRunLoopTimerContext {
            version: 0,
            info: state_ptr as *mut c_void,
            retain: null_mut(),
            release: null_mut(),
            copy_description: null_mut(),
        };
        let timer = CFRunLoopTimerCreate(
            null_mut(),
            CFAbsoluteTimeGetCurrent() + 0.01,
            100.0,
            0,
            0,
            timer_callout,
            &mut ctx,
        );
        (*state_ptr).timer = timer;
        CFRunLoopAddTimer(CFRunLoopGetMain(), timer, kCFRunLoopCommonModes);

        (*state_ptr).rebuild_menu();
        (*state_ptr).studio.sync_header_state(
            &(*state_ptr).metal,
            (*state_ptr).prefs.appearance,
            (*state_ptr).paused,
            (*state_ptr).prefs.cursor_replace,
            (*state_ptr).prefs.sound,
            (*state_ptr).prefs.volume,
            (*state_ptr).listen_access_ok,
        );
        (*state_ptr).tick();

        let _: () = msg0(app, c"run");
    }
}
