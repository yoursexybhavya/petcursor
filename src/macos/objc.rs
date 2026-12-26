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

/// Returns `true` when `[NSCursor currentSystemCursor]` is empty or has all-zero alpha (e.g. CSS `cursor: none`).
pub unsafe fn is_system_cursor_blank() -> bool {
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

/// 1x1 fully transparent NSCursor used on Play views so the OS arrow never flickers
/// or fights `#dot` inside the Studio window.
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
