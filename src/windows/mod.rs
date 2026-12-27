#![allow(dead_code, non_camel_case_types, non_snake_case)]

use crate::audio::AudioEngine;
use crate::clips::{eval_clip, ClipId};
use crate::controller::{
    app_is_excluded_fullscreen, is_browser, is_dedicated_video_player, title_indicates_video,
    MediaRetreatTracker, PetController, PetState, SwatSide,
};
use crate::pose::{PetAppearance, PetCategory, SpeciesId};
use crate::raster::{pet_tight_rect, render_scene_bgra, yarn_tight_rect, GpuDotUniforms};
use crate::rig::{pack_appearance_frame_opts, scene_signature, GpuFrame};
use crate::studio_ui::{StudioCommand, StudioUi};
use crate::updater::{
    check_for_updates_async, current_state, is_update_locked, maybe_recheck_updates, open_url,
    UpdateState, APP_VERSION,
};
use crate::yarn::YarnBall;
use std::collections::VecDeque;
use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;

type Hwnd = *mut c_void;
type Hinstance = *mut c_void;
type Hdc = *mut c_void;
type Hbitmap = *mut c_void;
type Hicon = *mut c_void;
type Hcursor = *mut c_void;
type Hmenu = *mut c_void;
type Hhook = *mut c_void;
type Hgdiobj = *mut c_void;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct Size {
    cx: i32,
    cy: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: Hicon,
    h_cursor: Hcursor,
    hbr_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: Hicon,
}

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 3],
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct MsLlHookStruct {
    pt: Point,
    mouse_data: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
struct KbdLlHookStruct {
    vk_code: u32,
    scan_code: u32,
    flags: u32,
    time: u32,
    dw_extra_info: usize,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CursorInfo {
    cb_size: u32,
    flags: u32,
    h_cursor: Hcursor,
    pt_screen_pos: Point,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct MonitorInfo {
    cb_size: u32,
    rc_monitor: Rect,
    rc_work: Rect,
    dw_flags: u32,
}

#[repr(C)]
struct IconInfo {
    f_icon: i32,
    x_hotspot: u32,
    y_hotspot: u32,
    hbm_mask: Hbitmap,
    hbm_color: Hbitmap,
}

#[repr(C)]
struct NotifyIconDataW {
    cb_size: u32,
    h_wnd: Hwnd,
    u_id: u32,
    u_flags: u32,
    u_callback_message: u32,
    h_icon: Hicon,
    sz_tip: [u16; 128],
    dw_state: u32,
    dw_state_mask: u32,
    sz_info: [u16; 256],
    u_timeout_or_version: u32,
    sz_info_title: [u16; 64],
    dw_info_flags: u32,
    guid_item: [u8; 16],
    h_balloon_icon: Hicon,
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    f_erase: i32,
    rc_paint: Rect,
    f_restore: i32,
    f_inc_update: i32,
    rgb_reserved: [u8; 32],
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> Hinstance;
    fn GetModuleHandleA(name: *const i8) -> Hinstance;
    fn GetProcAddress(mod_: Hinstance, name: *const i8) -> *mut c_void;
    fn GetTickCount64() -> u64;
    fn GetCurrentThreadId() -> u32;
    fn CreateMutexW(attrs: *mut c_void, initial_owner: i32, name: *const u16) -> *mut c_void;
    fn GetLastError() -> u32;
    fn CloseHandle(h: *mut c_void) -> i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
    fn QueryFullProcessImageNameW(proc_h: *mut c_void, flags: u32, buf: *mut u16, size: *mut u32) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, coinit: u32) -> i32;
    fn CoCreateInstance(
        rclsid: *const [u8; 16],
        outer: *mut c_void,
        ctx: u32,
        riid: *const [u8; 16],
        ppv: *mut *mut c_void,
    ) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: Hmenu,
        inst: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize;
    fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
    fn UpdateWindow(hwnd: Hwnd) -> i32;
    fn DestroyWindow(hwnd: Hwnd) -> i32;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> isize;
    fn PostQuitMessage(code: i32);
    fn SetTimer(hwnd: Hwnd, id: usize, elapse: u32, cb: *mut c_void) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn SetWindowPos(hwnd: Hwnd, insert_after: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    fn SetWindowLongW(hwnd: Hwnd, idx: i32, new_long: i32) -> i32;
    fn GetWindowLongW(hwnd: Hwnd, idx: i32) -> i32;
    fn GetClientRect(hwnd: Hwnd, r: *mut Rect) -> i32;
    fn GetWindowRect(hwnd: Hwnd, r: *mut Rect) -> i32;
    fn GetCursorPos(pt: *mut Point) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn SetWindowsHookExW(id: i32, proc_: unsafe extern "system" fn(i32, usize, isize) -> isize, inst: Hinstance, tid: u32) -> Hhook;
    fn CallNextHookEx(hhk: Hhook, code: i32, wp: usize, lp: isize) -> isize;
    fn UnhookWindowsHookEx(hhk: Hhook) -> i32;
    fn GetSystemMetrics(idx: i32) -> i32;
    fn CreatePopupMenu() -> Hmenu;
    fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, item: *const u16) -> i32;
    fn TrackPopupMenu(menu: Hmenu, flags: u32, x: i32, y: i32, res: i32, hwnd: Hwnd, rect: *const Rect) -> i32;
    fn DestroyMenu(menu: Hmenu) -> i32;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn FindWindowW(cls: *const u16, title: *const u16) -> Hwnd;
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn GetClassNameW(hwnd: Hwnd, buf: *mut u16, max_cnt: i32) -> i32;
    fn GetWindowTextW(hwnd: Hwnd, buf: *mut u16, max_cnt: i32) -> i32;
    fn GetCursorInfo(pci: *mut CursorInfo) -> i32;
    fn GetIconInfo(hicon: Hicon, piconinfo: *mut IconInfo) -> i32;
    fn MonitorFromPoint(pt: Point, flags: u32) -> *mut c_void;
    fn MonitorFromWindow(hwnd: Hwnd, flags: u32) -> *mut c_void;
    fn GetMonitorInfoW(hmonitor: *mut c_void, lpmi: *mut MonitorInfo) -> i32;
    fn MessageBoxW(hwnd: Hwnd, text: *const u16, caption: *const u16, ty: u32) -> i32;
    fn CreateCursor(inst: Hinstance, xh: i32, yh: i32, w: i32, h: i32, and_bits: *const u8, xor_bits: *const u8) -> Hcursor;
    fn CopyImage(h: *mut c_void, ty: u32, cx: i32, cy: i32, flags: u32) -> *mut c_void;
    fn CopyIcon(hicon: Hicon) -> Hicon;
    fn SetSystemCursor(hcur: Hcursor, id: u32) -> i32;
    fn SystemParametersInfoW(action: u32, param: u32, pv: *mut c_void, winini: u32) -> i32;
    fn CreateIconIndirect(pinfo: *const IconInfo) -> Hicon;
    fn DestroyIcon(hicon: Hicon) -> i32;
    fn DestroyCursor(hcur: Hcursor) -> i32;
    fn SetCursor(hcur: Hcursor) -> Hcursor;
    fn LoadCursorW(inst: Hinstance, name: usize) -> Hcursor;
    fn RegisterHotKey(hwnd: Hwnd, id: i32, mods: u32, vk: u32) -> i32;
    fn UnregisterHotKey(hwnd: Hwnd, id: i32) -> i32;
    fn GetDC(hwnd: Hwnd) -> Hdc;
    fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
    fn UpdateLayeredWindow(
        hwnd: Hwnd,
        hdc_dst: Hdc,
        pt_dst: *const Point,
        size: *const Size,
        hdc_src: Hdc,
        pt_src: *const Point,
        cr_key: u32,
        blend: *const BlendFunction,
        flags: u32,
    ) -> i32;
    fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn FindWindowA(cls: *const i8, title: *const i8) -> Hwnd;
    fn IsWindowVisible(hwnd: Hwnd) -> i32;
    fn IsIconic(hwnd: Hwnd) -> i32;
    fn PostThreadMessageW(id_thread: u32, msg: u32, wp: usize, lp: isize) -> i32;
    fn ScreenToClient(hwnd: Hwnd, pt: *mut Point) -> i32;
    fn SetCapture(hwnd: Hwnd) -> Hwnd;
    fn ReleaseCapture() -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
    fn DeleteDC(hdc: Hdc) -> i32;
    fn CreateDIBSection(
        hdc: Hdc,
        pbmi: *const BitmapInfo,
        usage: u32,
        ppv_bits: *mut *mut c_void,
        h_section: *mut c_void,
        offset: u32,
    ) -> Hbitmap;
    fn SelectObject(hdc: Hdc, obj: Hgdiobj) -> Hgdiobj;
    fn DeleteObject(obj: Hgdiobj) -> i32;
    fn StretchDIBits(
        hdc: Hdc,
        x_dest: i32,
        y_dest: i32,
        w_dest: i32,
        h_dest: i32,
        x_src: i32,
        y_src: i32,
        w_src: i32,
        h_src: i32,
        bits: *const c_void,
        lpbmi: *const BitmapInfo,
        usage: u32,
        rop: u32,
    ) -> i32;
    fn CreateBitmap(w: i32, h: i32, planes: u32, bpp: u32, bits: *const c_void) -> Hbitmap;
    fn GetDIBits(
        hdc: Hdc,
        hbm: Hbitmap,
        start: u32,
        c_lines: u32,
        lpv_bits: *mut c_void,
        lpbmi: *mut BitmapInfo,
        usage: u32,
    ) -> i32;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: u32, lp_data: *const NotifyIconDataW) -> i32;
    fn SHQueryUserNotificationState(pquns: *mut u32) -> i32;
}

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_SETCURSOR: u32 = 0x0020;
const WM_NCHITTEST: u32 = 0x0084;
const WM_TIMER: u32 = 0x0113;
const WM_COMMAND: u32 = 0x0111;
const WM_HOTKEY: u32 = 0x0312;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_LBUTTONDBLCLK: u32 = 0x0203;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MBUTTONUP: u32 = 0x0208;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSEHWHEEL: u32 = 0x020E;
const WM_TRAY: u32 = 0x8001;

const GWLP_EXSTYLE: i32 = -20;
const WS_EX_LAYERED: u32 = 0x0008_0000;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;

const SWP_NOACTIVATE: u32 = 0x0010;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_SHOWWINDOW: u32 = 0x0040;
const HWND_TOPMOST: Hwnd = (-1isize) as Hwnd;

const OVERLAY_SZ: usize = 440;
const DOT_SZ: usize = 36;
const YARN_SZ: usize = 260;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct DibSurface {
    hdc: Hdc,
    hbmp: Hbitmap,
    old: Hgdiobj,
    bits: *mut u8,
    w: usize,
    h: usize,
}

impl DibSurface {
    unsafe fn new(w: usize, h: usize) -> Self {
        let sdc = GetDC(null_mut());
        let hdc = CreateCompatibleDC(sdc);
        ReleaseDC(null_mut(), sdc);
        let bi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                bi_width: w as i32,
                bi_height: -(h as i32), // top-down DIB
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0; 3],
        };
        let mut ptr: *mut c_void = null_mut();
        let hbmp = CreateDIBSection(hdc, &bi, 0, &mut ptr, null_mut(), 0);
        let old = SelectObject(hdc, hbmp);
        Self {
            hdc,
            hbmp,
            old,
            bits: ptr as *mut u8,
            w,
            h,
        }
    }

    unsafe fn slice_mut(&mut self) -> &mut [u8] {
        std::slice::from_raw_parts_mut(self.bits, self.w * self.h * 4)
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.hdc, self.old);
            DeleteObject(self.hbmp);
            DeleteDC(self.hdc);
        }
    }
}

#[derive(Clone)]
struct Prefs {
    appearance: PetAppearance,
    cursor_replace: bool,
    scale: f32,
    sound: bool,
    volume: f32,
    yarn: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            appearance: PetAppearance::default(),
            cursor_replace: true,
            scale: 1.0,
            sound: true,
            volume: 0.5,
            yarn: false,
        }
    }
}

impl Prefs {
    fn path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(base).join("PetCursor").join("prefs.ini"))
    }

    fn load() -> Self {
        let mut p = Self::default();
        let Some(path) = Self::path() else { return p };
        let Ok(txt) = fs::read_to_string(&path) else { return p };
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
                _ => {}
            }
        }
        p
    }

    fn save(&self) {
        let Some(path) = Self::path() else { return };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let body = format!(
            "v=5\n{}\ncursor_replace={}\nscale={:.2}\nsound={}\nvolume={:.2}\nyarn={}\n",
            self.appearance.format_ini(),
            if self.cursor_replace { 1 } else { 0 },
            self.scale,
            if self.sound { 1 } else { 0 },
            self.volume,
            if self.yarn { 1 } else { 0 },
        );
        let _ = fs::write(path, body);
    }
}

#[derive(Copy, Clone)]
enum HookEvent {
    Move(f32, f32, f64),
    Press(SwatSide, f32, f32, f64),
    Release(f32, f32, f64),
    Scroll(f32, f32, f64),
    VolumeKey(f32),
}

static HOOK_QUEUE: OnceLock<Mutex<VecDeque<HookEvent>>> = OnceLock::new();

fn push_hook_event(ev: HookEvent) {
    let q = HOOK_QUEUE.get_or_init(|| Mutex::new(VecDeque::with_capacity(64)));
    // Non-blocking try_lock guarantees WH_MOUSE_LL never stalls Windows cursor sensitivity during heavy frames
    if let Ok(mut guard) = q.try_lock() {
        // Coalesce consecutive Move events so high-DPI mouse jitter never overflows Scroll/Press events
        if matches!(ev, HookEvent::Move(..)) && matches!(guard.back(), Some(HookEvent::Move(..))) {
            guard.pop_back();
        }
        if guard.len() >= 128 {
            guard.pop_front();
        }
        guard.push_back(ev);
    }
}

fn spawn_mouse_hook_thread() -> (Arc<AtomicBool>, Arc<AtomicU32>, Option<JoinHandle<()>>) {
    let stop = Arc::new(AtomicBool::new(false));
    let tid = Arc::new(AtomicU32::new(0));
    let stop_c = stop.clone();
    let tid_c = tid.clone();
    let handle = std::thread::Builder::new()
        .name("pet-mouse-hook".into())
        .spawn(move || unsafe {
            tid_c.store(GetCurrentThreadId(), Ordering::SeqCst);
            let hinst = GetModuleHandleW(null());
            let hook = SetWindowsHookExW(14, ll_mouse_proc, hinst, 0);
            let khook = SetWindowsHookExW(13, ll_key_proc, hinst, 0);
            let mut msg = Msg::default();
            while !stop_c.load(Ordering::Relaxed) && GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if !khook.is_null() {
                UnhookWindowsHookEx(khook);
            }
            if !hook.is_null() {
                UnhookWindowsHookEx(hook);
            }
        })
        .ok();
    (stop, tid, handle)
}

unsafe fn build_dot_cursor(dpi_scale: f32) -> Hcursor {
    let sz = (((24.0 * dpi_scale).round() as usize).clamp(24, 64) + 15) & !15;
    let half = sz as f32 * 0.5;
    let mut bgra = vec![0u8; sz * sz * 4];
    let dot_u = GpuDotUniforms {
        geom: [half, half, 4.4 * dpi_scale, 2.5 * dpi_scale],
        opts: [1.0, 1.0, 0.18, 0.0],
    };
    render_scene_bgra(&mut bgra, sz, sz as f32, sz as f32, 1.0, Some([0.0; 4]), &[], &[], Some(&dot_u));

    let bi = BitmapInfo {
        bmi_header: BitmapInfoHeader {
            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
            bi_width: sz as i32,
            bi_height: -(sz as i32),
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0; 3],
    };
    let sdc = GetDC(null_mut());
    let hdc = CreateCompatibleDC(sdc);
    let mut bits: *mut c_void = null_mut();
    let color_bmp = CreateDIBSection(hdc, &bi, 0, &mut bits, null_mut(), 0);
    if !bits.is_null() {
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
    }
    let mask = vec![0u8; (sz / 8) * sz];
    let mask_bmp = CreateBitmap(sz as i32, sz as i32, 1, 1, mask.as_ptr() as *const c_void);
    let ii = IconInfo {
        f_icon: 0,
        x_hotspot: (sz / 2) as u32,
        y_hotspot: (sz / 2) as u32,
        hbm_mask: mask_bmp,
        hbm_color: color_bmp,
    };
    let hcur = CreateIconIndirect(&ii) as Hcursor;
    DeleteObject(mask_bmp);
    DeleteObject(color_bmp);
    DeleteDC(hdc);
    ReleaseDC(null_mut(), sdc);
    hcur
}

struct CursorGuard {
    mode: u8, // 0 = system, 1 = hardware #dot, 2 = blank (fullscreen video retreat)
    blank: Hcursor,
    dot: Hcursor,
    last_fg: Hwnd,
    last_apply_ms: f64,
}

impl CursorGuard {
    unsafe fn new(dpi_scale: f32) -> Self {
        let and_bits = [0xFFu8; 128];
        let xor_bits = [0x00u8; 128];
        let hinst = GetModuleHandleW(null());
        let blank = CreateCursor(hinst, 0, 0, 32, 32, and_bits.as_ptr(), xor_bits.as_ptr());
        let dot = build_dot_cursor(dpi_scale);
        Self {
            mode: 0,
            blank,
            dot,
            last_fg: null_mut(),
            last_apply_ms: -1e9,
        }
    }

    fn hw_dot_active(&self) -> bool {
        self.mode == 1 && !self.dot.is_null()
    }

    fn maintain(&mut self, hide_to_dot: bool, hide_blank_retreat: bool, now_ms: f64) {
        const OCR_IDS: [u32; 15] = [
            32512, 32513, 32514, 32515, 32516, 32631, 32642, 32643, 32644, 32645, 32646, 32648,
            32649, 32650, 32651,
        ];
        let want_mode = if hide_blank_retreat && !self.blank.is_null() {
            2
        } else if hide_to_dot {
            if !self.dot.is_null() { 1 } else if !self.blank.is_null() { 2 } else { 0 }
        } else {
            0
        };
        unsafe {
            if want_mode != 0 {
                let src = if want_mode == 1 { self.dot } else { self.blank };
                let fg = GetForegroundWindow();
                if self.mode != want_mode || fg != self.last_fg || (now_ms - self.last_apply_ms) >= 3000.0 {
                    for id in OCR_IDS {
                        let mut c = CopyImage(src, 2, 0, 0, 0);
                        if c.is_null() {
                            c = CopyIcon(src);
                        }
                        if !c.is_null() {
                            SetSystemCursor(c, id);
                        }
                    }
                    self.mode = want_mode;
                    self.last_fg = fg;
                    self.last_apply_ms = now_ms;
                }
            } else if self.mode != 0 {
                SystemParametersInfoW(0x0057, 0, null_mut(), 0); // SPI_SETCURSORS
                self.mode = 0;
                self.last_fg = null_mut();
            }
        }
    }
}

impl Drop for CursorGuard {
    fn drop(&mut self) {
        self.maintain(false, false, 0.0);
        unsafe {
            if !self.blank.is_null() {
                DestroyCursor(self.blank);
            }
            if !self.dot.is_null() {
                DestroyIcon(self.dot as Hicon);
            }
        }
    }
}

unsafe fn is_snipping_active() -> bool {
    let fg = GetForegroundWindow();
    if fg.is_null() {
        return false;
    }
    let mut cls = [0u16; 96];
    let n = GetClassNameW(fg, cls.as_mut_ptr(), cls.len() as i32).max(0) as usize;
    if n == 0 {
        return false;
    }
    let s = String::from_utf16_lossy(&cls[..n]);
    s.contains("Snip") || s.contains("ScreenClipping")
}

unsafe fn win_cursor_is_blank(hcur: Hcursor) -> bool {
    if hcur.is_null() {
        return true;
    }
    let mut ii = IconInfo {
        f_icon: 0,
        x_hotspot: 0,
        y_hotspot: 0,
        hbm_mask: null_mut(),
        hbm_color: null_mut(),
    };
    if GetIconInfo(hcur, &mut ii) == 0 {
        return false;
    }
    let mut blank = false;
    if !ii.hbm_color.is_null() {
        let hdc = GetDC(null_mut());
        if !hdc.is_null() {
            let mut bi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                    bi_width: 0,
                    bi_height: 0,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0; 3],
            };
            if GetDIBits(hdc, ii.hbm_color, 0, 0, null_mut(), &mut bi, 0) != 0 {
                let w = bi.bmi_header.bi_width.abs().clamp(1, 64) as usize;
                let h = bi.bmi_header.bi_height.abs().clamp(1, 64) as usize;
                bi.bmi_header.bi_width = w as i32;
                bi.bmi_header.bi_height = -(h as i32);
                bi.bmi_header.bi_bit_count = 32;
                bi.bmi_header.bi_compression = 0;
                bi.bmi_header.bi_size_image = 0;
                let mut pixels = vec![0u8; w * h * 4];
                if GetDIBits(hdc, ii.hbm_color, 0, h as u32, pixels.as_mut_ptr().cast(), &mut bi, 0) != 0 {
                    blank = !pixels.chunks_exact(4).any(|px| px[3] > 6);
                }
            }
            ReleaseDC(null_mut(), hdc);
        }
    }
    if !ii.hbm_color.is_null() {
        DeleteObject(ii.hbm_color.cast());
    }
    if !ii.hbm_mask.is_null() {
        DeleteObject(ii.hbm_mask.cast());
    }
    blank
}

unsafe fn monitor_bounds_at(pt: Point) -> (f32, f32, f32, f32) {
    let mon = MonitorFromPoint(pt, 2);
    if !mon.is_null() {
        let mut mi = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(mon, &mut mi) != 0 {
            let w = (mi.rc_monitor.right - mi.rc_monitor.left).max(320) as f32;
            let h = (mi.rc_monitor.bottom - mi.rc_monitor.top).max(240) as f32;
            return (mi.rc_monitor.left as f32, mi.rc_monitor.top as f32, w, h);
        }
    }
    (0.0, 0.0, 1920.0, 1080.0)
}

unsafe fn is_stock_cursor(hcur: Hcursor) -> bool {
    const OCR_IDS: [usize; 15] = [
        32512, 32513, 32514, 32515, 32516, 32631, 32642, 32643, 32644, 32645, 32646, 32648,
        32649, 32650, 32651,
    ];
    OCR_IDS.iter().any(|&id| LoadCursorW(null_mut(), id) == hcur)
}

unsafe fn windows_audio_output_active() -> bool {
    const CLSID_MM_DEV_ENUM: [u8; 16] = [
        0x95, 0x03, 0xDE, 0xBC, 0x2F, 0xE5, 0x7C, 0x46, 0x8E, 0x3D, 0xC4, 0x57, 0x92, 0x91, 0x69, 0x2E,
    ];
    const IID_IMM_DEV_ENUM: [u8; 16] = [
        0xD2, 0x64, 0x56, 0xA9, 0x14, 0x96, 0x35, 0x4F, 0xA7, 0x46, 0xDE, 0x8D, 0xB6, 0x36, 0x17, 0xE6,
    ];
    const IID_IAUDIO_METER: [u8; 16] = [
        0xF6, 0x16, 0x22, 0xC0, 0x67, 0x8C, 0x5B, 0x4B, 0x9D, 0x00, 0xD0, 0x08, 0xE7, 0x3E, 0x00, 0x64,
    ];

    let _ = CoInitializeEx(null_mut(), 2); // COINIT_APARTMENTTHREADED
    let mut enum_ptr: *mut c_void = null_mut();
    if CoCreateInstance(&CLSID_MM_DEV_ENUM, null_mut(), 1, &IID_IMM_DEV_ENUM, &mut enum_ptr) < 0
        || enum_ptr.is_null()
    {
        return false;
    }
    let enum_vt = *(enum_ptr as *const *const usize);
    let release_enum: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*enum_vt.add(2));
    let get_default: unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void) -> i32 =
        std::mem::transmute(*enum_vt.add(4));

    let mut dev_ptr: *mut c_void = null_mut();
    let mut active = false;
    if get_default(enum_ptr, 0, 1, &mut dev_ptr) >= 0 && !dev_ptr.is_null() {
        let dev_vt = *(dev_ptr as *const *const usize);
        let release_dev: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*dev_vt.add(2));
        let activate: unsafe extern "system" fn(*mut c_void, *const [u8; 16], u32, *mut c_void, *mut *mut c_void) -> i32 =
            std::mem::transmute(*dev_vt.add(3));
        let mut meter_ptr: *mut c_void = null_mut();
        if activate(dev_ptr, &IID_IAUDIO_METER, 1, null_mut(), &mut meter_ptr) >= 0 && !meter_ptr.is_null() {
            let m_vt = *(meter_ptr as *const *const usize);
            let release_m: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*m_vt.add(2));
            let get_peak: unsafe extern "system" fn(*mut c_void, *mut f32) -> i32 = std::mem::transmute(*m_vt.add(3));
            let mut peak = 0.0f32;
            if get_peak(meter_ptr, &mut peak) >= 0 {
                active = peak > 0.0004;
            }
            release_m(meter_ptr);
        }
        release_dev(dev_ptr);
    }
    release_enum(enum_ptr);
    active
}

unsafe fn fg_process_basename(hwnd: Hwnd) -> String {
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 {
        return String::new();
    }
    let hproc = OpenProcess(0x1000, 0, pid); // PROCESS_QUERY_LIMITED_INFORMATION
    if hproc.is_null() {
        return String::new();
    }
    let mut buf = [0u16; 260];
    let mut sz = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut sz);
    CloseHandle(hproc);
    if ok == 0 || sz == 0 {
        return String::new();
    }
    let full = String::from_utf16_lossy(&buf[..sz as usize]).to_ascii_lowercase();
    full.rsplit(['\\', '/']).next().unwrap_or("").to_string()
}

unsafe fn foreground_has_video_playback(studio_hwnd: Hwnd) -> bool {
    let fg = GetForegroundWindow();
    if fg.is_null() || fg == studio_hwnd {
        return false;
    }
    let mut tbuf = [0u16; 256];
    let tn = GetWindowTextW(fg, tbuf.as_mut_ptr(), tbuf.len() as i32).max(0) as usize;
    let title = String::from_utf16_lossy(&tbuf[..tn]).to_ascii_lowercase();
    let mut cbuf = [0u16; 128];
    let cn = GetClassNameW(fg, cbuf.as_mut_ptr(), cbuf.len() as i32).max(0) as usize;
    let cls = String::from_utf16_lossy(&cbuf[..cn]).to_ascii_lowercase();
    let proc_nm = fg_process_basename(fg);
    let combined = format!("{proc_nm} {title}");

    if app_is_excluded_fullscreen(&combined) || cls.contains("cascadia") || cls.contains("console") {
        return false;
    }
    let mut quns = 0u32;
    if SHQueryUserNotificationState(&mut quns) == 0 && (quns == 3 || quns == 4) {
        return true;
    }

    let mut is_fs = false;
    let mon = MonitorFromWindow(fg, 2);
    if !mon.is_null() {
        let mut wr = Rect::default();
        let mut mi = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            ..Default::default()
        };
        if GetWindowRect(fg, &mut wr) != 0 && GetMonitorInfoW(mon, &mut mi) != 0 {
            let mw = (mi.rc_monitor.right - mi.rc_monitor.left).max(320);
            let mh = (mi.rc_monitor.bottom - mi.rc_monitor.top).max(240);
            is_fs = wr.left <= mi.rc_monitor.left + 2
                && wr.top <= mi.rc_monitor.top + 2
                && (wr.right - wr.left) >= mw - 4
                && (wr.bottom - wr.top) >= mh - 4;
        }
    }

    let audio_active = windows_audio_output_active();
    if is_dedicated_video_player(&combined) {
        return is_fs || audio_active;
    }
    is_browser(&combined) && title_indicates_video(&title) && (audio_active || is_fs)
}

struct WinState {
    prefs: Prefs,
    paused: bool,
    studio_visible: bool,
    studio_hwnd: Hwnd,
    overlay_hwnd: Hwnd,
    dot_hwnd: Hwnd,
    yarn_hwnd: Hwnd,
    tray_icon: Hicon,
    hook_stop: Arc<AtomicBool>,
    hook_tid: Arc<AtomicU32>,
    hook_thread: Option<JoinHandle<()>>,
    cursor: CursorGuard,

    ctrl: PetController,
    yarn: YarnBall,
    yarn_held: bool,
    yarn_hover: bool,
    desktop_drag: bool,
    prev_cat_pos: Option<(f32, f32)>,
    ripples: Option<(f32, f32, f32, f32)>,
    audio: AudioEngine,
    gpu_frame: Box<GpuFrame>,

    overlay_dib: DibSurface,
    dot_dib: DibSurface,
    yarn_dib: DibSurface,
    studio_buf: Vec<u8>,
    studio_w: usize,
    studio_h: usize,
    studio: StudioUi,

    dpi_scale: f32,
    ov_shown: bool,
    dot_shown: bool,
    yarn_shown: bool,
    last_ov_sig: u64,
    last_dot_sig: u64,
    last_yarn_sig: u64,
    last_topmost_ms: f64,
    cur_timer_ms: u32,

    last_tick_ms: f64,
    last_input_ms: f64,
    lbtn_down: bool,
    last_ptr: (f32, f32),
    menu_open: bool,
    manual_upd_pending: bool,
    retreat_tracker: MediaRetreatTracker,
    last_media_probe_ms: f64,
    cached_media_playback: bool,
    last_checked_hcur: Hcursor,
    cached_hcur_blank: bool,
    was_upd_locked: bool,
}

static mut WIN_STATE: *mut WinState = null_mut();

unsafe extern "system" fn ll_key_proc(code: i32, wp: usize, lp: isize) -> isize {
    if code >= 0 && lp != 0 && (wp as u32 == 0x0100 || wp as u32 == 0x0104) {
        let info = &*(lp as *const KbdLlHookStruct);
        match info.vk_code {
            0xAF => push_hook_event(HookEvent::VolumeKey(1.0)),
            0xAE | 0xAD => push_hook_event(HookEvent::VolumeKey(0.0)),
            _ => {}
        }
    }
    CallNextHookEx(null_mut(), code, wp, lp)
}

unsafe extern "system" fn ll_mouse_proc(code: i32, wp: usize, lp: isize) -> isize {
    if code >= 0 && lp != 0 {
        let info = &*(lp as *const MsLlHookStruct);
        let now_ms = GetTickCount64() as f64;
        let x = info.pt.x as f32;
        let y = info.pt.y as f32;
        match wp as u32 {
            WM_MOUSEMOVE => push_hook_event(HookEvent::Move(x, y, now_ms)),
            WM_LBUTTONDOWN => {
                let ctrl_down = (GetAsyncKeyState(0x11) & (0x8000u16 as i16)) != 0;
                push_hook_event(HookEvent::Press(
                    if ctrl_down { SwatSide::Right } else { SwatSide::Left },
                    x,
                    y,
                    now_ms,
                ));
            }
            WM_LBUTTONUP => push_hook_event(HookEvent::Release(x, y, now_ms)),
            WM_RBUTTONDOWN => push_hook_event(HookEvent::Press(SwatSide::Right, x, y, now_ms)),
            WM_MBUTTONDOWN => push_hook_event(HookEvent::Press(SwatSide::Both, x, y, now_ms)),
            WM_MOUSEWHEEL => {
                let delta = ((info.mouse_data >> 16) as u16 as i16) as f32 / 120.0;
                push_hook_event(HookEvent::Scroll(0.0, -delta * 54.0, now_ms));
            }
            WM_MOUSEHWHEEL => {
                let delta = ((info.mouse_data >> 16) as u16 as i16) as f32 / 120.0;
                push_hook_event(HookEvent::Scroll(delta * 54.0, 0.0, now_ms));
            }
            _ => {}
        }
    }
    CallNextHookEx(null_mut(), code, wp, lp)
}

unsafe fn build_tray_icon() -> Hicon {
    let mut frame = Box::new(GpuFrame::default());
    let app = PetAppearance::default();
    let mut pose = eval_clip(app.animal(), ClipId::Sit, 0.1, -0.58);
    pose.root.yaw += -0.58;
    pack_appearance_frame_opts(&mut frame, app, &pose, 0.56, 32.0, 32.0, 16.0, 24.0, None, false);
    let mut bgra = vec![0u8; 32 * 32 * 4];
    render_scene_bgra(&mut bgra, 32, 32.0, 32.0, 1.0, Some([0.0; 4]), &[], &[(&frame, [0.0, 0.0, 32.0, 32.0])], None);

    let bi = BitmapInfo {
        bmi_header: BitmapInfoHeader {
            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
            bi_width: 32,
            bi_height: -32,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0; 3],
    };
    let sdc = GetDC(null_mut());
    let hdc = CreateCompatibleDC(sdc);
    let mut bits: *mut c_void = null_mut();
    let color_bmp = CreateDIBSection(hdc, &bi, 0, &mut bits, null_mut(), 0);
    if !bits.is_null() {
        std::ptr::copy_nonoverlapping(bgra.as_ptr(), bits as *mut u8, bgra.len());
    }
    let mask = [0u8; 128];
    let mask_bmp = CreateBitmap(32, 32, 1, 1, mask.as_ptr() as *const c_void);
    let ii = IconInfo { f_icon: 1, x_hotspot: 0, y_hotspot: 0, hbm_mask: mask_bmp, hbm_color: color_bmp };
    let icon = CreateIconIndirect(&ii);
    DeleteObject(mask_bmp);
    DeleteObject(color_bmp);
    DeleteDC(hdc);
    ReleaseDC(null_mut(), sdc);
    icon
}

unsafe fn update_layered(hwnd: Hwnd, dib: &DibSurface, x: i32, y: i32) {
    let pt_dst = Point { x, y };
    let sz = Size { cx: dib.w as i32, cy: dib.h as i32 };
    let pt_src = Point { x: 0, y: 0 };
    let bf = BlendFunction { blend_op: 0, blend_flags: 0, source_constant_alpha: 255, alpha_format: 1 };
    UpdateLayeredWindow(hwnd, null_mut(), &pt_dst, &sz, dib.hdc, &pt_src, 0, &bf, 2);
}

unsafe fn tray_popup(st: &mut WinState) {
    st.menu_open = true;
    st.cursor.maintain(false, false, 0.0);
    let menu = CreatePopupMenu();
    let add = |id: usize, txt: &str, checked: bool| {
        let flags = if checked { 0x0008u32 } else { 0u32 };
        let w = wide(txt);
        AppendMenuW(menu, flags, id, w.as_ptr());
    };
    add(100, "Open Pet cursor Window", false);
    AppendMenuW(menu, 0x0800, 0, null());
    add(101, "Active on Desktop", !st.paused);
    add(102, "Hide Arrow (Minimal Dot)", st.prefs.cursor_replace);
    add(103, "Desktop Yarn Ball", st.prefs.yarn);
    AppendMenuW(menu, 0x0800, 0, null());
    for &cat in &PetCategory::ALL {
        let sub = CreatePopupMenu();
        let mut cat_active = false;
        for &sp in cat.species() {
            let active = sp == st.prefs.appearance.species;
            cat_active |= active;
            let flags = if active { 0x0008u32 } else { 0u32 };
            let w = wide(sp.label());
            AppendMenuW(sub, flags, 1000 + sp as usize, w.as_ptr());
        }
        let cw = wide(cat.label());
        let cflags = 0x0010u32 | if cat_active { 0x0008u32 } else { 0u32 };
        AppendMenuW(menu, cflags, sub as usize, cw.as_ptr());
    }
    add(450, "Shading: Soft light and shadow", st.prefs.appearance.shading);
    AppendMenuW(menu, 0x0800, 0, null());
    for (idx, (lbl, s)) in [("Size: 0.85x", 0.85f32), ("Size: 1.00x", 1.0), ("Size: 1.30x", 1.3), ("Size: 1.65x", 1.65)].iter().enumerate() {
        add(300 + idx, lbl, (st.prefs.scale - s).abs() < 0.08);
    }
    add(400, if st.prefs.sound { "Sound: On" } else { "Sound: Muted" }, st.prefs.sound);
    AppendMenuW(menu, 0x0800, 0, null());
    let upd_lbl = match current_state() {
        UpdateState::Available { version, .. } => format!("Install Update v{version}"),
        UpdateState::Checking => "Checking for Updates...".to_string(),
        UpdateState::Downloading { version } => format!("Downloading v{version}..."),
        UpdateState::Installing { version } => format!("Installing v{version}..."),
        _ => format!("Check for Updates (v{APP_VERSION})"),
    };
    add(490, "Buy me a coffee...", false);
    add(500, &upd_lbl, false);
    AppendMenuW(menu, 0x0800, 0, null());
    add(999, "Quit Pet cursor", false);

    let mut pt = Point::default();
    GetCursorPos(&mut pt);
    SetForegroundWindow(st.studio_hwnd);
    TrackPopupMenu(menu, 0x0002, pt.x, pt.y, 0, st.studio_hwnd, null());
    DestroyMenu(menu);
    st.menu_open = false;
}

impl WinState {
    fn cursor_in_studio(&self, gx: i32, gy: i32) -> bool {
        if !self.studio_visible || unsafe { IsWindowVisible(self.studio_hwnd) } == 0 {
            return false;
        }
        let mut r = Rect::default();
        if unsafe { GetWindowRect(self.studio_hwnd, &mut r) } == 0 {
            return false;
        }
        gx >= r.left && gx <= r.right && gy >= r.top && gy <= r.bottom
    }

    fn apply_menu_cmd(&mut self, id: usize) {
        match id {
            100 => {
                self.studio_visible = true;
                unsafe {
                    ShowWindow(self.studio_hwnd, 5);
                    SetForegroundWindow(self.studio_hwnd);
                }
            }
            101 => self.paused = !self.paused,
            102 => {
                self.prefs.cursor_replace = !self.prefs.cursor_replace;
                self.prefs.save();
            }
            103 => {
                self.prefs.yarn = !self.prefs.yarn;
                self.prefs.save();
            }
            1000..=1036 => {
                if let Some(sp) = SpeciesId::from_index(id - 1000) {
                    let app = PetAppearance::from_species(sp).with_shading(self.prefs.appearance.shading);
                    self.prefs.appearance = app;
                    self.ctrl.set_appearance(app);
                    self.audio.set_appearance(app);
                    self.studio.sync_external_appearance(app, self.prefs.volume, self.prefs.sound);
                    self.prefs.save();
                }
            }
            450 => {
                self.prefs.appearance.shading = !self.prefs.appearance.shading;
                let app = self.prefs.appearance;
                self.ctrl.set_appearance(app);
                self.studio.sync_external_appearance(app, self.prefs.volume, self.prefs.sound);
                self.prefs.save();
            }
            300..=303 => {
                const S: [f32; 4] = [0.85, 1.0, 1.3, 1.65];
                self.prefs.scale = S[id - 300];
                self.ctrl.set_scale(self.prefs.scale * self.dpi_scale);
                self.prefs.save();
            }
            400 => {
                self.prefs.sound = !self.prefs.sound;
                self.audio.set_enabled(self.prefs.sound);
                self.studio.sync_external_appearance(self.prefs.appearance, self.prefs.volume, self.prefs.sound);
                self.prefs.save();
            }
            490 => open_url(crate::updater::BUY_ME_A_COFFEE_URL),
            500 => self.trigger_update_action(true),
            999 => unsafe {
                PostQuitMessage(0);
            },
            _ => {}
        }
    }

    fn trigger_update_action(&mut self, interactive: bool) {
        match current_state() {
            UpdateState::Available { version, url } => {
                self.manual_upd_pending = interactive;
                crate::updater::install_update_async(version, url);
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
            }
        }
    }

    fn tick(&mut self) {
        if crate::updater::restart_requested() {
            unsafe { PostQuitMessage(0) };
            return;
        }
        let now_ms = unsafe { GetTickCount64() } as f64;
        maybe_recheck_updates(now_ms);
        let upd_locked = is_update_locked();
        if upd_locked && !self.was_upd_locked {
            self.studio_visible = true;
            unsafe {
                ShowWindow(self.studio_hwnd, 5);
                SetForegroundWindow(self.studio_hwnd);
            }
        }
        self.was_upd_locked = upd_locked;
        let dt = (((now_ms - self.last_tick_ms) / 1000.0) as f32).clamp(1.0 / 240.0, 0.05);
        self.last_tick_ms = now_ms;

        let mut pt = Point::default();
        unsafe { GetCursorPos(&mut pt) };
        let inside_studio = self.cursor_in_studio(pt.x, pt.y);
        let lbtn_now = unsafe { (GetAsyncKeyState(0x01) & (0x8000u16 as i16)) != 0 };
        let mut had_hook_action = lbtn_now || self.yarn_held;

        if let Some(q) = HOOK_QUEUE.get() {
            if let Ok(mut guard) = q.lock() {
                while let Some(ev) = guard.pop_front() {
                    if let HookEvent::VolumeKey(loud) = ev {
                        if !upd_locked && !self.menu_open {
                            if inside_studio {
                                self.studio.trigger_volume_key(loud);
                            } else if !self.paused {
                                self.last_input_ms = now_ms;
                                self.ctrl.meow(loud);
                            }
                        }
                        continue;
                    }
                    if upd_locked || inside_studio || self.paused || self.menu_open {
                        continue;
                    }
                    self.last_input_ms = now_ms;
                    match ev {
                        HookEvent::Move(x, y, t) => {
                            self.last_ptr = (x, y);
                            self.ctrl.pointer_move(x, y, t);
                        }
                        HookEvent::Press(side, x, y, t) => {
                            had_hook_action = true;
                            let (ycx, ycy) = self.yarn.center_2d();
                            if self.prefs.yarn && side == SwatSide::Left && (x - ycx).hypot(y - ycy) <= self.yarn.r + 22.0 * self.dpi_scale {
                                self.yarn_held = true;
                                self.ctrl.pointer_move(x, y, t);
                                self.ctrl.grab(self.yarn.r * 1.45 / (self.prefs.scale * self.dpi_scale), self.yarn.r * crate::math::COS_E, None);
                            } else {
                                self.ctrl.press(side, x, y, t);
                            }
                        }
                        HookEvent::Release(_, _, _) => {
                            if self.yarn_held {
                                self.yarn_held = false;
                                self.ctrl.drop();
                                self.yarn.release_throw();
                            }
                        }
                        HookEvent::Scroll(dx, dy, t) => {
                            had_hook_action = true;
                            self.ctrl.scroll(dx, dy, t);
                        }
                        HookEvent::VolumeKey(_) => {}
                    }
                }
            }
        }
        if lbtn_now {
            self.last_input_ms = now_ms;
        }

        // File / Explorer drag detection on Windows ("wool-effect" copy)
        if !lbtn_now || inside_studio || self.paused || self.menu_open || self.yarn_held {
            if self.desktop_drag {
                self.desktop_drag = false;
                self.ctrl.drop();
            }
        } else if !self.desktop_drag {
            let drag_win = unsafe { FindWindowA(b"SysDragImage\0".as_ptr() as *const i8, null()) };
            if !drag_win.is_null() {
                self.desktop_drag = true;
                self.ctrl.grab(16.0, 0.0, None);
            }
        }
        self.lbtn_down = lbtn_now;

        let snip = unsafe { is_snipping_active() };
        let studio_on_screen = self.studio_visible
            && unsafe { IsWindowVisible(self.studio_hwnd) != 0 && IsIconic(self.studio_hwnd) == 0 };
        let studio_owns_audio = studio_on_screen && (inside_studio || self.paused || snip);
        if studio_on_screen {
            self.studio.tick(dt, now_ms, &mut self.audio, studio_owns_audio);
            for cmd in self.studio.take_commands() {
                match cmd {
                    StudioCommand::ToggleDesktopPause => self.paused = !self.paused,
                    StudioCommand::ToggleDesktopReplace => {
                        self.prefs.cursor_replace = !self.prefs.cursor_replace;
                        self.prefs.save();
                    }
                    StudioCommand::ToggleSound => {
                        self.prefs.sound = !self.prefs.sound;
                        self.audio.set_enabled(self.prefs.sound);
                        self.studio.sync_external_appearance(self.prefs.appearance, self.prefs.volume, self.prefs.sound);
                        self.prefs.save();
                    }
                    StudioCommand::SetVolume(v) => {
                        self.prefs.volume = v;
                        self.prefs.sound = v > 0.01;
                        self.audio.set_enabled(self.prefs.sound);
                        self.audio.set_volume(v);
                        self.studio.sync_external_appearance(self.prefs.appearance, v, self.prefs.sound);
                        self.prefs.save();
                    }
                    StudioCommand::SetAppearance(app) => {
                        self.prefs.appearance = app;
                        self.ctrl.set_appearance(app);
                        self.audio.set_appearance(app);
                        self.prefs.save();
                    }
                    StudioCommand::CheckUpdates => self.trigger_update_action(true),
                    StudioCommand::OpenSupport => open_url(crate::updater::BUY_ME_A_COFFEE_URL),
                }
            }
            if self.studio.needs_repaint(self.paused, self.prefs.cursor_replace) {
                unsafe { InvalidateRect(self.studio_hwnd, null(), 0) };
            }
        }

        if self.manual_upd_pending {
            match current_state() {
                UpdateState::Checking | UpdateState::Downloading { .. } | UpdateState::Installing { .. } => {}
                UpdateState::Available { version, url } => {
                    self.manual_upd_pending = false;
                    let title = wide("Pet cursor Update Available");
                    let body = wide(&format!(
                        "Pet cursor v{version} is available (current: v{APP_VERSION}).\n\nInstall and relaunch automatically?"
                    ));
                    let res = unsafe { MessageBoxW(self.studio_hwnd, body.as_ptr(), title.as_ptr(), 0x0000_0044) };
                    if res == 6 {
                        crate::updater::install_update_async(version, url);
                    }
                }
                UpdateState::UpToDate(v) => {
                    self.manual_upd_pending = false;
                    let title = wide("Pet cursor");
                    let body = wide(&format!("You are running the latest version (v{v})."));
                    unsafe { MessageBoxW(self.studio_hwnd, body.as_ptr(), title.as_ptr(), 0x0000_0040) };
                }
                UpdateState::Failed(err) => {
                    self.manual_upd_pending = false;
                    let title = wide("Pet cursor Update");
                    let body = wide(&format!("Automatic update failed:\n{err}\n\nOpen download page in browser instead?"));
                    let res = unsafe { MessageBoxW(self.studio_hwnd, body.as_ptr(), title.as_ptr(), 0x0000_0034) };
                    if res == 6 {
                        open_url(crate::updater::WEBSITE_URL);
                    }
                }
                UpdateState::Idle => self.manual_upd_pending = false,
            }
        }

        let external_desktop = !self.paused && !upd_locked && !inside_studio && !snip && !self.menu_open;
        let (sx, sy, sw, sh) = unsafe { monitor_bounds_at(pt) };
        let (player_cursor_hidden, media_active) = if external_desktop {
            let mut ci = CursorInfo {
                cb_size: std::mem::size_of::<CursorInfo>() as u32,
                ..Default::default()
            };
            let ci_ok = unsafe { GetCursorInfo(&mut ci) } != 0;
            let sys_hidden = ci_ok && ((ci.flags & 1) == 0 || ci.h_cursor.is_null());
            let mut custom_blank = false;
            if ci_ok
                && !sys_hidden
                && (self.cursor.mode == 0 || !unsafe { is_stock_cursor(ci.h_cursor) })
                && ci.h_cursor != self.cursor.blank
                && ci.h_cursor != self.cursor.dot
            {
                if ci.h_cursor != self.last_checked_hcur {
                    self.last_checked_hcur = ci.h_cursor;
                    self.cached_hcur_blank = unsafe { win_cursor_is_blank(ci.h_cursor) };
                }
                custom_blank = self.cached_hcur_blank;
            } else {
                self.cached_hcur_blank = false;
            }
            if (now_ms - self.last_media_probe_ms) >= 250.0 {
                self.last_media_probe_ms = now_ms;
                self.cached_media_playback = unsafe { foreground_has_video_playback(self.studio_hwnd) };
            }
            (sys_hidden || custom_blank, self.cached_media_playback)
        } else {
            self.last_media_probe_ms = -1e9;
            self.cached_media_playback = false;
            (false, false)
        };
        let btn_or_scroll = had_hook_action
            || unsafe { (GetAsyncKeyState(0x02) & (0x8000u16 as i16)) != 0 }
            || unsafe { (GetAsyncKeyState(0x04) & (0x8000u16 as i16)) != 0 };
        let want_retreat = self.retreat_tracker.update(
            pt.x as f32,
            pt.y as f32,
            btn_or_scroll,
            external_desktop,
            player_cursor_hidden,
            media_active,
            now_ms,
        );
        self.ctrl.set_media_retreat(want_retreat, sx, sy, sw, sh);

        let show_desktop = !self.paused && !upd_locked && !inside_studio && !snip;
        let hide_to_dot = show_desktop && self.prefs.cursor_replace && !self.retreat_tracker.active && !self.menu_open;
        let hide_blank_retreat = show_desktop && self.retreat_tracker.active && !self.menu_open;
        self.cursor.maintain(hide_to_dot, hide_blank_retreat, now_ms);

        let mut desktop_state = PetState::Sleep;
        let mut desktop_away = 0.0f32;
        if show_desktop {
            self.ctrl.pointer_move(pt.x as f32, pt.y as f32, now_ms);
            let out = self.ctrl.update(dt, Some(now_ms));
            desktop_state = out.state;
            desktop_away = out.away;
            if let Some((p, n)) = out.state_change {
                self.audio.on_state_change(p, n, now_ms);
            }
            if let Some(loud) = out.meow_event {
                self.audio.play_meow(loud, now_ms);
            }
            if let Some(hit) = out.hit {
                self.audio.play_paw(hit.side);
                self.ripples = Some((
                    (hit.x - out.x) / out.scale,
                    (hit.y - out.y) / out.scale,
                    0.0,
                    if hit.side == SwatSide::Both { 1.4 } else { 1.0 },
                ));
            }
            self.audio.update_loops(out.state, now_ms);
            if let Some(mut rp) = self.ripples {
                rp.2 += dt;
                self.ripples = if rp.2 >= 0.5 { None } else { Some(rp) };
            }
            let ripple_info = self.ripples.map(|r| (r.0, r.1, r.2 / 0.5, r.3));

            if out.offscreen {
                if !studio_owns_audio {
                    self.audio.update_loops(PetState::Idle, now_ms);
                }
                unsafe {
                    if self.ov_shown {
                        self.ov_shown = false;
                        ShowWindow(self.overlay_hwnd, 0);
                    }
                    if self.dot_shown {
                        self.dot_shown = false;
                        ShowWindow(self.dot_hwnd, 0);
                    }
                    if self.yarn_shown {
                        self.yarn_shown = false;
                        ShowWindow(self.yarn_hwnd, 0);
                    }
                }
            } else {
            let topmost_due = (now_ms - self.last_topmost_ms) >= 900.0;
            if topmost_due {
                self.last_topmost_ms = now_ms;
            }

            if self.prefs.yarn {
                self.yarn.interact_with_pet(&out, &mut self.prev_cat_pos, self.yarn_held, dt);
                let (ycx, ycy) = self.yarn.center_2d();
                let hover = self.yarn_held || (out.hotspot_x - ycx).hypot(out.hotspot_y - ycy) <= self.yarn.r + 18.0 * self.dpi_scale;
                if hover != self.yarn_hover {
                    self.yarn_hover = hover;
                    unsafe {
                        let ex = GetWindowLongW(self.yarn_hwnd, GWLP_EXSTYLE) as u32;
                        let next = if hover { ex & !WS_EX_TRANSPARENT } else { ex | WS_EX_TRANSPARENT };
                        SetWindowLongW(self.yarn_hwnd, GWLP_EXSTYLE, next as i32);
                    }
                }
                let yx = (ycx - YARN_SZ as f32 * 0.5).floor() as i32;
                let yy = (ycy - YARN_SZ as f32 * 0.5).floor() as i32;
                let yu = self.yarn.pack_uniforms(YARN_SZ as f32, YARN_SZ as f32, yx as f32, yy as f32);
                let ysig = scene_signature(None, None, Some(&yu)) ^ (((yx as i64 as u64) << 32) | (yy as u32 as u64));
                if ysig != self.last_yarn_sig || !self.yarn_shown || topmost_due {
                    self.last_yarn_sig = ysig;
                    let yrect = yarn_tight_rect(&yu, YARN_SZ as f32, YARN_SZ as f32);
                    unsafe {
                        render_scene_bgra(self.yarn_dib.slice_mut(), YARN_SZ, YARN_SZ as f32, YARN_SZ as f32, 1.0, Some([0.0; 4]), &[(&yu, yrect)], &[], None);
                        if !self.yarn_shown {
                            self.yarn_shown = true;
                            ShowWindow(self.yarn_hwnd, 8);
                        }
                        if topmost_due {
                            SetWindowPos(self.yarn_hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                        }
                        update_layered(self.yarn_hwnd, &self.yarn_dib, yx, yy);
                    }
                }
            } else if self.yarn_shown {
                self.yarn_shown = false;
                unsafe { ShowWindow(self.yarn_hwnd, 0) };
            }

            let ox = (out.x - OVERLAY_SZ as f32 * 0.5).floor() as i32;
            let oy = (out.y - OVERLAY_SZ as f32 * 0.62).floor() as i32;
            let dot_local_x = out.hotspot_x - ox as f32;
            let dot_local_y = out.hotspot_y - oy as f32;
            let dot_inside = self.prefs.cursor_replace
                && !self.retreat_tracker.active
                && !self.cursor.hw_dot_active()
                && dot_local_x >= 12.0 * self.dpi_scale
                && dot_local_x <= OVERLAY_SZ as f32 - 12.0 * self.dpi_scale
                && dot_local_y >= 12.0 * self.dpi_scale
                && dot_local_y <= OVERLAY_SZ as f32 - 12.0 * self.dpi_scale;
            pack_appearance_frame_opts(
                &mut self.gpu_frame,
                self.prefs.appearance,
                &out.pose,
                out.scale,
                OVERLAY_SZ as f32,
                OVERLAY_SZ as f32,
                out.x - ox as f32,
                out.y - oy as f32,
                ripple_info,
                false,
            );
            let dot_in = if dot_inside {
                Some(GpuDotUniforms {
                    geom: [dot_local_x, dot_local_y, 4.4 * self.dpi_scale, 2.5 * self.dpi_scale],
                    opts: [1.0, if lbtn_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                })
            } else {
                None
            };
            let dot_sig = dot_in.as_ref().map(|d| [
                d.geom[0], d.geom[1], d.geom[2], d.geom[3],
                d.opts[0], d.opts[1], d.opts[2], d.opts[3],
            ]);
            let osig = scene_signature(Some(&self.gpu_frame), dot_sig, None)
                ^ (((ox as i64 as u64) << 32) | (oy as u32 as u64));
            if osig != self.last_ov_sig || !self.ov_shown || topmost_due {
                self.last_ov_sig = osig;
                let prect = pet_tight_rect(&self.gpu_frame, OVERLAY_SZ as f32, OVERLAY_SZ as f32);
                unsafe {
                    render_scene_bgra(
                        self.overlay_dib.slice_mut(),
                        OVERLAY_SZ,
                        OVERLAY_SZ as f32,
                        OVERLAY_SZ as f32,
                        1.0,
                        Some([0.0; 4]),
                        &[],
                        &[(&self.gpu_frame, prect)],
                        dot_in.as_ref(),
                    );
                    if !self.ov_shown {
                        self.ov_shown = true;
                        ShowWindow(self.overlay_hwnd, 8);
                    }
                    if topmost_due {
                        SetWindowPos(self.overlay_hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                    }
                    update_layered(self.overlay_hwnd, &self.overlay_dib, ox, oy);
                }
            }
            if self.prefs.cursor_replace && !self.retreat_tracker.active && !self.cursor.hw_dot_active() && !dot_inside {
                let d_out = GpuDotUniforms {
                    geom: [DOT_SZ as f32 * 0.5, DOT_SZ as f32 * 0.5, 4.4 * self.dpi_scale, 2.5 * self.dpi_scale],
                    opts: [1.0, if lbtn_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                };
                let dx = pt.x - DOT_SZ as i32 / 2;
                let dy = pt.y - DOT_SZ as i32 / 2;
                let dsig = scene_signature(None, Some([
                    d_out.geom[0], d_out.geom[1], d_out.geom[2], d_out.geom[3],
                    d_out.opts[0], d_out.opts[1], d_out.opts[2], d_out.opts[3],
                ]), None) ^ (((dx as i64 as u64) << 32) | (dy as u32 as u64));
                if dsig != self.last_dot_sig || !self.dot_shown || topmost_due {
                    self.last_dot_sig = dsig;
                    unsafe {
                        render_scene_bgra(
                            self.dot_dib.slice_mut(),
                            DOT_SZ,
                            DOT_SZ as f32,
                            DOT_SZ as f32,
                            1.0,
                            Some([0.0; 4]),
                            &[],
                            &[],
                            Some(&d_out),
                        );
                        if !self.dot_shown {
                            self.dot_shown = true;
                            ShowWindow(self.dot_hwnd, 8);
                        }
                        if topmost_due {
                            SetWindowPos(self.dot_hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                        }
                        update_layered(self.dot_hwnd, &self.dot_dib, dx, dy);
                    }
                }
            } else if self.dot_shown {
                self.dot_shown = false;
                unsafe { ShowWindow(self.dot_hwnd, 0) };
            }
            }
        } else {
            if !studio_owns_audio {
                self.audio.update_loops(PetState::Idle, now_ms);
            }
            unsafe {
                if self.ov_shown {
                    self.ov_shown = false;
                    ShowWindow(self.overlay_hwnd, 0);
                }
                if self.dot_shown {
                    self.dot_shown = false;
                    ShowWindow(self.dot_hwnd, 0);
                }
                if self.yarn_shown {
                    self.yarn_shown = false;
                    ShowWindow(self.yarn_hwnd, 0);
                }
            }
        }

        let input_active = (now_ms - self.last_input_ms) < 500.0 || lbtn_now;
        let yarn_moving = self.yarn_held
            || (self.prefs.yarn && (self.yarn.vx.hypot(self.yarn.vz) > 4.0 || self.yarn.y > 0.5));
        let desktop_hz = if !show_desktop {
            10.0
        } else if self.retreat_tracker.active {
            if self.ctrl.is_offscreen() { 10.0 } else { 60.0 }
        } else if input_active || desktop_away > 1.0 || self.ripples.is_some() || yarn_moving {
            60.0
        } else {
            match desktop_state {
                PetState::Sleep => 10.0,
                PetState::Idle | PetState::Sit => 20.0,
                _ => 60.0,
            }
        };
        let target_hz = if studio_on_screen {
            self.studio.desired_hz(now_ms).max(desktop_hz).min(60.0)
        } else {
            desktop_hz
        };
        let desired_ms = (1000.0 / target_hz).round().clamp(16.0, 100.0) as u32;
        if (desired_ms as i32 - self.cur_timer_ms as i32).abs() >= 4 {
            self.cur_timer_ms = desired_ms;
            unsafe { SetTimer(self.studio_hwnd, 1, desired_ms, null_mut()) };
        }
    }
}

unsafe extern "system" fn overlay_wnd_proc(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize {
    if msg == WM_NCHITTEST && !WIN_STATE.is_null() {
        let s = &*WIN_STATE;
        if hwnd == s.yarn_hwnd {
            let x = ((lp & 0xFFFF) as i16) as f32;
            let y = (((lp >> 16) & 0xFFFF) as i16) as f32;
            let (ycx, ycy) = s.yarn.center_2d();
            let hit = s.yarn_held || (x - ycx).hypot(y - ycy) <= s.yarn.r + 10.0 * s.dpi_scale;
            return if hit { 1 } else { -1 }; // HTCLIENT : HTTRANSPARENT
        }
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe extern "system" fn studio_wnd_proc(hwnd: Hwnd, msg: u32, wp: usize, lp: isize) -> isize {
    let st = if WIN_STATE.is_null() { None } else { Some(&mut *WIN_STATE) };
    match msg {
        WM_TIMER => {
            if let Some(s) = st {
                s.tick();
            }
            0
        }
        WM_SIZE => {
            if let Some(s) = st {
                let mut rc = Rect::default();
                GetClientRect(hwnd, &mut rc);
                let w = (rc.right - rc.left).max(640) as usize;
                let h = (rc.bottom - rc.top).max(480) as usize;
                s.studio_w = w;
                s.studio_h = h;
                s.studio_buf.resize(w * h * 4, 0);
                s.studio.resize(w as f32, h as f32);
            }
            0
        }
        WM_PAINT => {
            let mut ps = PaintStruct {
                hdc: null_mut(),
                f_erase: 0,
                rc_paint: Rect::default(),
                f_restore: 0,
                f_inc_update: 0,
                rgb_reserved: [0; 32],
            };
            let hdc = BeginPaint(hwnd, &mut ps);
            if let Some(s) = st {
                if s.studio_w > 0 && s.studio_h > 0 && s.studio_buf.len() >= s.studio_w * s.studio_h * 4 {
                    s.studio.render_bgra(&mut s.studio_buf, s.studio_w, s.paused, s.prefs.cursor_replace);
                    let bi = BitmapInfo {
                        bmi_header: BitmapInfoHeader {
                            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                            bi_width: s.studio_w as i32,
                            bi_height: -(s.studio_h as i32),
                            bi_planes: 1,
                            bi_bit_count: 32,
                            bi_compression: 0,
                            bi_size_image: 0,
                            bi_x_pels_per_meter: 0,
                            bi_y_pels_per_meter: 0,
                            bi_clr_used: 0,
                            bi_clr_important: 0,
                        },
                        bmi_colors: [0; 3],
                    };
                    StretchDIBits(
                        hdc,
                        0,
                        0,
                        s.studio_w as i32,
                        s.studio_h as i32,
                        0,
                        0,
                        s.studio_w as i32,
                        s.studio_h as i32,
                        s.studio_buf.as_ptr() as *const c_void,
                        &bi,
                        0,
                        0x00CC_0020, // SRCCOPY
                    );
                }
            }
            EndPaint(hwnd, &ps);
            0
        }
        WM_SETCURSOR => {
            if let Some(s) = st {
                if (lp & 0xFFFF) == 1 && s.studio.wants_hidden_os_cursor() {
                    SetCursor(null_mut());
                    return 1;
                }
                SetCursor(LoadCursorW(null_mut(), 32512));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN | WM_MBUTTONUP => {
            if let Some(s) = st {
                let x = ((lp & 0xFFFF) as i16) as f32;
                let y = (((lp >> 16) & 0xFFFF) as i16) as f32;
                let ctrl = (GetAsyncKeyState(0x11) & (0x8000u16 as i16)) != 0;
                let now_ms = GetTickCount64() as f64;
                match msg {
                    WM_MOUSEMOVE => s.studio.on_mouse_move(x, y, now_ms),
                    WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                        SetCapture(hwnd);
                        s.studio.on_mouse_down(0, x, y, ctrl, msg == WM_LBUTTONDBLCLK, now_ms);
                    }
                    WM_RBUTTONDOWN => s.studio.on_mouse_down(1, x, y, ctrl, false, now_ms),
                    WM_MBUTTONDOWN => s.studio.on_mouse_down(2, x, y, ctrl, false, now_ms),
                    WM_LBUTTONUP => {
                        ReleaseCapture();
                        s.studio.on_mouse_up(0, x, y, ctrl, now_ms);
                    }
                    WM_RBUTTONUP => s.studio.on_mouse_up(1, x, y, ctrl, now_ms),
                    WM_MBUTTONUP => s.studio.on_mouse_up(2, x, y, ctrl, now_ms),
                    _ => {}
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
            if let Some(s) = st {
                let d = ((wp >> 16) as u16 as i16) as f32 / 120.0;
                let now_ms = GetTickCount64() as f64;
                if msg == WM_MOUSEWHEEL {
                    s.studio.on_scroll(0.0, -d * 54.0, now_ms);
                } else {
                    s.studio.on_scroll(d * 54.0, 0.0, now_ms);
                }
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_TRAY => {
            if (lp as u32) == WM_RBUTTONUP || (lp as u32) == WM_LBUTTONUP {
                if let Some(s) = st {
                    if (lp as u32) == WM_LBUTTONUP {
                        s.studio_visible = true;
                        ShowWindow(s.studio_hwnd, 5);
                        SetForegroundWindow(s.studio_hwnd);
                    } else {
                        tray_popup(s);
                    }
                }
            }
            0
        }
        WM_COMMAND => {
            if let Some(s) = st {
                s.apply_menu_cmd(wp & 0xFFFF);
            }
            0
        }
        WM_HOTKEY => {
            if let Some(s) = st {
                match wp as i32 {
                    1 => s.apply_menu_cmd(101),
                    2 => s.apply_menu_cmd(102),
                    3 => s.apply_menu_cmd(103),
                    _ => {}
                }
            }
            0
        }
        0x0018 => {
            if let Some(s) = st {
                if wp != 0 {
                    s.studio_visible = true;
                }
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_CLOSE => {
            if let Some(s) = st {
                s.studio_visible = false;
                ShowWindow(hwnd, 0);
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub fn run_app() {
    unsafe {
        let mutex_name = wide("Local\\PetCursorSingleInstance");
        let mutex = CreateMutexW(null_mut(), 1, mutex_name.as_ptr());
        if !mutex.is_null() && GetLastError() == 183 {
            let existing = FindWindowW(wide("PetCursorStudio").as_ptr(), null());
            if !existing.is_null() {
                ShowWindow(existing, 9);
                SetForegroundWindow(existing);
            }
            CloseHandle(mutex);
            return;
        }
        check_for_updates_async();

        // Enable 1 ms multimedia timer precision cleanly (prevents 15.6 / 31.2 ms Windows frame jitter)
        timeBeginPeriod(1);

        // Per-Monitor DPI Awareness v2 when supported
        let u32_mod = GetModuleHandleA(b"user32.dll\0".as_ptr() as *const i8);
        if !u32_mod.is_null() {
            let p = GetProcAddress(u32_mod, b"SetProcessDpiAwarenessContext\0".as_ptr() as *const i8);
            if !p.is_null() {
                let f: unsafe extern "system" fn(isize) -> i32 = std::mem::transmute(p);
                let _ = f(-4);
            } else {
                let _ = SetProcessDPIAware();
            }
        }

        let hinst = GetModuleHandleW(null());
        let icon = build_tray_icon();

        let ov_cls = wide("PetCursorOverlay");
        let wc_ov = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0,
            lpfn_wnd_proc: overlay_wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: null_mut(),
            h_cursor: null_mut(),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: ov_cls.as_ptr(),
            h_icon_sm: null_mut(),
        };
        RegisterClassExW(&wc_ov);

        let st_cls = wide("PetCursorStudio");
        let wc_st = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as u32,
            style: 0x0008, // CS_DBLCLKS
            lpfn_wnd_proc: studio_wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: icon,
            h_cursor: LoadCursorW(null_mut(), 32512),
            hbr_background: null_mut(),
            lpsz_menu_name: null(),
            lpsz_class_name: st_cls.as_ptr(),
            h_icon_sm: icon,
        };
        RegisterClassExW(&wc_st);

        let title = wide("Pet cursor");
        let studio_hwnd = CreateWindowExW(
            0,
            st_cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            100,
            80,
            1120,
            740,
            null_mut(),
            null_mut(),
            hinst,
            null_mut(),
        );
        let dpi_scale = if !u32_mod.is_null() {
            let p = GetProcAddress(u32_mod, b"GetDpiForWindow\0".as_ptr() as *const i8);
            if !p.is_null() {
                let f: unsafe extern "system" fn(Hwnd) -> u32 = std::mem::transmute(p);
                (f(studio_hwnd) as f32 / 96.0).clamp(1.0, 2.5)
            } else {
                1.0
            }
        } else {
            1.0
        };
        let ov_ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE;
        let overlay_hwnd = CreateWindowExW(ov_ex, ov_cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, OVERLAY_SZ as i32, OVERLAY_SZ as i32, null_mut(), null_mut(), hinst, null_mut());
        let dot_hwnd = CreateWindowExW(ov_ex, ov_cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, DOT_SZ as i32, DOT_SZ as i32, null_mut(), null_mut(), hinst, null_mut());
        let yarn_hwnd = CreateWindowExW(ov_ex, ov_cls.as_ptr(), title.as_ptr(), WS_POPUP, 0, 0, YARN_SZ as i32, YARN_SZ as i32, null_mut(), null_mut(), hinst, null_mut());

        let mut nid = NotifyIconDataW {
            cb_size: std::mem::size_of::<NotifyIconDataW>() as u32,
            h_wnd: studio_hwnd,
            u_id: 1,
            u_flags: 1 | 2 | 4, // NIF_MESSAGE | NIF_ICON | NIF_TIP
            u_callback_message: WM_TRAY,
            h_icon: icon,
            sz_tip: [0; 128],
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0; 256],
            u_timeout_or_version: 0,
            sz_info_title: [0; 64],
            dw_info_flags: 0,
            guid_item: [0; 16],
            h_balloon_icon: null_mut(),
        };
        for (i, u) in "Pet cursor".encode_utf16().take(127).enumerate() {
            nid.sz_tip[i] = u;
        }
        Shell_NotifyIconW(0, &nid);

        RegisterHotKey(studio_hwnd, 1, 0x0002 | 0x0001, 0x50); // Ctrl+Alt+P
        RegisterHotKey(studio_hwnd, 2, 0x0002 | 0x0001, 0x4D); // Ctrl+Alt+M
        RegisterHotKey(studio_hwnd, 3, 0x0002 | 0x0001, 0x59); // Ctrl+Alt+Y

        let (hook_stop, hook_tid, hook_thread) = spawn_mouse_hook_thread();
        let prefs = Prefs::load();
        let sw = GetSystemMetrics(0).max(800) as f32;
        let sh = GetSystemMetrics(1).max(600) as f32;
        let mut pt = Point::default();
        GetCursorPos(&mut pt);
        let eff_scale = prefs.scale * dpi_scale;
        let mut ctrl = PetController::new_pet(prefs.appearance, pt.x as f32, pt.y as f32, eff_scale, false);
        ctrl.set_bounds(0.0, 0.0);
        let mut yarn = YarnBall::new();
        yarn.set_bounds(0.0, sw, 38.0, sh - 28.0, eff_scale, true);
        let audio = AudioEngine::new_pet(prefs.appearance, prefs.sound, prefs.volume);

        let st_w = 1104usize;
        let st_h = 700usize;
        let studio = StudioUi::new_pet(prefs.appearance, st_w as f32, st_h as f32, prefs.volume, prefs.sound);
        let now_ms = GetTickCount64() as f64;
        let state = Box::new(WinState {
            prefs,
            paused: false,
            studio_visible: true,
            studio_hwnd,
            overlay_hwnd,
            dot_hwnd,
            yarn_hwnd,
            tray_icon: icon,
            hook_stop,
            hook_tid,
            hook_thread,
            cursor: CursorGuard::new(dpi_scale),
            ctrl,
            yarn,
            yarn_held: false,
            yarn_hover: false,
            desktop_drag: false,
            prev_cat_pos: None,
            ripples: None,
            audio,
            gpu_frame: Box::new(GpuFrame::default()),
            overlay_dib: DibSurface::new(OVERLAY_SZ, OVERLAY_SZ),
            dot_dib: DibSurface::new(DOT_SZ, DOT_SZ),
            yarn_dib: DibSurface::new(YARN_SZ, YARN_SZ),
            studio_buf: vec![0u8; st_w * st_h * 4],
            studio_w: st_w,
            studio_h: st_h,
            studio,
            dpi_scale,
            ov_shown: false,
            dot_shown: false,
            yarn_shown: false,
            last_ov_sig: 0,
            last_dot_sig: 0,
            last_yarn_sig: 0,
            last_topmost_ms: -1e9,
            cur_timer_ms: 16,
            last_tick_ms: now_ms,
            last_input_ms: now_ms,
            lbtn_down: false,
            last_ptr: (pt.x as f32, pt.y as f32),
            menu_open: false,
            manual_upd_pending: false,
            retreat_tracker: MediaRetreatTracker::new(),
            last_media_probe_ms: -1e9,
            cached_media_playback: false,
            last_checked_hcur: null_mut(),
            cached_hcur_blank: false,
            was_upd_locked: false,
        });
        WIN_STATE = Box::into_raw(state);

        ShowWindow(studio_hwnd, 5);
        UpdateWindow(studio_hwnd);
        SetTimer(studio_hwnd, 1, 16, null_mut());

        let mut msg = Msg::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        KillTimer(studio_hwnd, 1);
        timeEndPeriod(1);
        UnregisterHotKey(studio_hwnd, 1);
        UnregisterHotKey(studio_hwnd, 2);
        UnregisterHotKey(studio_hwnd, 3);
        Shell_NotifyIconW(2, &nid);
        if !WIN_STATE.is_null() {
            let mut boxed = Box::from_raw(WIN_STATE);
            boxed.cursor.maintain(false, false, 0.0);
            boxed.hook_stop.store(true, Ordering::SeqCst);
            let tid = boxed.hook_tid.load(Ordering::SeqCst);
            if tid != 0 {
                PostThreadMessageW(tid, 0x0012, 0, 0); // WM_QUIT
            }
            if let Some(h) = boxed.hook_thread.take() {
                let _ = h.join();
            }
            if !boxed.tray_icon.is_null() {
                DestroyIcon(boxed.tray_icon);
            }
            WIN_STATE = null_mut();
        }
        DestroyWindow(yarn_hwnd);
        DestroyWindow(dot_hwnd);
        DestroyWindow(overlay_hwnd);
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}
