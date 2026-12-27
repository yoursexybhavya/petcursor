#![allow(dead_code, non_camel_case_types)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr::null_mut;

pub type Id = *mut c_void;
pub type Sel = *mut c_void;
pub type Class = *mut c_void;
pub type CFTypeRef = *const c_void;
pub type CFStringRef = *const c_void;
pub type CFRunLoopRef = *mut c_void;
pub type CFRunLoopSourceRef = *mut c_void;
pub type CFMachPortRef = *mut c_void;
pub type CGEventRef = *mut c_void;
pub type CGEventTapProxy = *mut c_void;

pub const NIL: Id = null_mut();
pub const YES: i8 = 1;
pub const NO: i8 = 0;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct CGSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct CGRect {
    pub origin: CGPoint,
    pub size: CGSize,
}

impl CGRect {
    pub const fn new(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            origin: CGPoint { x, y },
            size: CGSize { width: w, height: h },
        }
    }
}

pub type CGEventTapCallBack = unsafe extern "C" fn(
    proxy: CGEventTapProxy,
    event_type: u32,
    event: CGEventRef,
    user_info: *mut c_void,
) -> CGEventRef;

extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Class;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    pub fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra_bytes: usize) -> Class;
    pub fn objc_registerClassPair(cls: Class);
    pub fn class_addMethod(cls: Class, name: Sel, imp: *const c_void, types: *const c_char) -> i8;
    pub fn objc_msgSend();
    pub fn objc_autoreleasePoolPush() -> *mut c_void;
    pub fn objc_autoreleasePoolPop(pool: *mut c_void);

    pub fn dispatch_data_create(
        buffer: *const c_void,
        size: usize,
        queue: *mut c_void,
        destructor: *const c_void,
    ) -> Id;
    pub fn dispatch_release(object: Id);

    pub fn CFStringCreateWithBytes(
        alloc: CFTypeRef,
        bytes: *const u8,
        num_bytes: isize,
        encoding: u32,
        is_external_representation: u8,
    ) -> CFStringRef;
    pub fn CFRelease(cf: CFTypeRef);
    pub static kCFBooleanTrue: CFTypeRef;
    pub static kCFRunLoopCommonModes: CFStringRef;

    pub fn CFRunLoopGetMain() -> CFRunLoopRef;
    pub fn CFRunLoopAddSource(rl: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    pub fn CFMachPortCreateRunLoopSource(
        allocator: CFTypeRef,
        port: CFMachPortRef,
        order: isize,
    ) -> CFRunLoopSourceRef;
    pub fn CFMachPortInvalidate(port: CFMachPortRef);

    pub fn CGMainDisplayID() -> u32;
    pub fn CGDisplayHideCursor(display: u32) -> i32;
    pub fn CGDisplayShowCursor(display: u32) -> i32;
    pub fn CGCursorIsVisible() -> u8;
    pub fn CGEventSourceButtonState(state_id: u32, button: u32) -> u8;
    pub fn CGEventSourceCounterForEventType(state_id: u32, event_type: u32) -> u32;
    pub fn CGEventSourceFlagsState(state_id: u32) -> u64;
    pub fn CGSMainConnectionID() -> u32;
    pub fn CGSSetConnectionProperty(cid: u32, target_cid: u32, key: CFStringRef, val: CFTypeRef) -> i32;
    pub fn CGWindowLevelForKey(key: i32) -> i32;

    pub fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: CGEventTapCallBack,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    pub fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    pub fn CGEventCreate(source: CFTypeRef) -> CGEventRef;
    pub fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
    pub fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    pub fn CGEventGetDoubleValueField(event: CGEventRef, field: u32) -> f64;
    pub fn CGEventGetFlags(event: CGEventRef) -> u64;

    pub fn AXIsProcessTrusted() -> u8;
    pub fn AXIsProcessTrustedWithOptions(options: CFTypeRef) -> u8;
    pub fn CGPreflightListenEventAccess() -> u8;
    pub fn CGRequestListenEventAccess() -> u8;
    pub fn CFDictionaryCreate(
        allocator: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> CFTypeRef;

    pub fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> CFTypeRef;
    pub static kCGWindowOwnerPID: CFStringRef;
    pub static kCGWindowOwnerName: CFStringRef;
    pub static kCGWindowName: CFStringRef;
    pub static kCGWindowNumber: CFStringRef;
    pub static kCGWindowLayer: CFStringRef;
    pub static kCGWindowBounds: CFStringRef;
    pub static kCGWindowAlpha: CFStringRef;
    pub fn CFEqual(cf1: CFTypeRef, cf2: CFTypeRef) -> u8;
    pub fn CFArrayGetCount(the_array: CFTypeRef) -> isize;
    pub fn CFArrayGetValueAtIndex(the_array: CFTypeRef, idx: isize) -> CFTypeRef;
    pub fn CFDictionaryGetCount(the_dict: CFTypeRef) -> isize;
    pub fn CFDictionaryGetKeysAndValues(the_dict: CFTypeRef, keys: *mut CFTypeRef, values: *mut CFTypeRef);
    pub fn CFDictionaryGetValue(the_dict: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    pub fn CFNumberGetValue(number: CFTypeRef, the_type: isize, value_ptr: *mut c_void) -> u8;
    pub fn CFStringGetCString(
        the_string: CFStringRef,
        buffer: *mut c_char,
        buffer_size: isize,
        encoding: u32,
    ) -> u8;
    pub fn CGRectMakeWithDictionaryRepresentation(dict: CFTypeRef, rect: *mut CGRect) -> u8;
    pub fn CGPathCreateWithEllipseInRect(rect: CGRect, transform: *const c_void) -> *const c_void;
    pub fn CGPathRelease(path: *const c_void);
    pub fn CGEventSourceSecondsSinceLastEventType(state_id: u32, event_type: u32) -> f64;
    pub fn CGImageGetWidth(image: *const c_void) -> usize;
    pub fn CGImageGetHeight(image: *const c_void) -> usize;
    pub fn CGColorSpaceCreateDeviceRGB() -> *const c_void;
    pub fn CGColorSpaceRelease(space: *const c_void);
    pub fn CGBitmapContextCreate(
        data: *mut c_void,
        width: usize,
        height: usize,
        bits_per_component: usize,
        bytes_per_row: usize,
        space: *const c_void,
        bitmap_info: u32,
    ) -> *mut c_void;
    pub fn CGContextDrawImage(c: *mut c_void, rect: CGRect, image: *const c_void);
    pub fn CGContextRelease(c: *mut c_void);
    pub fn CGBitmapContextCreateImage(c: *mut c_void) -> *const c_void;
    pub fn CGImageRelease(image: *const c_void);
    pub fn CFArrayCreate(
        allocator: CFTypeRef,
        values: *const *const c_void,
        num_values: isize,
        callbacks: *const c_void,
    ) -> CFTypeRef;
    pub static kCFTypeArrayCallBacks: [u8; 40];
    pub fn CFRetain(cf: CFTypeRef) -> CFTypeRef;

    pub fn IOPMCopyAssertionsByProcess(assertions_by_process: *mut CFTypeRef) -> i32;
    pub fn AudioObjectGetPropertyData(
        object_id: u32,
        address: *const AudioObjectPropertyAddress,
        qualifier_data_size: u32,
        qualifier_data: *const c_void,
        io_data_size: *mut u32,
        out_data: *mut c_void,
    ) -> i32;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;

    pub fn MTLCreateSystemDefaultDevice() -> Id;
    pub fn CACurrentMediaTime() -> f64;
    pub static _NSConcreteGlobalBlock: *const c_void;
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct AudioObjectPropertyAddress {
    pub m_selector: u32,
    pub m_scope: u32,
    pub m_element: u32,
}

pub unsafe fn cfstring_to_string(s: CFStringRef) -> Option<String> {
    if s.is_null() {
        return None;
    }
    let mut buf = [0 as c_char; 512];
    if CFStringGetCString(s, buf.as_mut_ptr(), buf.len() as isize, 0x0800_0100) != 0 {
        return Some(CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned());
    }
    None
}

pub unsafe fn cgs_current_cursor_seed() -> u32 {
    static FN_PTR: std::sync::OnceLock<Option<unsafe extern "C" fn() -> u32>> = std::sync::OnceLock::new();
    let f = FN_PTR.get_or_init(|| {
        let p = dlsym((-2isize) as *mut c_void, c"CGSCurrentCursorSeed".as_ptr());
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, unsafe extern "C" fn() -> u32>(p))
        }
    });
    f.map_or(0, |func| func())
}

pub unsafe fn sls_cursor_is_visible() -> bool {
    static FN_PTR: std::sync::OnceLock<Option<unsafe extern "C" fn(u32) -> u8>> = std::sync::OnceLock::new();
    let f = FN_PTR.get_or_init(|| {
        let p = dlsym((-2isize) as *mut c_void, c"SLSCursorIsVisible".as_ptr());
        if p.is_null() {
            None
        } else {
            Some(std::mem::transmute::<*mut c_void, unsafe extern "C" fn(u32) -> u8>(p))
        }
    });
    f.map_or(true, |func| func(CGSMainConnectionID()) != 0)
}

/// Returns `true` when the live SkyLight global cursor or `[NSCursor currentSystemCursor]`
/// is blank / all-zero alpha (e.g. CSS `cursor: none` on YouTube or a media player hiding the pointer).
pub unsafe fn is_system_cursor_blank() -> bool {
    type SzFn = unsafe extern "C" fn(u32, *mut i32) -> i32;
    type DataFn = unsafe extern "C" fn(
        u32,
        *mut u8,
        *mut i32,
        *mut i32,
        *mut CGRect,
        *mut CGPoint,
        *mut i32,
        *mut i32,
        *mut i32,
        *mut u8,
    ) -> i32;
    static SLS_SZ: std::sync::OnceLock<Option<SzFn>> = std::sync::OnceLock::new();
    static SLS_DT: std::sync::OnceLock<Option<DataFn>> = std::sync::OnceLock::new();

    let sz_fn = SLS_SZ.get_or_init(|| {
        let p = dlsym((-2isize) as *mut c_void, c"SLSGetGlobalCursorDataSize".as_ptr());
        (!p.is_null()).then(|| std::mem::transmute::<*mut c_void, SzFn>(p))
    });
    let dt_fn = SLS_DT.get_or_init(|| {
        let p = dlsym((-2isize) as *mut c_void, c"SLSGetGlobalCursorData".as_ptr());
        (!p.is_null()).then(|| std::mem::transmute::<*mut c_void, DataFn>(p))
    });
    if let (Some(get_sz), Some(get_dt)) = (*sz_fn, *dt_fn) {
        let cid = CGSMainConnectionID();
        let mut need = 0i32;
        if get_sz(cid, &mut need) == 0 && need >= 4 && need <= 65536 {
            let mut buf = vec![0u8; need.max(256) as usize];
            let mut sz_out = buf.len() as i32;
            let mut rb = 0i32;
            let mut rect = CGRect::default();
            let mut hs = CGPoint::default();
            let mut comp = 0i32;
            let mut depth = 0i32;
            let mut bps = 0i32;
            let mut color = 0u8;
            if get_dt(cid, buf.as_mut_ptr(), &mut sz_out, &mut rb, &mut rect, &mut hs, &mut comp, &mut depth, &mut bps, &mut color) == 0
                && sz_out >= 4
            {
                let len = (sz_out as usize).min(buf.len());
                return !buf[..len].chunks_exact(4).any(|px| px[3] > 6 || px[0] > 6);
            }
        }
    }

    let cur: Id = msg0(cls(c"NSCursor"), c"currentSystemCursor");
    if cur.is_null() {
        return false;
    }
    let img: Id = msg0(cur, c"image");
    if img.is_null() {
        return true;
    }
    let sz: CGSize = msg0(img, c"size");
    if sz.width < 1.0 || sz.height < 1.0 {
        return true;
    }
    let reps: Id = msg0(img, c"representations");
    let count: usize = msg0(reps, c"count");
    if count == 0 {
        return true;
    }
    let f_cg: unsafe extern "C" fn(Id, Sel, *mut CGRect, Id, Id) -> *const c_void =
        std::mem::transmute(objc_msgSend as *const c_void);
    let mut rect = CGRect::default();
    let cg_img = f_cg(img, sel(c"CGImageForProposedRect:context:hints:"), &mut rect, NIL, NIL);
    if cg_img.is_null() {
        return true;
    }
    let w = CGImageGetWidth(cg_img).clamp(1, 32);
    let h = CGImageGetHeight(cg_img).clamp(1, 32);
    let mut rgba = [0u8; 32 * 32 * 4];
    let cs = CGColorSpaceCreateDeviceRGB();
    if cs.is_null() {
        return false;
    }
    // kCGImageAlphaPremultipliedLast = 1
    let ctx = CGBitmapContextCreate(rgba.as_mut_ptr().cast(), w, h, 8, w * 4, cs, 1);
    CGColorSpaceRelease(cs);
    if ctx.is_null() {
        return false;
    }
    CGContextDrawImage(ctx, CGRect::new(0.0, 0.0, w as f64, h as f64), cg_img);
    CGContextRelease(ctx);
    !rgba[..w * h * 4].chunks_exact(4).any(|px| px[3] > 6)
}

pub unsafe fn audio_output_is_running() -> bool {
    let mut dev_id = 0u32;
    let mut sz = std::mem::size_of::<u32>() as u32;
    let addr = AudioObjectPropertyAddress {
        m_selector: 0x644f_7574, // kAudioHardwarePropertyDefaultOutputDevice
        m_scope: 0x676c_6f62,    // kAudioObjectPropertyScopeGlobal
        m_element: 0,
    };
    if AudioObjectGetPropertyData(1, &addr, 0, null_mut(), &mut sz, (&mut dev_id as *mut u32).cast()) != 0
        || dev_id == 0
    {
        return false;
    }
    let mut running = 0u32;
    let mut rsz = std::mem::size_of::<u32>() as u32;
    let raddr = AudioObjectPropertyAddress {
        m_selector: 0x676f_6e65, // kAudioDevicePropertyDeviceIsRunningSomewhere
        m_scope: 0x676c_6f62,
        m_element: 0,
    };
    AudioObjectGetPropertyData(dev_id, &raddr, 0, null_mut(), &mut rsz, (&mut running as *mut u32).cast()) == 0
        && running != 0
}

pub unsafe fn audio_output_volume_and_mute() -> Option<(f32, bool)> {
    let mut dev_id = 0u32;
    let mut sz = std::mem::size_of::<u32>() as u32;
    let addr = AudioObjectPropertyAddress {
        m_selector: 0x644f_7574, // kAudioHardwarePropertyDefaultOutputDevice
        m_scope: 0x676c_6f62,
        m_element: 0,
    };
    if AudioObjectGetPropertyData(1, &addr, 0, null_mut(), &mut sz, (&mut dev_id as *mut u32).cast()) != 0
        || dev_id == 0
    {
        return None;
    }
    let mut vol = 0.0f32;
    let mut got_vol = false;
    for (sel_id, elem) in [(0x766d_7663u32, 0u32), (0x766f_6c6du32, 1u32), (0x766f_6c6du32, 0u32)] {
        let mut vsz = std::mem::size_of::<f32>() as u32;
        let vaddr = AudioObjectPropertyAddress {
            m_selector: sel_id,
            m_scope: 0x6f75_7470, // kAudioDevicePropertyScopeOutput
            m_element: elem,
        };
        if AudioObjectGetPropertyData(dev_id, &vaddr, 0, null_mut(), &mut vsz, (&mut vol as *mut f32).cast()) == 0 {
            got_vol = true;
            break;
        }
    }
    let mut muted = 0u32;
    let mut msz = std::mem::size_of::<u32>() as u32;
    let maddr = AudioObjectPropertyAddress {
        m_selector: 0x6d75_7465, // kAudioDevicePropertyMute
        m_scope: 0x6f75_7470,
        m_element: 0,
    };
    let has_mute = AudioObjectGetPropertyData(dev_id, &maddr, 0, null_mut(), &mut msz, (&mut muted as *mut u32).cast()) == 0;
    if got_vol || has_mute {
        Some((vol, muted != 0))
    } else {
        None
    }
}

#[repr(C)]
pub struct BlockDescriptor {
    pub reserved: usize,
    pub size: usize,
}

#[repr(C)]
pub struct GlobalBlock {
    pub isa: *const c_void,
    pub flags: i32,
    pub reserved: i32,
    pub invoke: unsafe extern "C" fn(*const c_void, Id),
    pub descriptor: *const BlockDescriptor,
}

#[repr(C)]
pub struct GlobalMonitorBlock {
    pub isa: *const c_void,
    pub flags: i32,
    pub reserved: i32,
    pub invoke: unsafe extern "C" fn(*const c_void, Id) -> Id,
    pub descriptor: *const BlockDescriptor,
}

// Keep in sync with GlobalBlock literal layout across calls
unsafe impl Sync for BlockDescriptor {}
unsafe impl Sync for GlobalBlock {}
unsafe impl Sync for GlobalMonitorBlock {}

#[inline]
pub unsafe fn ca_transaction_begin_no_actions() {
    let cat = cls(c"CATransaction");
    let _: () = msg0(cat, c"begin");
    let _: () = msg1(cat, c"setDisableActions:", YES);
}

#[inline]
pub unsafe fn ca_transaction_commit() {
    let _: () = msg0(cls(c"CATransaction"), c"commit");
}

/// Save premultiplied BGRA pixel buffer directly as an RGBA PNG file via AppKit.
pub unsafe fn save_bgra_png(w: usize, h: usize, bgra: &[u8], path: &str) -> bool {
    let img = nsimage_from_bgra(w, h, bgra, w as f64, h as f64);
    if img.is_null() {
        return false;
    }
    let reps: Id = msg0(img, c"representations");
    let count: usize = msg0(reps, c"count");
    let ok = if count > 0 {
        let rep: Id = msg1(reps, c"objectAtIndex:", 0usize);
        let dict: Id = msg0(cls(c"NSDictionary"), c"dictionary");
        // NSBitmapImageFileTypePNG = 4
        let data: Id = msg2(rep, c"representationUsingType:properties:", 4usize, dict);
        if !data.is_null() {
            let saved: i8 = msg2(data, c"writeToFile:atomically:", ns_string(path), YES);
            saved != 0
        } else {
            false
        }
    } else {
        false
    };
    let _: () = msg0(img, c"release");
    ok
}

/// Build an AppKit `NSImage` from raw premultiplied BGRA pixel data.
pub unsafe fn nsimage_from_bgra(w: usize, h: usize, bgra: &[u8], pt_w: f64, pt_h: f64) -> Id {
    let mut rgba = Vec::with_capacity(w * h * 4);
    for px in bgra.chunks_exact(4) {
        rgba.push(px[2]);
        rgba.push(px[1]);
        rgba.push(px[0]);
        rgba.push(px[3]);
    }
    let cs = ns_string("NSCalibratedRGBColorSpace");
    let f_alloc: Id = msg0(cls(c"NSBitmapImageRep"), c"alloc");
    #[allow(clippy::type_complexity)]
    let f_init: unsafe extern "C" fn(
        Id,
        Sel,
        *mut *mut u8,
        isize,
        isize,
        isize,
        isize,
        i8,
        i8,
        Id,
        usize,
        isize,
        isize,
    ) -> Id = std::mem::transmute(objc_msgSend as *const c_void);
    let rep = f_init(
        f_alloc,
        sel(c"initWithBitmapDataPlanes:pixelsWide:pixelsHigh:bitsPerSample:samplesPerPixel:hasAlpha:isPlanar:colorSpaceName:bitmapFormat:bytesPerRow:bitsPerPixel:"),
        null_mut(),
        w as isize,
        h as isize,
        8,
        4,
        1,
        0,
        cs,
        0,
        (w * 4) as isize,
        32,
    );
    if !rep.is_null() {
        let dst: *mut u8 = msg0(rep, c"bitmapData");
        if !dst.is_null() {
            std::ptr::copy_nonoverlapping(rgba.as_ptr(), dst, rgba.len());
        }
        let img: Id = msg1(msg0::<Id>(cls(c"NSImage"), c"alloc"), c"initWithSize:", CGSize { width: pt_w, height: pt_h });
        let _: () = msg1(img, c"addRepresentation:", rep);
        let _: () = msg0(rep, c"release");
        img
    } else {
        null_mut()
    }
}

pub struct AutoreleasePool(*mut c_void);

impl AutoreleasePool {
    #[inline]
    pub fn new() -> Self {
        Self(unsafe { objc_autoreleasePoolPush() })
    }
}

impl Drop for AutoreleasePool {
    #[inline]
    fn drop(&mut self) {
        unsafe { objc_autoreleasePoolPop(self.0) };
    }
}

#[inline]
pub fn cls(name: &CStr) -> Class {
    unsafe { objc_getClass(name.as_ptr()) }
}

#[inline]
pub fn sel(name: &CStr) -> Sel {
    unsafe { sel_registerName(name.as_ptr()) }
}

pub unsafe fn cf_str(s: &str) -> CFStringRef {
    // kCFStringEncodingUTF8 = 0x08000100
    CFStringCreateWithBytes(null_mut(), s.as_ptr(), s.len() as isize, 0x0800_0100, 0)
}

pub unsafe fn ns_string(s: &str) -> Id {
    let c = CString::new(s).unwrap_or_default();
    let f: unsafe extern "C" fn(Id, Sel, *const c_char) -> Id = std::mem::transmute(objc_msgSend as *const c_void);
    f(cls(c"NSString"), sel(c"stringWithUTF8String:"), c.as_ptr())
}

#[inline]
pub unsafe fn msg0<R>(obj: Id, s: &CStr) -> R {
    let f: unsafe extern "C" fn(Id, Sel) -> R = std::mem::transmute(objc_msgSend as *const c_void);
    f(obj, sel(s))
}

#[inline]
pub unsafe fn msg1<A, R>(obj: Id, s: &CStr, a: A) -> R {
    let f: unsafe extern "C" fn(Id, Sel, A) -> R = std::mem::transmute(objc_msgSend as *const c_void);
    f(obj, sel(s), a)
}

#[inline]
pub unsafe fn msg2<A, B, R>(obj: Id, s: &CStr, a: A, b: B) -> R {
    let f: unsafe extern "C" fn(Id, Sel, A, B) -> R = std::mem::transmute(objc_msgSend as *const c_void);
    f(obj, sel(s), a, b)
}

#[inline]
pub unsafe fn msg3<A, B, C, R>(obj: Id, s: &CStr, a: A, b: B, c: C) -> R {
    let f: unsafe extern "C" fn(Id, Sel, A, B, C) -> R = std::mem::transmute(objc_msgSend as *const c_void);
    f(obj, sel(s), a, b, c)
}

#[inline]
pub unsafe fn msg4<A, B, C, D, R>(obj: Id, s: &CStr, a: A, b: B, c: C, d: D) -> R {
    let f: unsafe extern "C" fn(Id, Sel, A, B, C, D) -> R = std::mem::transmute(objc_msgSend as *const c_void);
    f(obj, sel(s), a, b, c, d)
}

/// 1x1 fully transparent NSCursor used on Play views when Pointer: Arrow is chosen
/// so the OS arrow never flickers over the Studio `#dot` without hiding the global cursor.
pub unsafe fn make_empty_cursor() -> Id {
    let img: Id = nsimage_from_bgra(1, 1, &[0, 0, 0, 0], 1.0, 1.0);
    if img.is_null() {
        return null_mut();
    }
    let cur: Id = msg2(
        msg0::<Id>(cls(c"NSCursor"), c"alloc"),
        c"initWithImage:hotSpot:",
        img,
        CGPoint { x: 0.0, y: 0.0 },
    );
    let _: () = msg0(img, c"release");
    cur
}

type RegCursorFn = unsafe extern "C" fn(
    u32,
    *const c_char,
    bool,
    bool,
    CGSize,
    CGPoint,
    usize,
    f64,
    CFTypeRef,
    *mut i32,
) -> i32;
type CopyCursorFn = unsafe extern "C" fn(
    u32,
    *const c_char,
    *mut CGSize,
    *mut CGPoint,
    *mut usize,
    *mut f64,
    *mut CFTypeRef,
) -> i32;
type UnregAllFn = unsafe extern "C" fn(u32) -> i32;
type CoreCursorSetFn = unsafe extern "C" fn(u32, i32) -> i32;
type GetScaleFn = unsafe extern "C" fn(u32, *mut f32) -> i32;

struct CgsCursorApi {
    reg: RegCursorFn,
    copy: CopyCursorFn,
    unreg: Option<UnregAllFn>,
    core_set: Option<CoreCursorSetFn>,
    get_scale: Option<GetScaleFn>,
}

fn cgs_cursor_api() -> Option<&'static CgsCursorApi> {
    static API: std::sync::OnceLock<Option<CgsCursorApi>> = std::sync::OnceLock::new();
    API.get_or_init(|| unsafe {
        let reg = dlsym((-2isize) as *mut c_void, c"CGSRegisterCursorWithImages".as_ptr());
        let copy = dlsym((-2isize) as *mut c_void, c"CGSCopyRegisteredCursorImages".as_ptr());
        if reg.is_null() || copy.is_null() {
            return None;
        }
        let unreg = dlsym((-2isize) as *mut c_void, c"CoreCursorUnregisterAll".as_ptr());
        let core_set = dlsym((-2isize) as *mut c_void, c"CoreCursorSet".as_ptr());
        let get_scale = dlsym((-2isize) as *mut c_void, c"CGSGetCursorScale".as_ptr());
        Some(CgsCursorApi {
            reg: std::mem::transmute(reg),
            copy: std::mem::transmute(copy),
            unreg: (!unreg.is_null()).then(|| std::mem::transmute(unreg)),
            core_set: (!core_set.is_null()).then(|| std::mem::transmute(core_set)),
            get_scale: (!get_scale.is_null()).then(|| std::mem::transmute(get_scale)),
        })
    })
    .as_ref()
}

struct SavedCursorEntry {
    name: String,
    size: CGSize,
    hotspot: CGPoint,
    frame_count: usize,
    frame_duration: f64,
    images: CFTypeRef,
    reps_rgba: Vec<(usize, usize, Vec<u8>)>,
}

impl Drop for SavedCursorEntry {
    fn drop(&mut self) {
        if !self.images.is_null() {
            unsafe { CFRelease(self.images) };
            self.images = std::ptr::null();
        }
    }
}

const CORE_CURSOR_NAMES: [&str; 9] = [
    "com.apple.coregraphics.Arrow",
    "com.apple.coregraphics.ArrowS",
    "com.apple.coregraphics.IBeam",
    "com.apple.coregraphics.IBeamS",
    "com.apple.coregraphics.IBeamXOR",
    "com.apple.coregraphics.Alias",
    "com.apple.coregraphics.Copy",
    "com.apple.coregraphics.Move",
    "com.apple.coregraphics.ArrowCtx",
];

fn cursor_backup_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        std::path::PathBuf::from(home)
            .join("Library/Application Support/PetCursor/cursor_backup_v1.bin"),
    )
}

unsafe fn cgimage_from_rgba(w: usize, h: usize, rgba: &[u8]) -> *const c_void {
    if w == 0 || h == 0 || rgba.len() < w * h * 4 {
        return std::ptr::null();
    }
    let cs = CGColorSpaceCreateDeviceRGB();
    if cs.is_null() {
        return std::ptr::null();
    }
    // kCGImageAlphaPremultipliedLast (1) | kCGBitmapByteOrder32Big (4 << 12)
    let ctx = CGBitmapContextCreate(
        std::ptr::null_mut(),
        w,
        h,
        8,
        w * 4,
        cs,
        1 | (4 << 12),
    );
    CGColorSpaceRelease(cs);
    if ctx.is_null() {
        return std::ptr::null();
    }
    // CGBitmapContextCreate with null data allocates an internal buffer via CGBitmapContextGetData;
    // draw/copy is avoided cleanly by passing a writable copy directly.
    CGContextRelease(ctx);
    let mut buf = rgba[..w * h * 4].to_vec();
    let cs2 = CGColorSpaceCreateDeviceRGB();
    let ctx2 = CGBitmapContextCreate(
        buf.as_mut_ptr().cast(),
        w,
        h,
        8,
        w * 4,
        cs2,
        1 | (4 << 12),
    );
    CGColorSpaceRelease(cs2);
    if ctx2.is_null() {
        return std::ptr::null();
    }
    let im = CGBitmapContextCreateImage(ctx2);
    CGContextRelease(ctx2);
    im
}

unsafe fn rgba_from_cgimage(cg_img: *const c_void) -> Option<(usize, usize, Vec<u8>)> {
    if cg_img.is_null() {
        return None;
    }
    let w = CGImageGetWidth(cg_img);
    let h = CGImageGetHeight(cg_img);
    if w == 0 || h == 0 || w > 1024 || h > 1024 {
        return None;
    }
    let cs = CGColorSpaceCreateDeviceRGB();
    if cs.is_null() {
        return None;
    }
    let mut rgba = vec![0u8; w * h * 4];
    let ctx = CGBitmapContextCreate(
        rgba.as_mut_ptr().cast(),
        w,
        h,
        8,
        w * 4,
        cs,
        1 | (4 << 12),
    );
    CGColorSpaceRelease(cs);
    if ctx.is_null() {
        return None;
    }
    CGContextDrawImage(ctx, CGRect::new(0.0, 0.0, w as f64, h as f64), cg_img);
    CGContextRelease(ctx);
    Some((w, h, rgba))
}

unsafe fn make_cfarray_from_rgba(reps: &[(usize, usize, Vec<u8>)]) -> CFTypeRef {
    let mut imgs: Vec<*const c_void> = Vec::with_capacity(reps.len());
    for (w, h, rgba) in reps {
        let im = cgimage_from_rgba(*w, *h, rgba);
        if !im.is_null() {
            imgs.push(im);
        }
    }
    let arr = if imgs.is_empty() {
        std::ptr::null()
    } else {
        CFArrayCreate(
            std::ptr::null(),
            imgs.as_ptr(),
            imgs.len() as isize,
            (&raw const kCFTypeArrayCallBacks).cast(),
        )
    };
    for im in imgs {
        CGImageRelease(im);
    }
    arr
}

fn render_dot_rgba(px: usize) -> Vec<u8> {
    let mut out = vec![0u8; px * px * 4];
    let c = px as f32 * 0.5;
    let r_out = px as f32 * (6.9 / 24.0);
    let r_in = px as f32 * (4.4 / 24.0);
    for y in 0..px {
        for x in 0..px {
            let d = ((x as f32 + 0.5) - c).hypot((y as f32 + 0.5) - c);
            let outer_a = (1.0 - (d - r_out + 0.6).clamp(0.0, 1.2) / 1.2).clamp(0.0, 1.0);
            let inner_t = (1.0 - (d - r_in + 0.55).clamp(0.0, 1.1) / 1.1).clamp(0.0, 1.0);
            let a = outer_a;
            if a <= 0.001 {
                continue;
            }
            // Interpolate premultiplied white halo -> dark dot core (#141414)
            let rgb = 1.0 * (1.0 - inner_t) + 0.078 * inner_t;
            let idx = (y * px + x) * 4;
            let pm = (rgb * a * 255.0).round().clamp(0.0, 255.0) as u8;
            out[idx] = pm;
            out[idx + 1] = pm;
            out[idx + 2] = pm;
            out[idx + 3] = (a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn looks_like_our_dot(name: &str, sz: CGSize, hs: CGPoint) -> bool {
    let is_arrow = name == "com.apple.coregraphics.Arrow" || name == "com.apple.coregraphics.ArrowS";
    if !is_arrow {
        return false;
    }
    (sz.width - sz.height).abs() < 0.75
        && sz.width >= 6.0
        && sz.width <= 25.0
        && (hs.x - sz.width * 0.5).abs() < 0.75
        && (hs.y - sz.height * 0.5).abs() < 0.75
}

fn save_backup_disk(entries: &[SavedCursorEntry]) {
    let Some(path) = cursor_backup_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = Vec::with_capacity(64 * 1024);
    out.extend_from_slice(b"PCBK1");
    out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
    for e in entries {
        let nb = e.name.as_bytes();
        out.extend_from_slice(&(nb.len() as u32).to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(&e.size.width.to_le_bytes());
        out.extend_from_slice(&e.size.height.to_le_bytes());
        out.extend_from_slice(&e.hotspot.x.to_le_bytes());
        out.extend_from_slice(&e.hotspot.y.to_le_bytes());
        out.extend_from_slice(&(e.frame_count as u32).to_le_bytes());
        out.extend_from_slice(&e.frame_duration.to_le_bytes());
        out.extend_from_slice(&(e.reps_rgba.len() as u32).to_le_bytes());
        for (w, h, px) in &e.reps_rgba {
            out.extend_from_slice(&(*w as u32).to_le_bytes());
            out.extend_from_slice(&(*h as u32).to_le_bytes());
            out.extend_from_slice(&(px.len() as u32).to_le_bytes());
            out.extend_from_slice(px);
        }
    }
    let _ = std::fs::write(path, out);
}

unsafe fn load_backup_disk() -> Vec<SavedCursorEntry> {
    let Some(path) = cursor_backup_path() else { return Vec::new() };
    let Ok(buf) = std::fs::read(path) else { return Vec::new() };
    if buf.len() < 9 || &buf[..5] != b"PCBK1" {
        return Vec::new();
    }
    let mut pos = 5usize;
    let take_u32 = |pos: &mut usize| -> Option<u32> {
        let sl = buf.get(*pos..*pos + 4)?;
        *pos += 4;
        Some(u32::from_le_bytes([sl[0], sl[1], sl[2], sl[3]]))
    };
    let take_f64 = |pos: &mut usize| -> Option<f64> {
        let sl = buf.get(*pos..*pos + 8)?;
        *pos += 8;
        Some(f64::from_le_bytes([sl[0], sl[1], sl[2], sl[3], sl[4], sl[5], sl[6], sl[7]]))
    };
    let Some(count) = take_u32(&mut pos) else { return Vec::new() };
    let mut entries = Vec::new();
    for _ in 0..count.min(32) {
        let Some(nlen) = take_u32(&mut pos) else { break };
        let Some(nbytes) = buf.get(pos..pos + nlen as usize) else { break };
        pos += nlen as usize;
        let Ok(name) = std::str::from_utf8(nbytes) else { break };
        let (Some(w), Some(h), Some(hx), Some(hy)) = (
            take_f64(&mut pos),
            take_f64(&mut pos),
            take_f64(&mut pos),
            take_f64(&mut pos),
        ) else {
            break;
        };
        let (Some(fc), Some(fd), Some(nreps)) = (
            take_u32(&mut pos),
            take_f64(&mut pos),
            take_u32(&mut pos),
        ) else {
            break;
        };
        let mut reps = Vec::new();
        for _ in 0..nreps.min(16) {
            let (Some(rw), Some(rh), Some(plen)) = (
                take_u32(&mut pos),
                take_u32(&mut pos),
                take_u32(&mut pos),
            ) else {
                break;
            };
            let Some(pbytes) = buf.get(pos..pos + plen as usize) else { break };
            pos += plen as usize;
            reps.push((rw as usize, rh as usize, pbytes.to_vec()));
        }
        let images = make_cfarray_from_rgba(&reps);
        if !images.is_null() {
            entries.push(SavedCursorEntry {
                name: name.to_string(),
                size: CGSize { width: w, height: h },
                hotspot: CGPoint { x: hx, y: hy },
                frame_count: fc as usize,
                frame_duration: fd,
                images,
                reps_rgba: reps,
            });
        }
    }
    entries
}

/// Replaces macOS system cursor tables with `#dot` via WindowServer without calling
/// `CGDisplayHideCursor`, preserving native `NotificationCenter` (`✕`) and UI hover tracking.
pub struct HardwareDotCursor {
    backups: Vec<SavedCursorEntry>,
    dot_images: CFTypeRef,
    active: bool,
}

impl HardwareDotCursor {
    pub fn new() -> Self {
        Self {
            backups: Vec::new(),
            dot_images: std::ptr::null(),
            active: false,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    unsafe fn ensure_backups(&mut self, api: &CgsCursorApi, cid: u32) -> bool {
        if !self.backups.is_empty() {
            return true;
        }
        let mut live_arrow_is_dot = false;
        let mut entries = Vec::new();
        for &name in &CORE_CURSOR_NAMES {
            let Ok(cstr) = CString::new(name) else { continue };
            let mut sz = CGSize::default();
            let mut hs = CGPoint::default();
            let mut fc = 0usize;
            let mut fd = 0.0f64;
            let mut arr: CFTypeRef = std::ptr::null();
            if (api.copy)(cid, cstr.as_ptr(), &mut sz, &mut hs, &mut fc, &mut fd, &mut arr) == 0 && !arr.is_null() {
                if looks_like_our_dot(name, sz, hs) {
                    live_arrow_is_dot = true;
                }
                let n = CFArrayGetCount(arr).clamp(0, 16);
                let mut reps_rgba = Vec::new();
                for i in 0..n {
                    let im = CFArrayGetValueAtIndex(arr, i);
                    if let Some(rep) = rgba_from_cgimage(im) {
                        reps_rgba.push(rep);
                    }
                }
                entries.push(SavedCursorEntry {
                    name: name.to_string(),
                    size: sz,
                    hotspot: hs,
                    frame_count: fc.max(1),
                    frame_duration: fd,
                    images: arr,
                    reps_rgba,
                });
            }
        }
        if live_arrow_is_dot {
            let disk = load_backup_disk();
            if !disk.is_empty() {
                self.backups = disk;
                return true;
            }
        } else if !entries.is_empty() {
            save_backup_disk(&entries);
        }
        self.backups = entries;
        !self.backups.is_empty()
    }

    pub fn apply(&mut self) -> bool {
        if self.active {
            return true;
        }
        unsafe {
            let Some(api) = cgs_cursor_api() else { return false };
            let cid = CGSMainConnectionID();
            if !self.ensure_backups(api, cid) {
                return false;
            }
            if self.dot_images.is_null() {
                let reps = [
                    (24usize, 24usize, render_dot_rgba(24)),
                    (48usize, 48usize, render_dot_rgba(48)),
                    (120usize, 120usize, render_dot_rgba(120)),
                ];
                self.dot_images = make_cfarray_from_rgba(&reps);
            }
            if self.dot_images.is_null() {
                return false;
            }

            let mut scale = 1.0f32;
            if let Some(f) = api.get_scale {
                let _ = f(cid, &mut scale);
            }
            let scaled_pt = (24.0 / scale.clamp(1.0, 4.0) as f64).clamp(8.0, 24.0);
            let scaled_sz = CGSize { width: scaled_pt, height: scaled_pt };
            let scaled_hs = CGPoint { x: scaled_pt * 0.5, y: scaled_pt * 0.5 };
            let base_sz = CGSize { width: 24.0, height: 24.0 };
            let base_hs = CGPoint { x: 12.0, y: 12.0 };

            let mut seed = 0i32;
            let mut ok_primary = false;
            for &name in &CORE_CURSOR_NAMES {
                let Ok(cstr) = CString::new(name) else { continue };
                let (sz, hs) = if name.ends_with('S') { (scaled_sz, scaled_hs) } else { (base_sz, base_hs) };
                let err = (api.reg)(cid, cstr.as_ptr(), true, true, sz, hs, 1, 0.0, self.dot_images, &mut seed);
                if name == "com.apple.coregraphics.ArrowS" && err == 0 {
                    ok_primary = true;
                }
            }
            if !ok_primary {
                return false;
            }
            // Replace standard interactive CoreCursor slots (pointing hand, link, resize, text, etc.)
            // leaving com.apple.coregraphics.Empty (ID 8) and busy spinner (ID 4) intact.
            for id in 2..=43 {
                if id == 4 {
                    continue;
                }
                let nm = format!("com.apple.cursor.{id}");
                if let Ok(cstr) = CString::new(nm) {
                    let _ = (api.reg)(cid, cstr.as_ptr(), true, true, scaled_sz, scaled_hs, 1, 0.0, self.dot_images, &mut seed);
                }
            }
            self.active = true;
            true
        }
    }

    pub fn restore_stale_if_needed(&mut self) {
        unsafe {
            let Some(api) = cgs_cursor_api() else { return };
            let cid = CGSMainConnectionID();
            let mut sz = CGSize::default();
            let mut hs = CGPoint::default();
            let mut fc = 0usize;
            let mut fd = 0.0f64;
            let mut arr: CFTypeRef = std::ptr::null();
            let Ok(cstr) = CString::new("com.apple.coregraphics.ArrowS") else { return };
            if (api.copy)(cid, cstr.as_ptr(), &mut sz, &mut hs, &mut fc, &mut fd, &mut arr) == 0 {
                if !arr.is_null() {
                    CFRelease(arr);
                }
                if looks_like_our_dot("com.apple.coregraphics.ArrowS", sz, hs) {
                    let disk = load_backup_disk();
                    if !disk.is_empty() {
                        self.backups = disk;
                        self.active = true;
                        self.restore();
                    }
                }
            }
        }
    }

    pub fn restore(&mut self) {
        if !self.active {
            return;
        }
        unsafe {
            let Some(api) = cgs_cursor_api() else {
                self.active = false;
                return;
            };
            let cid = CGSMainConnectionID();
            if let Some(unreg) = api.unreg {
                let _ = unreg(cid);
            }
            if let Some(core_set) = api.core_set {
                for id in 0..44 {
                    let _ = core_set(cid, id);
                }
            }
            let mut seed = 0i32;
            for b in &self.backups {
                if let Ok(cstr) = CString::new(b.name.as_str()) {
                    let _ = (api.reg)(
                        cid,
                        cstr.as_ptr(),
                        true,
                        true,
                        b.size,
                        b.hotspot,
                        b.frame_count,
                        b.frame_duration,
                        b.images,
                        &mut seed,
                    );
                }
            }
            self.active = false;
        }
    }
}

impl Drop for HardwareDotCursor {
    fn drop(&mut self) {
        self.restore();
        if !self.dot_images.is_null() {
            unsafe { CFRelease(self.dot_images) };
            self.dot_images = std::ptr::null();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hardware_dot_renders_and_detects_dot_geometry() {
        let px = render_dot_rgba(24);
        assert_eq!(px.len(), 24 * 24 * 4);
        let center_a = px[(12 * 24 + 12) * 4 + 3];
        let corner_a = px[3];
        assert!(center_a > 240);
        assert_eq!(corner_a, 0);

        assert!(looks_like_our_dot(
            "com.apple.coregraphics.ArrowS",
            CGSize { width: 15.55, height: 15.55 },
            CGPoint { x: 7.77, y: 7.77 }
        ));
        assert!(!looks_like_our_dot(
            "com.apple.coregraphics.ArrowS",
            CGSize { width: 28.0, height: 40.0 },
            CGPoint { x: 5.0, y: 5.0 }
        ));
    }
}
