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
    pub fn CFDictionaryGetValue(the_dict: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    pub fn CFNumberGetValue(number: CFTypeRef, the_type: isize, value_ptr: *mut c_void) -> u8;
    pub fn CGRectMakeWithDictionaryRepresentation(dict: CFTypeRef, rect: *mut CGRect) -> u8;
    pub fn CGPathCreateWithEllipseInRect(rect: CGRect, transform: *const c_void) -> *const c_void;
    pub fn CGPathRelease(path: *const c_void);

    pub fn MTLCreateSystemDefaultDevice() -> Id;
    pub fn CACurrentMediaTime() -> f64;
    pub static _NSConcreteGlobalBlock: *const c_void;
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
