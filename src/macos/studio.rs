use std::ffi::{c_void, CStr};
use std::ptr::null_mut;

use crate::audio::AudioEngine;
use crate::clips::{eval_clip, ClipId};
use crate::controller::{PetController, PetState, SwatSide};
use crate::macos::metal::{
    pet_tight_rect, yarn_tight_rect, GpuDotUniforms, MetalContext, MetalSurface,
};
use crate::macos::objc::{
    ca_transaction_begin_no_actions, ca_transaction_commit, class_addMethod, cls,
    kCGWindowAlpha, kCGWindowBounds, kCGWindowLayer, kCGWindowNumber, kCGWindowOwnerPID,
    make_empty_cursor, msg0, msg1, msg2, msg3, msg4, ns_string, nsimage_from_bgra,
    objc_allocateClassPair, objc_registerClassPair, sel, CACurrentMediaTime, CFArrayGetCount,
    CFArrayGetValueAtIndex, CFDictionaryGetValue, CFNumberGetValue, CFRelease,
    CGEventSourceFlagsState, CGPathCreateWithEllipseInRect, CGPathRelease, CGPoint, CGRect,
    CGRectMakeWithDictionaryRepresentation, CGSize, CGWindowListCopyWindowInfo, Class, Id, NIL,
    NO, YES,
};
use crate::math::{COS_E, SIN_E};
use crate::pose::{
    rgb_to_hue_tone, tone_sb_to_rgb, PetAppearance, PetCategory, SpeciesId, EYE_PRESETS,
};
use crate::raster::{
    draw_bmc_cup_bgra, draw_hue_bar_bgra, draw_rainbow_dot_bgra, draw_tone_bar_bgra,
};
use crate::rig::{pack_appearance_frame_opts, scene_signature, GpuFrame};
use crate::updater::{current_state, is_update_locked, UpdateState, APP_VERSION};
use crate::yarn::YarnBall;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum StudioTab {
    Play = 0,
    SpriteSheet = 1,
}

#[derive(Copy, Clone)]
pub enum StudioCommand {
    None,
    ToggleDesktopPause,
    ToggleDesktopReplace,
    ToggleSound,
    SetVolume(f32),
    SetAppearance(PetAppearance),
    RequestScrollPermission,
    CheckUpdates,
    OpenSupport,
}

struct MeowCardState {
    x: f32,
    y: f32,
    dragging: bool,
    drag_grabbed: bool,
    drag_start_ms: f64,
    drag_is_copy: bool,
    selected: bool,
    drag_off_x: f32,
    drag_off_y: f32,
    moved_px: f32,
    trashed: bool,
    renamed_purr: bool,
    duplicated: bool,
    ctrl_down: bool,
    copy_x: f32,
    copy_y: f32,
    open_modal: u8, // 0=none, 1=open text, 2=get info
}

struct PlayDemo {
    active_btn: Option<usize>,
    timer: f32,
    mode: u8, // 0=none, 1=move orbit, 2=drag_yarn, 3=load_hold
}

const DOCK_SPECS: [(&str, ClipId, f32); 11] = [
    ("Move", ClipId::Walk, 0.25),
    ("Click", ClipId::PawLeft, 0.36),
    ("Right click", ClipId::PawRight, 0.36),
    ("Middle click", ClipId::PawBoth, 0.38),
    ("Drag yarn", ClipId::Stretch, 0.45),
    ("Load", ClipId::Loading, 0.25),
    ("Scroll", ClipId::Roll, 0.35),
    ("Volume keys", ClipId::Meow, 0.48),
    ("Shake gently", ClipId::Purr360, 0.36),
    ("Shake hard", ClipId::SpinFall, 0.56),
    ("Rest", ClipId::Sleep, 0.30),
];

const FEATURED_DOCK: [(&str, usize); 4] = [
    ("Click", 1),
    ("Scroll", 6),
    ("Rest", 10),
    ("Volume keys", 7),
];

const COMPASS_DIRS: [(isize, &str, f32); 9] = [
    (0, "↖", -2.356),
    (1, "↑", 3.1416),
    (2, "↗", 2.356),
    (3, "←", -1.5708),
    (4, "⟳", -0.7854),
    (5, "→", 1.5708),
    (6, "↙", -0.7854),
    (7, "↓", 0.0),
    (8, "↘", 0.7854),
];

const SPEEDS: [f32; 4] = [0.25, 0.5, 1.0, 1.5];

pub struct StudioWindow {
    pub window: Id,
    pub visible: bool,
    pub pointer_inside: bool,
    tab: StudioTab,

    _root_view: Id,
    header_view: Id,
    logo_iv: Id,
    title_lbl: Id,
    tab_play_btn: Id,
    tab_sheet_btn: Id,
    animals_btn: Id,
    scroll_unlock_btn: Id,
    desktop_mode_btn: Id,
    replace_btn: Id,
    coffee_btn: Id,
    update_btn: Id,
    sound_btn: Id,

    // Right "Choose your animal" drawer & color/shading customization
    drawer_open: bool,
    drawer_cat: PetCategory,
    coat_custom_open: bool,
    eye_custom_open: bool,
    coat_hue: f32,
    coat_tone: f32,
    eye_hue: f32,
    eye_tone: f32,
    drawer_view: Id,
    drawer_title_lbl: Id,
    drawer_close_btn: Id,
    drawer_cat_btns: Vec<Id>,
    drawer_scroll: Id,
    drawer_doc: Id,
    drawer_card_views: Vec<Id>,
    drawer_card_imgs: Vec<Id>,
    drawer_card_badges: Vec<Id>,
    drawer_card_btns: Vec<Id>,
    drawer_custom_panel: Id,
    drawer_div_layer: Id,
    shade_lbl: Id,
    shade_sub_lbl: Id,
    shade_toggle_btn: Id,
    coat_sec_lbl: Id,
    coat_swatch_btns: Vec<Id>,
    coat_custom_btn: Id,
    coat_hue_view: Id,
    coat_tone_view: Id,
    eye_sec_lbl: Id,
    eye_swatch_btns: Vec<Id>,
    eye_custom_btn: Id,
    eye_hue_view: Id,
    eye_tone_view: Id,

    // Online-only mandatory Update Lock overlay
    lock_view: Id,
    lock_card: Id,
    lock_icon_iv: Id,
    lock_title_lbl: Id,
    lock_body_lbl: Id,
    lock_install_btn: Id,
    lock_coffee_btn: Id,
    was_lock_shown: bool,

    // Play tab views & sim state
    play_container: Id,
    play_arena_view: Id,
    play_metal_view: Id,
    play_surface: MetalSurface,
    vol_view: Id,
    vol_fill_layer: Id,
    vol_knob_layer: Id,
    vol_icon_iv: Id,
    vol_dragging: bool,
    vol_hover: bool,

    meow_card_view: Id,
    meow_badge: Id,
    meow_name_lbl: Id,
    meow_copy_view: Id,
    meow_copy_badge: Id,
    meow_modal_view: Id,
    meow_modal_title: Id,
    meow_modal_body: Id,
    _meow_modal_close: Id,
    meow_menu: Id,
    restore_meow_btn: Id,

    dock_bg: Id,
    dock_halos: Vec<Id>,
    dock_btns: Vec<Id>,
    featured_btns: Vec<Id>,
    moves_toggle_btn: Id,
    all_moves_open: bool,
    dock_hover_idx: Option<usize>,
    dock_anim_prev: Option<usize>,
    dock_anim_phase: f32,
    dock_anim_accum: f32,
    dock_live_img: Id,
    load_progress_layer: Id,

    play_ctrl: PetController,
    play_yarn: YarnBall,
    play_yarn_held: bool,
    play_pointer: (f32, f32),
    play_dot: (f32, f32),
    play_inside: bool,
    play_hover_arena: bool,
    play_btn_pressed: bool,
    play_input_ms: f64,
    empty_cursor: Id,
    cocoa_cursor_hidden: bool,
    draw_play_dot: bool,
    play_ripple: Option<(f32, f32, f32, f32)>,
    play_prev_pos: Option<(f32, f32)>,
    play_state: PetState,
    play_away: f32,
    meow_card: MeowCardState,
    play_demo: PlayDemo,
    last_occ_ms: f64,
    last_occ_res: bool,

    // Sprite sheet views & state
    sheet_container: Id,
    turntable_stage: Id,
    turntable_metal_view: Id,
    turntable_surface: MetalSurface,
    turntable_hint_lbl: Id,
    turntable_disc_layer: Id,
    turntable_dir_dots: Vec<Id>,

    inspector_card: Id,
    clip_btns: Vec<Id>,
    play_pause_btn: Id,
    prev_btn: Id,
    next_btn: Id,
    frame_lbl: Id,
    scrubber: Id,
    speed_btns: Vec<Id>,
    compass_btns: Vec<Id>,
    bones_btn: Id,
    strip_card: Id,
    strip_view: Id,
    strip_metal_view: Id,
    strip_surface: MetalSurface,
    strip_cursor_layer: Id,

    sheet_clip: ClipId,
    sheet_phase: f32,
    sheet_playing: bool,
    sheet_speed: f32,
    sheet_dir_idx: usize,
    sheet_base_yaw: f32,
    sheet_orbit_yaw: f32,
    sheet_dragging: bool,
    sheet_last_x: f32,
    sheet_show_bones: bool,
    last_scrub_frame: isize,
    turntable_dirty: bool,
    last_play_sig: u64,
    cached_strip_key: Option<(PetAppearance, ClipId, i32, bool, i32, i32)>,

    win_w: f64,
    win_h: f64,
    backing: f64,
    appearance: PetAppearance,
    volume: f32,
    sound_on: bool,
    listen_ok: bool,
    pub pending_cmd: StudioCommand,
    cached_thumb_app: Option<PetAppearance>,
    cached_grid_shading: Option<bool>,
    gpu_frame: Box<GpuFrame>,
    strip_frames: Vec<GpuFrame>,
    species_imgs: Vec<Id>,
    dock_imgs: Vec<Id>,
    _cup_img: Id,
    _rainbow_img: Id,
}

static mut STUDIO_PTR: *mut StudioWindow = null_mut();

pub unsafe fn studio_instance<'a>() -> Option<&'a mut StudioWindow> {
    if STUDIO_PTR.is_null() {
        None
    } else {
        Some(&mut *STUDIO_PTR)
    }
}

unsafe fn cg_color(r: f64, g: f64, b: f64, a: f64) -> Id {
    let col: Id = msg4(cls(c"NSColor"), c"colorWithSRGBRed:green:blue:alpha:", r, g, b, a);
    msg0(col, c"CGColor")
}

unsafe fn style_view(view: Id, bg: [f64; 4], radius: f64, bd_w: f64, bd: [f64; 4]) {
    let _: () = msg1(view, c"setWantsLayer:", YES);
    let layer: Id = msg0(view, c"layer");
    if !layer.is_null() {
        let _: () = msg1(layer, c"setBackgroundColor:", cg_color(bg[0], bg[1], bg[2], bg[3]));
        let _: () = msg1(layer, c"setCornerRadius:", radius);
        let _: () = msg1(layer, c"setBorderWidth:", bd_w);
        let _: () = msg1(layer, c"setBorderColor:", cg_color(bd[0], bd[1], bd[2], bd[3]));
    }
}

unsafe fn make_attributed(text: &str, size: f64, semibold: bool, rgb: [f64; 3], align: usize) -> Id {
    let font: Id = if semibold {
        msg2(cls(c"NSFont"), c"systemFontOfSize:weight:", size, 0.28f64)
    } else {
        msg1(cls(c"NSFont"), c"systemFontOfSize:", size)
    };
    let color: Id = msg4(cls(c"NSColor"), c"colorWithSRGBRed:green:blue:alpha:", rgb[0], rgb[1], rgb[2], 1.0f64);
    let pstyle: Id = msg0(cls(c"NSMutableParagraphStyle"), c"new");
    let _: () = msg1(pstyle, c"setAlignment:", align);

    let keys = [
        ns_string("NSFont"),
        ns_string("NSColor"),
        ns_string("NSParagraphStyle"),
    ];
    let vals = [font, color, pstyle];
    let dict: Id = msg3(
        cls(c"NSDictionary"),
        c"dictionaryWithObjects:forKeys:count:",
        vals.as_ptr(),
        keys.as_ptr(),
        3usize,
    );
    let astr: Id = msg2(
        msg0::<Id>(cls(c"NSAttributedString"), c"alloc"),
        c"initWithString:attributes:",
        ns_string(text),
        dict,
    );
    let _: () = msg0(pstyle, c"release");
    astr
}

unsafe fn make_pill_btn(
    target: Id,
    action: &CStr,
    tag: isize,
    title: &str,
    size: f64,
    semibold: bool,
) -> Id {
    let btn: Id = msg1(msg0::<Id>(cls(c"NSButton"), c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 60.0, 28.0));
    let _: () = msg1(btn, c"setBordered:", NO);
    let _: () = msg1(btn, c"setButtonType:", 0usize);
    let _: () = msg1(btn, c"setTarget:", target);
    let _: () = msg1(btn, c"setAction:", sel(action));
    let _: () = msg1(btn, c"setTag:", tag);
    let _: () = msg1(btn, c"setWantsLayer:", YES);
    let astr = make_attributed(title, size, semibold, [0.10, 0.10, 0.10], 1);
    let _: () = msg1(btn, c"setAttributedTitle:", astr);
    let _: () = msg0(astr, c"release");
    btn
}

unsafe fn paint_amber_pill(btn: Id, title: &str, size: f64, semibold: bool, active: bool, radius: f64) {
    let bg = if active { [0.914, 0.710, 0.227, 1.0] } else { [0.965, 0.965, 0.953, 1.0] };
    let fg = if active { [0.09, 0.09, 0.09] } else { [0.22, 0.22, 0.22] };
    let bd = if active { [0.85, 0.64, 0.16, 1.0] } else { [0.85, 0.85, 0.83, 1.0] };
    style_view(btn, bg, radius, 1.0, bd);
    let astr = make_attributed(title, size, semibold, fg, 1);
    let _: () = msg1(btn, c"setAttributedTitle:", astr);
    let _: () = msg0(astr, c"release");
}

unsafe fn paint_coffee_pill(btn: Id, title: &str, size: f64, radius: f64) {
    style_view(btn, [1.0, 0.867, 0.0, 1.0], radius, 1.0, [0.85, 0.71, 0.0, 1.0]);
    let astr = make_attributed(title, size, true, [0.05, 0.05, 0.05], 1);
    let _: () = msg1(btn, c"setAttributedTitle:", astr);
    let _: () = msg0(astr, c"release");
}

unsafe fn paint_pill(btn: Id, title: &str, size: f64, semibold: bool, active: bool, radius: f64) {
    let bg = if active { [0.985, 0.985, 0.975, 1.0] } else { [0.918, 0.918, 0.910, 0.85] };
    let fg = if active { [0.08, 0.08, 0.08] } else { [0.35, 0.35, 0.35] };
    let bd = if active { [0.80, 0.80, 0.78, 1.0] } else { [0.84, 0.84, 0.82, 0.75] };
    style_view(btn, bg, radius, 1.0, bd);
    let astr = make_attributed(title, size, semibold, fg, 1);
    let _: () = msg1(btn, c"setAttributedTitle:", astr);
    let _: () = msg0(astr, c"release");
}

unsafe fn make_label(text: &str, size: f64, semibold: bool, rgb: [f64; 3], align: usize) -> Id {
    let lbl: Id = msg1(
        msg0::<Id>(cls(c"NSTextField"), c"alloc"),
        c"initWithFrame:",
        CGRect::new(0.0, 0.0, 140.0, 22.0),
    );
    let _: () = msg1(lbl, c"setBezeled:", NO);
    let _: () = msg1(lbl, c"setDrawsBackground:", NO);
    let _: () = msg1(lbl, c"setEditable:", NO);
    let _: () = msg1(lbl, c"setSelectable:", NO);
    let astr = make_attributed(text, size, semibold, rgb, align);
    let _: () = msg1(lbl, c"setAttributedStringValue:", astr);
    let _: () = msg0(astr, c"release");
    lbl
}

unsafe fn set_label_text(lbl: Id, text: &str, size: f64, semibold: bool, rgb: [f64; 3], align: usize) {
    let astr = make_attributed(text, size, semibold, rgb, align);
    let _: () = msg1(lbl, c"setAttributedStringValue:", astr);
    let _: () = msg0(astr, c"release");
}

// ---------- Objective-C Callbacks & Custom View Handlers ----------

extern "C" fn view_is_flipped(_self: Id, _sel: *mut c_void) -> i8 {
    1
}

extern "C" fn passthrough_hit_test(_self: Id, _sel: *mut c_void, _pt: CGPoint) -> Id {
    NIL
}

extern "C" fn win_should_close(_self: Id, _sel: *mut c_void, sender: Id) -> i8 {
    unsafe {
        if let Some(st) = studio_instance() {
            st.visible = false;
            st.pointer_inside = false;
            st.play_hover_arena = false;
        }
        let _: () = msg1(sender, c"orderOut:", NIL);
    }
    NO
}

extern "C" fn win_did_resize(_self: Id, _sel: *mut c_void, _notif: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            let cv: Id = msg0(st.window, c"contentView");
            let r: CGRect = msg0(cv, c"bounds");
            let backing: f64 = msg0(st.window, c"backingScaleFactor");
            st.backing = backing.max(1.0);
            st.layout(r.size.width, r.size.height);
        }
    }
}

extern "C" fn arena_update_tracking(this: Id, _sel: *mut c_void) {
    unsafe {
        let areas: Id = msg0(this, c"trackingAreas");
        let n: usize = msg0(areas, c"count");
        for i in 0..n {
            let ta: Id = msg1(areas, c"objectAtIndex:", i);
            let _: () = msg1(this, c"removeTrackingArea:", ta);
        }
        let bounds: CGRect = msg0(this, c"bounds");
        let opts: usize = 0x1 | 0x2 | 0x80 | 0x200;
        let ta: Id = msg4(
            msg0::<Id>(cls(c"NSTrackingArea"), c"alloc"),
            c"initWithRect:options:owner:userInfo:",
            bounds,
            opts,
            this,
            NIL,
        );
        let _: () = msg1(this, c"addTrackingArea:", ta);
        let _: () = msg0(ta, c"release");
    }
}

unsafe fn arena_local_pt(view: Id, ev: Id) -> (f32, f32) {
    let win_pt: CGPoint = msg0(ev, c"locationInWindow");
    let f_conv: unsafe extern "C" fn(Id, crate::macos::objc::Sel, CGPoint, Id) -> CGPoint =
        std::mem::transmute(crate::macos::objc::objc_msgSend as *const c_void);
    let lp = f_conv(view, sel(c"convertPoint:fromView:"), win_pt, NIL);
    (lp.x as f32, lp.y as f32)
}

extern "C" fn play_reset_cursor_rects(this: Id, _sel: *mut c_void) {
    unsafe {
        if let Some(st) = studio_instance() {
            if st.tab == StudioTab::Play
                && st.cocoa_cursor_hidden
                && st.meow_card.open_modal == 0
                && !st.empty_cursor.is_null()
            {
                let bounds: CGRect = msg0(this, c"bounds");
                let _: () = msg2(this, c"addCursorRect:cursor:", bounds, st.empty_cursor);
            }
        }
    }
}

extern "C" fn arena_mouse_moved(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        let now_ms = CACurrentMediaTime() * 1000.0;
        if let Some(st) = studio_instance() {
            if st.play_demo.mode != 1 {
                st.play_demo.mode = 0;
                st.play_demo.active_btn = None;
            }
            st.play_hover_arena = true;
            st.play_input_ms = now_ms;
            st.play_pointer = (x, y);
            st.play_ctrl.pointer_move(x, y, now_ms);
        }
    }
}

extern "C" fn arena_mouse_exited(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.play_hover_arena = false;
        }
    }
}

extern "C" fn arena_mouse_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        let flags: usize = msg0(ev, c"modifierFlags");
        let ctrl = (flags & (1 << 18)) != 0;
        let now_ms = CACurrentMediaTime() * 1000.0;
        if let Some(st) = studio_instance() {
            if st.meow_card.open_modal != 0 {
                return;
            }
            st.meow_card.selected = false;
            st.refresh_meow_selection();
            st.play_demo.mode = 0;
            st.play_demo.active_btn = None;
            st.play_btn_pressed = true;
            st.play_input_ms = now_ms;
            st.play_pointer = (x, y);
            let (ycx, ycy) = st.play_yarn.center_2d();
            if (x - ycx).hypot(y - ycy) <= st.play_yarn.r + 18.0 {
                st.play_yarn_held = true;
                st.play_ctrl.pointer_move(x, y, now_ms);
                st.play_ctrl.grab(st.play_yarn.r * 1.45 / 1.25, st.play_yarn.r * COS_E, None);
            } else {
                st.play_ctrl.press(if ctrl { SwatSide::Right } else { SwatSide::Left }, x, y, now_ms);
            }
        }
    }
}

extern "C" fn arena_mouse_dragged(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        let now_ms = CACurrentMediaTime() * 1000.0;
        if let Some(st) = studio_instance() {
            st.play_input_ms = now_ms;
            st.play_pointer = (x, y);
            st.play_ctrl.pointer_move(x, y, now_ms);
        }
    }
}

extern "C" fn arena_mouse_up(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.play_btn_pressed = false;
            if st.play_yarn_held {
                st.play_yarn_held = false;
                st.play_ctrl.drop();
                let spd = st.play_yarn.vx.hypot(st.play_yarn.vz);
                let cap = if spd < 60.0 { 0.0 } else { (1100.0 / spd).min(1.0) };
                st.play_yarn.vx *= cap;
                st.play_yarn.vz *= cap;
            }
        }
    }
}

extern "C" fn arena_right_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        if let Some(st) = studio_instance() {
            st.play_btn_pressed = true;
            st.play_ctrl.press(SwatSide::Right, x, y, CACurrentMediaTime() * 1000.0);
        }
    }
}

extern "C" fn arena_other_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        if let Some(st) = studio_instance() {
            st.play_btn_pressed = true;
            st.play_ctrl.press(SwatSide::Both, x, y, CACurrentMediaTime() * 1000.0);
        }
    }
}

extern "C" fn arena_scroll(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, y) = arena_local_pt(this, ev);
        let precise: i8 = msg0(ev, c"hasPreciseScrollingDeltas");
        let dx: f64 = msg0(ev, c"scrollingDeltaX");
        let dy: f64 = msg0(ev, c"scrollingDeltaY");
        let mul = if precise != 0 { 1.5 } else { 18.0 };
        if let Some(st) = studio_instance() {
            st.play_pointer = (x, y);
            st.play_ctrl.scroll((-dx * mul) as f32, (-dy * mul) as f32, CACurrentMediaTime() * 1000.0);
        }
    }
}

unsafe fn set_volume_from_y(st: &mut StudioWindow, y_local: f32) {
    // Bottom 40px is speaker icon zone; upper [14..186] maps 1.0 -> 0.0
    let track_top = 14.0f32;
    let track_bot = 186.0f32;
    let v = ((track_bot - y_local) / (track_bot - track_top)).clamp(0.0, 1.0);
    st.volume = v;
    st.sound_on = v > 0.01;
    st.refresh_vol_ui();
    st.pending_cmd = StudioCommand::SetVolume(v);
}

extern "C" fn vol_mouse_entered(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.vol_hover = true;
        }
    }
}

extern "C" fn vol_mouse_exited(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.vol_hover = false;
        }
    }
}

extern "C" fn vol_mouse_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (_, y) = arena_local_pt(this, ev);
        if let Some(st) = studio_instance() {
            st.vol_hover = true;
            if y >= 188.0 {
                let next_on = !st.sound_on;
                st.sound_on = next_on;
                if next_on && st.volume < 0.1 {
                    st.volume = 0.5;
                }
                st.refresh_vol_ui();
                st.pending_cmd = StudioCommand::ToggleSound;
            } else {
                st.vol_dragging = true;
                set_volume_from_y(st, y);
            }
        }
    }
}

extern "C" fn vol_mouse_dragged(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (_, y) = arena_local_pt(this, ev);
        if let Some(st) = studio_instance() {
            if st.vol_dragging {
                set_volume_from_y(st, y);
            }
        }
    }
}

extern "C" fn vol_mouse_up(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            if st.vol_dragging {
                st.vol_dragging = false;
                let loud = (st.volume - 0.12).max(0.0);
                st.play_ctrl.meow(loud);
            }
        }
    }
}

extern "C" fn vol_scroll(_this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let dy: f64 = msg0(ev, c"scrollingDeltaY");
        if let Some(st) = studio_instance() {
            let next = (st.volume + (dy as f32) * 0.015).clamp(0.0, 1.0);
            st.volume = next;
            st.sound_on = next > 0.01;
            st.refresh_vol_ui();
            st.pending_cmd = StudioCommand::SetVolume(next);
        }
    }
}

extern "C" fn meow_card_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let clicks: isize = msg0(ev, c"clickCount");
        let flags: usize = msg0(ev, c"modifierFlags");
        let ctrl = (flags & (1 << 18)) != 0;
        let now_ms = CACurrentMediaTime() * 1000.0;
        let is_copy = if let Some(st) = studio_instance() {
            this == st.meow_copy_view
        } else {
            false
        };
        if let Some(st) = studio_instance() {
            if clicks >= 2 {
                st.open_meow_modal(1);
                return;
            }
            let (ax, ay) = arena_local_pt(st.play_arena_view, ev);
            st.meow_card.selected = true;
            st.meow_card.drag_is_copy = is_copy;
            st.meow_card.dragging = true;
            st.meow_card.drag_grabbed = false;
            st.meow_card.drag_start_ms = now_ms;
            st.meow_card.ctrl_down = ctrl;
            st.play_btn_pressed = true;
            st.play_input_ms = now_ms;
            st.play_pointer = (ax, ay);
            let (bx, by) = if is_copy {
                (st.meow_card.copy_x, st.meow_card.copy_y)
            } else {
                (st.meow_card.x, st.meow_card.y)
            };
            st.meow_card.drag_off_x = ax - bx;
            st.meow_card.drag_off_y = ay - by;
            st.meow_card.moved_px = 0.0;
            st.refresh_meow_selection();
        }
    }
}

extern "C" fn meow_card_drag(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            if !st.meow_card.dragging {
                return;
            }
            let now_ms = CACurrentMediaTime() * 1000.0;
            let is_copy = this == st.meow_copy_view;
            let (ax, ay) = arena_local_pt(st.play_arena_view, ev);
            let r: CGRect = msg0(st.play_arena_view, c"bounds");
            let nx = (ax - st.meow_card.drag_off_x).clamp(72.0, r.size.width as f32 - 84.0);
            let ny = (ay - st.meow_card.drag_off_y).clamp(16.0, r.size.height as f32 - 96.0);
            if is_copy {
                st.meow_card.moved_px += (nx - st.meow_card.copy_x).hypot(ny - st.meow_card.copy_y);
                st.meow_card.copy_x = nx;
                st.meow_card.copy_y = ny;
            } else {
                st.meow_card.moved_px += (nx - st.meow_card.x).hypot(ny - st.meow_card.y);
                st.meow_card.x = nx;
                st.meow_card.y = ny;
            }
            let _: () = msg1(this, c"setFrame:", CGRect::new(nx as f64, ny as f64, 72.0, 82.0));
            st.play_input_ms = now_ms;
            st.play_pointer = (ax, ay);
            st.play_dot = (ax, ay);
            if !st.meow_card.drag_grabbed
                && (st.meow_card.moved_px > 2.0 || (now_ms - st.meow_card.drag_start_ms) >= 180.0)
            {
                st.meow_card.drag_grabbed = true;
                st.play_ctrl.grab(16.0, 0.0, None);
            }
            st.play_ctrl.pointer_move(ax, ay, now_ms);
        }
    }
}

extern "C" fn meow_card_up(this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            let now_ms = CACurrentMediaTime() * 1000.0;
            st.meow_card.dragging = false;
            st.play_btn_pressed = false;
            st.play_input_ms = now_ms;
            if st.meow_card.drag_grabbed {
                st.meow_card.drag_grabbed = false;
                st.play_ctrl.drop();
            } else if st.meow_card.moved_px < 10.0 {
                let is_copy = this == st.meow_copy_view;
                let (cx, cy) = if is_copy {
                    (st.meow_card.copy_x + 36.0, st.meow_card.copy_y + 52.0)
                } else {
                    (st.meow_card.x + 36.0, st.meow_card.y + 52.0)
                };
                let ctrl = st.meow_card.ctrl_down || (CGEventSourceFlagsState(0) & 0x0004_0000) != 0;
                st.play_ctrl.press(if ctrl { SwatSide::Right } else { SwatSide::Left }, cx, cy, now_ms);
                st.play_ctrl.meow((st.volume - 0.1).max(0.25));
            }
        }
    }
}

extern "C" fn meow_card_right_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            let _: () = msg3(
                cls(c"NSMenu"),
                c"popUpContextMenu:withEvent:forView:",
                st.meow_menu,
                ev,
                this,
            );
        }
    }
}

extern "C" fn on_meow_menu_item(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag: isize = msg0(sender, c"tag");
        if let Some(st) = studio_instance() {
            match tag {
                0 => st.open_meow_modal(1),
                1 => st.open_meow_modal(2),
                2 => {
                    st.meow_card.duplicated = true;
                    st.meow_card.copy_x = st.meow_card.x;
                    st.meow_card.copy_y = (st.meow_card.y + 92.0).min(st.win_h as f32 - 260.0);
                    let _: () = msg1(st.meow_copy_view, c"setHidden:", NO);
                    let _: () = msg1(
                        st.meow_copy_view,
                        c"setFrame:",
                        CGRect::new(st.meow_card.copy_x as f64, st.meow_card.copy_y as f64, 72.0, 82.0),
                    );
                }
                3 => {
                    st.meow_card.renamed_purr = !st.meow_card.renamed_purr;
                    let name = if st.meow_card.renamed_purr { "purr.txt" } else { "meow.txt" };
                    set_label_text(st.meow_name_lbl, name, 11.5, false, [0.16, 0.16, 0.16], 1);
                }
                4 => {
                    st.meow_card.trashed = true;
                    st.meow_card.open_modal = 0;
                    let _: () = msg1(st.meow_card_view, c"setHidden:", YES);
                    let _: () = msg1(st.meow_copy_view, c"setHidden:", YES);
                    let _: () = msg1(st.meow_modal_view, c"setHidden:", YES);
                    let _: () = msg1(st.restore_meow_btn, c"setHidden:", NO);
                }
                _ => {}
            }
        }
    }
}

extern "C" fn on_restore_meow(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.meow_card.trashed = false;
            st.meow_card.duplicated = false;
            let _: () = msg1(st.meow_card_view, c"setHidden:", NO);
            let _: () = msg1(st.meow_copy_view, c"setHidden:", YES);
            let _: () = msg1(st.restore_meow_btn, c"setHidden:", YES);
        }
    }
}

extern "C" fn on_meow_modal_close(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.meow_card.open_modal = 0;
            let _: () = msg1(st.meow_modal_view, c"setHidden:", YES);
            let _: () = msg1(st.window, c"invalidateCursorRectsForView:", st.play_container);
        }
    }
}

extern "C" fn dock_btn_entered(this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        let tag: isize = msg0(this, c"tag");
        if let Some(st) = studio_instance() {
            st.dock_hover_idx = Some(tag as usize);
            st.refresh_dock_highlight();
        }
    }
}

extern "C" fn dock_btn_exited(this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        let tag: isize = msg0(this, c"tag");
        if let Some(st) = studio_instance() {
            if st.dock_hover_idx == Some(tag as usize) {
                st.dock_hover_idx = None;
                st.refresh_dock_highlight();
            }
        }
    }
}

extern "C" fn dock_btn_update_tracking(this: Id, _sel: *mut c_void) {
    unsafe {
        let areas: Id = msg0(this, c"trackingAreas");
        let n: usize = msg0(areas, c"count");
        for i in 0..n {
            let ta: Id = msg1(areas, c"objectAtIndex:", i);
            let _: () = msg1(this, c"removeTrackingArea:", ta);
        }
        let bounds: CGRect = msg0(this, c"bounds");
        let ta: Id = msg4(
            msg0::<Id>(cls(c"NSTrackingArea"), c"alloc"),
            c"initWithRect:options:owner:userInfo:",
            bounds,
            0x1usize | 0x80 | 0x200,
            this,
            NIL,
        );
        let _: () = msg1(this, c"addTrackingArea:", ta);
        let _: () = msg0(ta, c"release");
    }
}

extern "C" fn sheet_stage_down(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, _) = arena_local_pt(this, ev);
        let clicks: isize = msg0(ev, c"clickCount");
        if let Some(st) = studio_instance() {
            if clicks >= 2 {
                st.sheet_orbit_yaw = 0.0;
                st.turntable_dirty = true;
            }
            st.sheet_dragging = true;
            st.sheet_last_x = x;
        }
    }
}

extern "C" fn sheet_stage_drag(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, _) = arena_local_pt(this, ev);
        if let Some(st) = studio_instance() {
            if st.sheet_dragging {
                let dx = x - st.sheet_last_x;
                st.sheet_last_x = x;
                st.sheet_orbit_yaw = (st.sheet_orbit_yaw - dx * 0.015).rem_euclid(std::f32::consts::TAU);
                st.turntable_dirty = true;
            }
        }
    }
}

extern "C" fn sheet_stage_up(_this: Id, _sel: *mut c_void, _ev: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.sheet_dragging = false;
        }
    }
}

extern "C" fn sheet_strip_down_or_drag(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, _) = arena_local_pt(this, ev);
        let b: CGRect = msg0(this, c"bounds");
        let n_frames = if let Some(st) = studio_instance() {
            st.sheet_clip.meta().frames.max(1)
        } else {
            16
        };
        let n_cells = n_frames.min(16);
        let idx = ((x / (b.size.width as f32).max(1.0)) * n_cells as f32)
            .floor()
            .clamp(0.0, (n_cells - 1) as f32) as usize;
        if let Some(st) = studio_instance() {
            st.sheet_playing = false;
            st.sheet_phase = idx as f32 / n_cells as f32;
            st.turntable_dirty = true;
            st.refresh_sheet_controls();
        }
    }
}

extern "C" fn on_studio_tab(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag: isize = msg0(sender, c"tag");
        if let Some(st) = studio_instance() {
            st.set_tab(if tag == 1 { StudioTab::SpriteSheet } else { StudioTab::Play });
        }
    }
}

extern "C" fn on_studio_desktop_toggle(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::ToggleDesktopPause;
        }
    }
}

extern "C" fn on_studio_replace_toggle(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::ToggleDesktopReplace;
        }
    }
}

extern "C" fn on_studio_scroll_unlock(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::RequestScrollPermission;
        }
    }
}

extern "C" fn on_studio_sound_toggle(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::ToggleSound;
        }
    }
}

extern "C" fn on_studio_update_click(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::CheckUpdates;
        }
    }
}

extern "C" fn on_studio_coffee_click(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.pending_cmd = StudioCommand::OpenSupport;
        }
    }
}

extern "C" fn on_studio_animals_toggle(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.drawer_open = !st.drawer_open;
            let (w, h) = (st.win_w, st.win_h);
            st.layout(w, h);
            st.refresh_drawer_ui();
        }
    }
}

extern "C" fn on_drawer_close(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.drawer_open = false;
            let (w, h) = (st.win_w, st.win_h);
            st.layout(w, h);
            st.refresh_drawer_ui();
        }
    }
}

extern "C" fn on_drawer_cat(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let idx = msg0::<isize>(sender, c"tag") as usize;
        if let Some(&cat) = PetCategory::ALL.get(idx) {
            if let Some(st) = studio_instance() {
                st.drawer_cat = cat;
                let (w, h) = (st.win_w, st.win_h);
                st.refresh_drawer_grid(w, h);
                let _: () = msg1(st.drawer_doc, c"scrollPoint:", CGPoint { x: 0.0, y: 0.0 });
                st.refresh_drawer_ui();
            }
        }
    }
}

extern "C" fn on_drawer_card(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let slot = msg0::<isize>(sender, c"tag") as usize;
        if let Some(st) = studio_instance() {
            if let Some(&sp) = st.drawer_cat.species().get(slot) {
                let mut next = PetAppearance::from_species(sp);
                next.shading = st.appearance.shading;
                next.eye_preset = st.appearance.eye_preset;
                next.custom_eye_rgb = st.appearance.custom_eye_rgb;
                let (ch, ct) = rgb_to_hue_tone(next.coat_rgb());
                st.coat_hue = ch;
                st.coat_tone = ct;
                st.appearance = next;
                st.pending_cmd = StudioCommand::SetAppearance(next);
            }
        }
    }
}

extern "C" fn on_drawer_shading(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            let mut next = st.appearance;
            next.shading = !next.shading;
            st.appearance = next;
            st.pending_cmd = StudioCommand::SetAppearance(next);
        }
    }
}

extern "C" fn on_coat_swatch(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag = msg0::<isize>(sender, c"tag");
        if let Some(st) = studio_instance() {
            let mut next = st.appearance;
            if tag < 0 {
                st.coat_custom_open = !st.coat_custom_open;
                if st.coat_custom_open && next.custom_coat_rgb.is_none() {
                    next.custom_coat_rgb = Some(tone_sb_to_rgb(st.coat_hue, st.coat_tone));
                }
                let (w, h) = (st.win_w, st.win_h);
                st.layout(w, h);
            } else {
                st.coat_custom_open = false;
                let max_p = next.species.coat_presets().len().saturating_sub(1);
                next.coat_preset = (tag as usize).min(max_p) as u8;
                next.custom_coat_rgb = None;
                let (ch, ct) = rgb_to_hue_tone(next.coat_rgb());
                st.coat_hue = ch;
                st.coat_tone = ct;
                let (w, h) = (st.win_w, st.win_h);
                st.layout(w, h);
            }
            st.appearance = next;
            st.pending_cmd = StudioCommand::SetAppearance(next);
        }
    }
}

extern "C" fn on_eye_swatch(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let tag = msg0::<isize>(sender, c"tag");
        if let Some(st) = studio_instance() {
            let mut next = st.appearance;
            if tag < 0 {
                st.eye_custom_open = !st.eye_custom_open;
                if st.eye_custom_open && next.custom_eye_rgb.is_none() {
                    next.custom_eye_rgb = Some(tone_sb_to_rgb(st.eye_hue, st.eye_tone));
                }
                let (w, h) = (st.win_w, st.win_h);
                st.layout(w, h);
            } else {
                st.eye_custom_open = false;
                next.eye_preset = (tag as usize).min(EYE_PRESETS.len() - 1) as u8;
                next.custom_eye_rgb = None;
                let (eh, et) = rgb_to_hue_tone(next.eye_rgb());
                st.eye_hue = eh;
                st.eye_tone = et;
                let (w, h) = (st.win_w, st.win_h);
                st.layout(w, h);
            }
            st.appearance = next;
            st.pending_cmd = StudioCommand::SetAppearance(next);
        }
    }
}

unsafe fn update_picker_bar_at(st: &mut StudioWindow, bar_view: Id, x_local: f32, width: f64) {
    let t = (x_local / (width as f32).max(1.0)).clamp(0.0, 1.0);
    let mut next = st.appearance;
    if bar_view == st.coat_hue_view {
        st.coat_hue = t;
        st.coat_custom_open = true;
        next.custom_coat_rgb = Some(tone_sb_to_rgb(st.coat_hue, st.coat_tone));
    } else if bar_view == st.coat_tone_view {
        st.coat_tone = t;
        st.coat_custom_open = true;
        next.custom_coat_rgb = Some(tone_sb_to_rgb(st.coat_hue, st.coat_tone));
    } else if bar_view == st.eye_hue_view {
        st.eye_hue = t;
        st.eye_custom_open = true;
        next.custom_eye_rgb = Some(tone_sb_to_rgb(st.eye_hue, st.eye_tone));
    } else if bar_view == st.eye_tone_view {
        st.eye_tone = t;
        st.eye_custom_open = true;
        next.custom_eye_rgb = Some(tone_sb_to_rgb(st.eye_hue, st.eye_tone));
    } else {
        return;
    }
    st.appearance = next;
    st.pending_cmd = StudioCommand::SetAppearance(next);
}

extern "C" fn picker_bar_event(this: Id, _sel: *mut c_void, ev: Id) {
    unsafe {
        let (x, _) = arena_local_pt(this, ev);
        let b: CGRect = msg0(this, c"bounds");
        if let Some(st) = studio_instance() {
            update_picker_bar_at(st, this, x, b.size.width);
        }
    }
}

extern "C" fn lock_swallow_event(_this: Id, _sel: *mut c_void, _ev: Id) {}

extern "C" fn on_moves_toggle(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.all_moves_open = !st.all_moves_open;
            let (w, h) = (st.win_w, st.win_h);
            st.layout(w, h);
        }
    }
}

extern "C" fn on_studio_dock(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let idx = msg0::<isize>(sender, c"tag") as usize;
        if let Some(st) = studio_instance() {
            st.trigger_dock_action(idx);
        }
    }
}

extern "C" fn on_sheet_clip(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let idx = msg0::<isize>(sender, c"tag") as usize;
        if let Some(&clip) = ClipId::ALL.get(idx) {
            if let Some(st) = studio_instance() {
                st.sheet_clip = clip;
                st.sheet_phase = 0.0;
                st.sheet_playing = true;
                st.turntable_dirty = true;
                st.refresh_sheet_controls();
            }
        }
    }
}

extern "C" fn on_sheet_play_pause(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.sheet_playing = !st.sheet_playing;
            st.turntable_dirty = true;
            st.refresh_sheet_controls();
        }
    }
}

extern "C" fn on_sheet_step(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let delta: isize = msg0(sender, c"tag");
        if let Some(st) = studio_instance() {
            let n_frames = st.sheet_clip.meta().frames.max(1) as isize;
            st.sheet_playing = false;
            let cur = (st.sheet_phase * n_frames as f32).round() as isize;
            let next = (cur + delta).rem_euclid(n_frames);
            st.sheet_phase = next as f32 / n_frames as f32;
            st.turntable_dirty = true;
            st.refresh_sheet_controls();
        }
    }
}

extern "C" fn on_sheet_scrubber(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let v: f64 = msg0(sender, c"doubleValue");
        if let Some(st) = studio_instance() {
            st.sheet_playing = false;
            st.sheet_phase = (v as f32).clamp(0.0, 0.999);
            st.turntable_dirty = true;
            st.refresh_sheet_controls();
        }
    }
}

extern "C" fn on_sheet_speed(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let idx = msg0::<isize>(sender, c"tag") as usize;
        if let Some(&spd) = SPEEDS.get(idx) {
            if let Some(st) = studio_instance() {
                st.sheet_speed = spd;
                st.refresh_sheet_controls();
            }
        }
    }
}

extern "C" fn on_sheet_dir(_this: Id, _sel: *mut c_void, sender: Id) {
    unsafe {
        let idx = msg0::<isize>(sender, c"tag") as usize;
        if let Some(&(_, _, yaw)) = COMPASS_DIRS.get(idx) {
            if let Some(st) = studio_instance() {
                st.sheet_dir_idx = idx;
                st.sheet_base_yaw = yaw;
                if idx == 4 {
                    st.sheet_orbit_yaw = 0.0;
                }
                st.turntable_dirty = true;
                st.refresh_sheet_controls();
            }
        }
    }
}

extern "C" fn on_sheet_bones(_this: Id, _sel: *mut c_void, _sender: Id) {
    unsafe {
        if let Some(st) = studio_instance() {
            st.sheet_show_bones = !st.sheet_show_bones;
            st.turntable_dirty = true;
            st.refresh_sheet_controls();
        }
    }
}

unsafe fn register_studio_classes() -> (Class, Class, Class, Class, Class, Class, Class, Class, Class, Class, Class, Class) {
    let flipped_cls = objc_allocateClassPair(cls(c"NSView"), c"CatFlippedView".as_ptr(), 0);
    class_addMethod(flipped_cls, sel(c"isFlipped"), view_is_flipped as *const c_void, c"c@:".as_ptr());
    objc_registerClassPair(flipped_cls);

    let picker_cls = objc_allocateClassPair(cls(c"NSImageView"), c"CatPickerBarView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"mouseDown:", picker_bar_event as *const c_void, c"v@:@"),
        (c"mouseDragged:", picker_bar_event as *const c_void, c"v@:@"),
    ] {
        class_addMethod(picker_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(picker_cls);

    let lock_cls = objc_allocateClassPair(cls(c"NSView"), c"CatLockBackdropView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"mouseDown:", lock_swallow_event as *const c_void, c"v@:@"),
        (c"mouseDragged:", lock_swallow_event as *const c_void, c"v@:@"),
        (c"mouseUp:", lock_swallow_event as *const c_void, c"v@:@"),
        (c"rightMouseDown:", lock_swallow_event as *const c_void, c"v@:@"),
        (c"scrollWheel:", lock_swallow_event as *const c_void, c"v@:@"),
    ] {
        class_addMethod(lock_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(lock_cls);

    let pass_cls = objc_allocateClassPair(cls(c"NSView"), c"CatMetalPassView".as_ptr(), 0);
    class_addMethod(pass_cls, sel(c"isFlipped"), view_is_flipped as *const c_void, c"c@:".as_ptr());
    class_addMethod(pass_cls, sel(c"hitTest:"), passthrough_hit_test as *const c_void, c"@@:{CGPoint=dd}".as_ptr());
    objc_registerClassPair(pass_cls);

    let play_cls = objc_allocateClassPair(cls(c"NSView"), c"CatPlayView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"resetCursorRects", play_reset_cursor_rects as *const c_void, c"v@:"),
    ] {
        class_addMethod(play_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(play_cls);

    let arena_cls = objc_allocateClassPair(cls(c"NSView"), c"CatArenaView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"resetCursorRects", play_reset_cursor_rects as *const c_void, c"v@:"),
        (c"updateTrackingAreas", arena_update_tracking as *const c_void, c"v@:"),
        (c"mouseMoved:", arena_mouse_moved as *const c_void, c"v@:@"),
        (c"mouseExited:", arena_mouse_exited as *const c_void, c"v@:@"),
        (c"mouseDown:", arena_mouse_down as *const c_void, c"v@:@"),
        (c"mouseDragged:", arena_mouse_dragged as *const c_void, c"v@:@"),
        (c"mouseUp:", arena_mouse_up as *const c_void, c"v@:@"),
        (c"rightMouseDown:", arena_right_down as *const c_void, c"v@:@"),
        (c"rightMouseUp:", arena_mouse_up as *const c_void, c"v@:@"),
        (c"otherMouseDown:", arena_other_down as *const c_void, c"v@:@"),
        (c"otherMouseUp:", arena_mouse_up as *const c_void, c"v@:@"),
        (c"scrollWheel:", arena_scroll as *const c_void, c"v@:@"),
    ] {
        class_addMethod(arena_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(arena_cls);

    let vol_cls = objc_allocateClassPair(cls(c"NSView"), c"CatVolPillView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"resetCursorRects", play_reset_cursor_rects as *const c_void, c"v@:"),
        (c"updateTrackingAreas", arena_update_tracking as *const c_void, c"v@:"),
        (c"mouseEntered:", vol_mouse_entered as *const c_void, c"v@:@"),
        (c"mouseExited:", vol_mouse_exited as *const c_void, c"v@:@"),
        (c"mouseDown:", vol_mouse_down as *const c_void, c"v@:@"),
        (c"mouseDragged:", vol_mouse_dragged as *const c_void, c"v@:@"),
        (c"mouseUp:", vol_mouse_up as *const c_void, c"v@:@"),
        (c"scrollWheel:", vol_scroll as *const c_void, c"v@:@"),
    ] {
        class_addMethod(vol_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(vol_cls);

    let meow_cls = objc_allocateClassPair(cls(c"NSView"), c"CatMeowDocView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"resetCursorRects", play_reset_cursor_rects as *const c_void, c"v@:"),
        (c"mouseDown:", meow_card_down as *const c_void, c"v@:@"),
        (c"mouseDragged:", meow_card_drag as *const c_void, c"v@:@"),
        (c"mouseUp:", meow_card_up as *const c_void, c"v@:@"),
        (c"rightMouseDown:", meow_card_right_down as *const c_void, c"v@:@"),
    ] {
        class_addMethod(meow_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(meow_cls);

    let dock_btn_cls = objc_allocateClassPair(cls(c"NSButton"), c"CatDockButton".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"resetCursorRects", play_reset_cursor_rects as *const c_void, c"v@:"),
        (c"updateTrackingAreas", dock_btn_update_tracking as *const c_void, c"v@:"),
        (c"mouseEntered:", dock_btn_entered as *const c_void, c"v@:@"),
        (c"mouseExited:", dock_btn_exited as *const c_void, c"v@:@"),
    ] {
        class_addMethod(dock_btn_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(dock_btn_cls);

    let stage_cls = objc_allocateClassPair(cls(c"NSView"), c"CatSheetStageView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"mouseDown:", sheet_stage_down as *const c_void, c"v@:@"),
        (c"mouseDragged:", sheet_stage_drag as *const c_void, c"v@:@"),
        (c"mouseUp:", sheet_stage_up as *const c_void, c"v@:@"),
    ] {
        class_addMethod(stage_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(stage_cls);

    let strip_cls = objc_allocateClassPair(cls(c"NSView"), c"CatSheetStripView".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"isFlipped", view_is_flipped as *const c_void, c"c@:"),
        (c"mouseDown:", sheet_strip_down_or_drag as *const c_void, c"v@:@"),
        (c"mouseDragged:", sheet_strip_down_or_drag as *const c_void, c"v@:@"),
    ] {
        class_addMethod(strip_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(strip_cls);

    let ctrl_cls = objc_allocateClassPair(cls(c"NSObject"), c"CatStudioCtrl".as_ptr(), 0);
    for (name, imp, sig) in [
        (c"windowShouldClose:", win_should_close as *const c_void, c"c@:@"),
        (c"windowDidResize:", win_did_resize as *const c_void, c"v@:@"),
        (c"onStudioTab:", on_studio_tab as *const c_void, c"v@:@"),
        (c"onStudioDesktopToggle:", on_studio_desktop_toggle as *const c_void, c"v@:@"),
        (c"onStudioReplaceToggle:", on_studio_replace_toggle as *const c_void, c"v@:@"),
        (c"onStudioScrollUnlock:", on_studio_scroll_unlock as *const c_void, c"v@:@"),
        (c"onStudioSoundToggle:", on_studio_sound_toggle as *const c_void, c"v@:@"),
        (c"onStudioUpdateClick:", on_studio_update_click as *const c_void, c"v@:@"),
        (c"onStudioCoffeeClick:", on_studio_coffee_click as *const c_void, c"v@:@"),
        (c"onStudioAnimalsToggle:", on_studio_animals_toggle as *const c_void, c"v@:@"),
        (c"onDrawerClose:", on_drawer_close as *const c_void, c"v@:@"),
        (c"onDrawerCat:", on_drawer_cat as *const c_void, c"v@:@"),
        (c"onDrawerCard:", on_drawer_card as *const c_void, c"v@:@"),
        (c"onDrawerShading:", on_drawer_shading as *const c_void, c"v@:@"),
        (c"onCoatSwatch:", on_coat_swatch as *const c_void, c"v@:@"),
        (c"onEyeSwatch:", on_eye_swatch as *const c_void, c"v@:@"),
        (c"onMovesToggle:", on_moves_toggle as *const c_void, c"v@:@"),
        (c"onStudioDock:", on_studio_dock as *const c_void, c"v@:@"),
        (c"onMeowMenuItem:", on_meow_menu_item as *const c_void, c"v@:@"),
        (c"onRestoreMeow:", on_restore_meow as *const c_void, c"v@:@"),
        (c"onMeowModalClose:", on_meow_modal_close as *const c_void, c"v@:@"),
        (c"onSheetClip:", on_sheet_clip as *const c_void, c"v@:@"),
        (c"onSheetPlayPause:", on_sheet_play_pause as *const c_void, c"v@:@"),
        (c"onSheetStep:", on_sheet_step as *const c_void, c"v@:@"),
        (c"onSheetScrubber:", on_sheet_scrubber as *const c_void, c"v@:@"),
        (c"onSheetSpeed:", on_sheet_speed as *const c_void, c"v@:@"),
        (c"onSheetDir:", on_sheet_dir as *const c_void, c"v@:@"),
        (c"onSheetBones:", on_sheet_bones as *const c_void, c"v@:@"),
    ] {
        class_addMethod(ctrl_cls, sel(name), imp, sig.as_ptr());
    }
    objc_registerClassPair(ctrl_cls);

    (flipped_cls, pass_cls, play_cls, arena_cls, vol_cls, meow_cls, dock_btn_cls, stage_cls, strip_cls, ctrl_cls, picker_cls, lock_cls)
}

unsafe fn make_meow_doc_view(flipped_cls: Class, meow_cls: Class, label_txt: &str) -> (Id, Id, Id) {
    let view: Id = msg1(msg0::<Id>(meow_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 72.0, 82.0));
    let badge: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(13.0, 4.0, 46.0, 54.0));
    style_view(badge, [0.985, 0.985, 0.975, 1.0], 7.0, 1.0, [0.80, 0.80, 0.78, 1.0]);
    let txt_lbl = make_label("TXT", 10.5, true, [0.48, 0.48, 0.48], 1);
    let _: () = msg1(txt_lbl, c"setFrame:", CGRect::new(4.0, 20.0, 38.0, 16.0));
    let _: () = msg1(badge, c"addSubview:", txt_lbl);
    let name_lbl = make_label(label_txt, 11.5, false, [0.16, 0.16, 0.16], 1);
    let _: () = msg1(name_lbl, c"setFrame:", CGRect::new(0.0, 62.0, 72.0, 16.0));
    let _: () = msg1(view, c"addSubview:", badge);
    let _: () = msg1(view, c"addSubview:", name_lbl);
    (view, badge, name_lbl)
}

impl StudioWindow {
    pub fn create(metal: &MetalContext, appearance: PetAppearance, backing: f64) -> Box<Self> {
        unsafe {
            let (flipped_cls, pass_cls, play_cls, arena_cls, vol_cls, meow_cls, dock_btn_cls, stage_cls, strip_cls, ctrl_cls, picker_cls, lock_cls) =
                register_studio_classes();
            let empty_cursor = make_empty_cursor();
            let ctrl: Id = msg0(ctrl_cls, c"new");
            let win_w = 1120.0;
            let win_h = 740.0;

            let window: Id = msg4(
                msg0::<Id>(cls(c"NSWindow"), c"alloc"),
                c"initWithContentRect:styleMask:backing:defer:",
                CGRect::new(120.0, 110.0, win_w, win_h),
                15usize,
                2usize,
                NO,
            );
            let _: () = msg1(window, c"setTitle:", ns_string("Pet cursor"));
            let aqua: Id = msg1(cls(c"NSAppearance"), c"appearanceNamed:", ns_string("NSAppearanceNameAqua"));
            if !aqua.is_null() {
                let _: () = msg1(window, c"setAppearance:", aqua);
            }
            let _: () = msg1(window, c"setMinSize:", CGSize { width: 1060.0, height: 630.0 });
            let _: () = msg1(window, c"setReleasedWhenClosed:", NO);
            let _: () = msg1(window, c"setAcceptsMouseMovedEvents:", YES);
            let _: () = msg1(window, c"setDelegate:", ctrl);

            let root_view: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w, win_h));
            style_view(root_view, [0.918, 0.918, 0.918, 1.0], 0.0, 0.0, [0.0; 4]);
            let _: () = msg1(window, c"setContentView:", root_view);

            // Header bar matching cat-cursor-xi.vercel.app + circular 7-pet avatar switcher
            let header_view: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w, 66.0));
            style_view(header_view, [0.918, 0.918, 0.918, 1.0], 0.0, 0.0, [0.0; 4]);
            let _: () = msg1(root_view, c"addSubview:", header_view);

            let logo_iv: Id = msg1(msg0::<Id>(cls(c"NSImageView"), c"alloc"), c"initWithFrame:", CGRect::new(18.0, 17.0, 32.0, 32.0));
            let _: () = msg1(logo_iv, c"setImageScaling:", 3usize);
            let _: () = msg1(header_view, c"addSubview:", logo_iv);

            let title_lbl = make_label("Pet cursor", 17.0, true, [0.09, 0.09, 0.09], 0);
            let _: () = msg1(header_view, c"addSubview:", title_lbl);

            let tab_play_btn = make_pill_btn(ctrl, c"onStudioTab:", 0, "Play", 13.0, true);
            let tab_sheet_btn = make_pill_btn(ctrl, c"onStudioTab:", 1, "Sprite sheet", 13.0, true);
            let animals_btn = make_pill_btn(ctrl, c"onStudioAnimalsToggle:", 0, "Animals", 11.5, true);
            let _: () = msg1(animals_btn, c"setImagePosition:", 2usize);
            let _: () = msg1(animals_btn, c"setImageScaling:", 3usize);
            let desktop_mode_btn = make_pill_btn(ctrl, c"onStudioDesktopToggle:", 0, "Desktop: On", 11.5, true);
            let replace_btn = make_pill_btn(ctrl, c"onStudioReplaceToggle:", 0, "Pointer: Arrow", 11.5, false);
            let scroll_unlock_btn = make_pill_btn(ctrl, c"onStudioScrollUnlock:", 0, "Unlock Scroll", 11.0, true);

            let mut cup_buf = vec![0u8; 32 * 36 * 4];
            draw_bmc_cup_bgra(&mut cup_buf, 32, 4.0, 2.0, 32.0);
            let cup_img = nsimage_from_bgra(32, 36, &cup_buf, 15.0, 17.0);
            let coffee_btn = make_pill_btn(ctrl, c"onStudioCoffeeClick:", 0, " Buy me a coffee", 11.0, true);
            if !cup_img.is_null() {
                let _: () = msg1(coffee_btn, c"setImage:", cup_img);
                let _: () = msg1(coffee_btn, c"setImagePosition:", 2usize);
            }
            let update_btn = make_pill_btn(ctrl, c"onStudioUpdateClick:", 0, "Update", 11.0, false);
            let sound_btn = make_pill_btn(ctrl, c"onStudioSoundToggle:", 0, "", 12.0, false);

            for v in [tab_play_btn, tab_sheet_btn, animals_btn, scroll_unlock_btn, desktop_mode_btn, replace_btn, coffee_btn, update_btn, sound_btn] {
                let _: () = msg1(header_view, c"addSubview:", v);
            }

            // -------- Tab 1: Play Container --------
            let play_container: Id = msg1(msg0::<Id>(play_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 66.0, win_w, win_h - 66.0));
            let _: () = msg1(root_view, c"addSubview:", play_container);

            let play_arena_view: Id = msg1(msg0::<Id>(arena_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w, win_h - 180.0));
            style_view(play_arena_view, [0.918, 0.918, 0.918, 1.0], 0.0, 0.0, [0.0; 4]);
            let _: () = msg1(play_container, c"addSubview:", play_arena_view);

            // #vol Vertical Volume Pill Slider on left (40 x 230 matching site)
            let vol_view: Id = msg1(msg0::<Id>(vol_cls, c"alloc"), c"initWithFrame:", CGRect::new(26.0, 140.0, 40.0, 230.0));
            style_view(vol_view, [0.965, 0.965, 0.953, 0.96], 20.0, 1.0, [0.83, 0.83, 0.80, 1.0]);
            let v_root: Id = msg0(vol_view, c"layer");
            let vol_track: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(vol_track, c"setFrame:", CGRect::new(17.5, 16.0, 5.0, 170.0));
            let _: () = msg1(vol_track, c"setCornerRadius:", 2.5f64);
            let _: () = msg1(vol_track, c"setBackgroundColor:", cg_color(0.84, 0.84, 0.81, 1.0));
            let _: () = msg1(v_root, c"addSublayer:", vol_track);

            let vol_fill_layer: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(vol_fill_layer, c"setCornerRadius:", 2.5f64);
            let _: () = msg1(vol_fill_layer, c"setBackgroundColor:", cg_color(0.10, 0.10, 0.10, 1.0));
            let _: () = msg1(v_root, c"addSublayer:", vol_fill_layer);

            let vol_knob_layer: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(vol_knob_layer, c"setCornerRadius:", 7.0f64);
            let _: () = msg1(vol_knob_layer, c"setBackgroundColor:", cg_color(0.10, 0.10, 0.10, 1.0));
            let _: () = msg1(vol_knob_layer, c"setBorderColor:", cg_color(0.97, 0.97, 0.96, 1.0));
            let _: () = msg1(vol_knob_layer, c"setBorderWidth:", 2.0f64);
            let _: () = msg1(v_root, c"addSublayer:", vol_knob_layer);

            let vol_icon_iv: Id = msg1(msg0::<Id>(cls(c"NSImageView"), c"alloc"), c"initWithFrame:", CGRect::new(10.0, 198.0, 20.0, 20.0));
            let _: () = msg1(vol_view, c"addSubview:", vol_icon_iv);
            let _: () = msg1(play_arena_view, c"addSubview:", vol_view);

            // Draggable meow.txt (+ copy & Finder context menu + Open/Get Info modal)
            let meow_x = (win_w as f32) - 108.0;
            let meow_y = 24.0f32;
            let (meow_card_view, meow_badge, meow_name_lbl) = make_meow_doc_view(flipped_cls, meow_cls, "meow.txt");
            let _: () = msg1(meow_card_view, c"setFrame:", CGRect::new(meow_x as f64, meow_y as f64, 72.0, 82.0));
            let _: () = msg1(play_arena_view, c"addSubview:", meow_card_view);

            let (meow_copy_view, meow_copy_badge, _) = make_meow_doc_view(flipped_cls, meow_cls, "meow copy.txt");
            let _: () = msg1(meow_copy_view, c"setHidden:", YES);
            let _: () = msg1(play_arena_view, c"addSubview:", meow_copy_view);

            let restore_meow_btn = make_pill_btn(ctrl, c"onRestoreMeow:", 0, "Restore meow.txt", 11.5, true);
            paint_pill(restore_meow_btn, "Restore meow.txt", 11.5, true, true, 12.0);
            let _: () = msg1(restore_meow_btn, c"setHidden:", YES);
            let _: () = msg1(play_arena_view, c"addSubview:", restore_meow_btn);

            let meow_menu: Id = msg0(cls(c"NSMenu"), c"new");
            for (tag, title) in [(0, "Open"), (1, "Get Info"), (2, "Duplicate"), (3, "Rename"), (4, "Move to Trash")] {
                let it: Id = msg3(
                    msg0::<Id>(cls(c"NSMenuItem"), c"alloc"),
                    c"initWithTitle:action:keyEquivalent:",
                    ns_string(title),
                    sel(c"onMeowMenuItem:"),
                    ns_string(""),
                );
                let _: () = msg1(it, c"setTarget:", ctrl);
                let _: () = msg1(it, c"setTag:", tag as isize);
                let _: () = msg1(meow_menu, c"addItem:", it);
                let _: () = msg0(it, c"release");
            }

            // Floating meow.txt Open / Get Info modal
            let meow_modal_view: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 320.0, 190.0));
            style_view(meow_modal_view, [0.98, 0.98, 0.97, 1.0], 14.0, 1.0, [0.78, 0.78, 0.76, 1.0]);
            let _: () = msg1(meow_modal_view, c"setHidden:", YES);
            let meow_modal_title = make_label("meow.txt", 13.0, true, [0.1, 0.1, 0.1], 0);
            let _: () = msg1(meow_modal_title, c"setFrame:", CGRect::new(16.0, 12.0, 220.0, 20.0));
            let meow_modal_body = make_label("meow meow meow", 12.5, false, [0.22, 0.22, 0.22], 0);
            let _: () = msg1(meow_modal_body, c"setFrame:", CGRect::new(16.0, 44.0, 288.0, 128.0));
            let meow_modal_close = make_pill_btn(ctrl, c"onMeowModalClose:", 0, "✕", 11.5, true);
            paint_pill(meow_modal_close, "✕", 11.5, true, true, 11.0);
            let _: () = msg1(meow_modal_close, c"setFrame:", CGRect::new(280.0, 10.0, 24.0, 24.0));
            for v in [meow_modal_title, meow_modal_body, meow_modal_close] {
                let _: () = msg1(meow_modal_view, c"addSubview:", v);
            }
            let _meow_modal_close = meow_modal_close;
            let _: () = msg1(play_arena_view, c"addSubview:", meow_modal_view);

            // Bottom #moves dock: borderless transparent ground row with hover/amber oval halos
            let dock_bg: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(20.0, win_h - 178.0, win_w - 40.0, 102.0));
            style_view(dock_bg, [0.918, 0.918, 0.918, 0.0], 0.0, 0.0, [0.0; 4]);
            let _: () = msg1(play_container, c"addSubview:", dock_bg);

            let mut dock_halos = Vec::with_capacity(DOCK_SPECS.len());
            let mut dock_btns = Vec::with_capacity(DOCK_SPECS.len());
            for (idx, &(lbl, _, _)) in DOCK_SPECS.iter().enumerate() {
                let halo: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 56.0, 20.0));
                style_view(halo, [0.85, 0.85, 0.83, 0.0], 10.0, 0.0, [0.0; 4]);
                let _: () = msg1(dock_bg, c"addSubview:", halo);
                dock_halos.push(halo);

                let b: Id = msg1(msg0::<Id>(dock_btn_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 70.0, 90.0));
                let _: () = msg1(b, c"setBordered:", NO);
                let _: () = msg1(b, c"setButtonType:", 0usize);
                let _: () = msg1(b, c"setTarget:", ctrl);
                let _: () = msg1(b, c"setAction:", sel(c"onStudioDock:"));
                let _: () = msg1(b, c"setTag:", idx as isize);
                let _: () = msg1(b, c"setImagePosition:", 5usize);
                let _: () = msg1(b, c"setImageScaling:", 0usize);
                style_view(b, [1.0, 1.0, 1.0, 0.0], 12.0, 0.0, [0.0; 4]);
                let astr = make_attributed(lbl, 11.0, false, [0.22, 0.22, 0.22], 1);
                let _: () = msg1(b, c"setAttributedTitle:", astr);
                let _: () = msg0(astr, c"release");
                let _: () = msg1(dock_bg, c"addSubview:", b);
                dock_btns.push(b);
            }
            let load_progress_layer: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(load_progress_layer, c"setBackgroundColor:", cg_color(0.914, 0.710, 0.227, 1.0));
            let _: () = msg1(load_progress_layer, c"setCornerRadius:", 2.0f64);
            let _: () = msg1(load_progress_layer, c"setHidden:", YES);
            let d_root: Id = msg0(dock_bg, c"layer");
            let _: () = msg1(d_root, c"addSublayer:", load_progress_layer);

            let mut featured_btns = Vec::with_capacity(FEATURED_DOCK.len());
            for &(lbl, dock_idx) in &FEATURED_DOCK {
                let b: Id = msg1(msg0::<Id>(cls(c"NSButton"), c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 180.0, 62.0));
                let _: () = msg1(b, c"setBordered:", NO);
                let _: () = msg1(b, c"setButtonType:", 0usize);
                let _: () = msg1(b, c"setTarget:", ctrl);
                let _: () = msg1(b, c"setAction:", sel(c"onStudioDock:"));
                let _: () = msg1(b, c"setTag:", dock_idx as isize);
                let _: () = msg1(b, c"setImagePosition:", 2usize);
                let _: () = msg1(b, c"setImageScaling:", 3usize);
                style_view(b, [0.972, 0.972, 0.964, 1.0], 14.0, 1.0, [0.86, 0.86, 0.84, 1.0]);
                let astr = make_attributed(lbl, 12.5, true, [0.14, 0.14, 0.14], 0);
                let _: () = msg1(b, c"setAttributedTitle:", astr);
                let _: () = msg0(astr, c"release");
                let _: () = msg1(play_container, c"addSubview:", b);
                featured_btns.push(b);
            }
            let moves_toggle_btn = make_pill_btn(ctrl, c"onMovesToggle:", 0, "All moves", 11.0, true);
            paint_pill(moves_toggle_btn, "All moves", 11.0, true, false, 14.0);
            let _: () = msg1(play_container, c"addSubview:", moves_toggle_btn);

            // Transparent Metal overlay added last onto play_container so pet paws + #dot render on top of arena, meow.txt, and dock while passing all clicks through
            let play_metal_view: Id = msg1(msg0::<Id>(pass_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w, win_h - 66.0));
            let play_surface = metal.create_surface(play_metal_view, win_w, win_h - 66.0, backing);
            play_surface.set_opaque(false);
            let _: () = msg1(play_container, c"addSubview:", play_metal_view);

            // -------- Tab 2: Sprite Sheet Container --------
            let sheet_container: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 66.0, win_w, win_h - 66.0));
            let _: () = msg1(sheet_container, c"setHidden:", YES);
            let _: () = msg1(root_view, c"addSubview:", sheet_container);

            let turntable_stage: Id = msg1(msg0::<Id>(stage_cls, c"alloc"), c"initWithFrame:", CGRect::new(18.0, 12.0, 700.0, 520.0));
            style_view(turntable_stage, [0.955, 0.955, 0.945, 1.0], 18.0, 1.0, [0.84, 0.84, 0.82, 1.0]);
            let _: () = msg1(sheet_container, c"addSubview:", turntable_stage);

            let st_layer: Id = msg0(turntable_stage, c"layer");
            let turntable_disc_layer: Id = msg0(cls(c"CAShapeLayer"), c"layer");
            let _: () = msg1(turntable_disc_layer, c"setFillColor:", cg_color(0.895, 0.895, 0.875, 0.65));
            let _: () = msg1(turntable_disc_layer, c"setStrokeColor:", cg_color(0.81, 0.81, 0.78, 0.85));
            let _: () = msg1(turntable_disc_layer, c"setLineWidth:", 1.0f64);
            let _: () = msg1(st_layer, c"addSublayer:", turntable_disc_layer);

            let mut turntable_dir_dots = Vec::with_capacity(8);
            for _ in 0..8 {
                let d: Id = msg0(cls(c"CALayer"), c"layer");
                let _: () = msg1(d, c"setCornerRadius:", 4.0f64);
                let _: () = msg1(d, c"setBackgroundColor:", cg_color(0.75, 0.75, 0.72, 1.0));
                let _: () = msg1(st_layer, c"addSublayer:", d);
                turntable_dir_dots.push(d);
            }

            let turntable_metal_view: Id = msg1(msg0::<Id>(pass_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 700.0, 520.0));
            let turntable_surface = metal.create_surface(turntable_metal_view, 700.0, 520.0, backing);
            let _: () = msg1(turntable_stage, c"addSubview:", turntable_metal_view);

            let turntable_hint_lbl = make_label("Drag to turn · Double-click to reset", 11.0, false, [0.55, 0.55, 0.53], 1);
            let _: () = msg1(turntable_stage, c"addSubview:", turntable_hint_lbl);

            let inspector_card: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(734.0, 12.0, 344.0, 520.0));
            style_view(inspector_card, [0.965, 0.965, 0.953, 1.0], 18.0, 1.0, [0.84, 0.84, 0.82, 1.0]);
            let _: () = msg1(sheet_container, c"addSubview:", inspector_card);

            let mut clip_btns = Vec::with_capacity(ClipId::ALL.len());
            for (idx, clip) in ClipId::ALL.iter().enumerate() {
                let name = clip.sheet_label(appearance.animal());
                let b = make_pill_btn(ctrl, c"onSheetClip:", idx as isize, name, 11.0, false);
                let _: () = msg1(inspector_card, c"addSubview:", b);
                clip_btns.push(b);
            }

            let play_pause_btn = make_pill_btn(ctrl, c"onSheetPlayPause:", 0, "⏸ Pause", 12.0, true);
            let prev_btn = make_pill_btn(ctrl, c"onSheetStep:", -1, "‹", 13.0, true);
            let next_btn = make_pill_btn(ctrl, c"onSheetStep:", 1, "›", 13.0, true);
            let frame_lbl = make_label("Frame 1 of 32", 11.5, true, [0.22, 0.22, 0.22], 2);
            let scrubber: Id = msg1(msg0::<Id>(cls(c"NSSlider"), c"alloc"), c"initWithFrame:", CGRect::new(14.0, 240.0, 296.0, 22.0));
            let _: () = msg1(scrubber, c"setMinValue:", 0.0f64);
            let _: () = msg1(scrubber, c"setMaxValue:", 0.999f64);
            let _: () = msg1(scrubber, c"setContinuous:", YES);
            let _: () = msg1(scrubber, c"setTarget:", ctrl);
            let _: () = msg1(scrubber, c"setAction:", sel(c"onSheetScrubber:"));
            for v in [play_pause_btn, prev_btn, next_btn, frame_lbl, scrubber] {
                let _: () = msg1(inspector_card, c"addSubview:", v);
            }

            let mut speed_btns = Vec::with_capacity(SPEEDS.len());
            for (idx, &spd) in SPEEDS.iter().enumerate() {
                let txt = if (spd - 1.0).abs() < 0.01 { "1x".to_string() } else { format!("{spd}x") };
                let b = make_pill_btn(ctrl, c"onSheetSpeed:", idx as isize, &txt, 11.0, false);
                let _: () = msg1(inspector_card, c"addSubview:", b);
                speed_btns.push(b);
            }

            let mut compass_btns = Vec::with_capacity(9);
            for (idx, sym, _) in COMPASS_DIRS {
                let b = make_pill_btn(ctrl, c"onSheetDir:", idx, sym, 12.5, true);
                let _: () = msg1(inspector_card, c"addSubview:", b);
                compass_btns.push(b);
            }
            let bones_btn = make_pill_btn(ctrl, c"onSheetBones:", 0, "Show bones", 12.0, false);
            let _: () = msg1(inspector_card, c"addSubview:", bones_btn);

            let strip_card: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(18.0, 544.0, win_w - 36.0, 108.0));
            style_view(strip_card, [0.965, 0.965, 0.953, 1.0], 16.0, 1.0, [0.84, 0.84, 0.82, 1.0]);
            let _: () = msg1(sheet_container, c"addSubview:", strip_card);

            let strip_view: Id = msg1(msg0::<Id>(strip_cls, c"alloc"), c"initWithFrame:", CGRect::new(8.0, 6.0, win_w - 52.0, 96.0));
            let _: () = msg1(strip_card, c"addSubview:", strip_view);
            let strip_metal_view: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w - 52.0, 96.0));
            let strip_surface = metal.create_surface(strip_metal_view, win_w - 52.0, 96.0, backing);
            strip_surface.set_opaque(true);
            let _: () = msg1(strip_view, c"addSubview:", strip_metal_view);

            let strip_cursor_layer: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(strip_cursor_layer, c"setBackgroundColor:", cg_color(0.914, 0.710, 0.227, 0.14));
            let _: () = msg1(strip_cursor_layer, c"setBorderColor:", cg_color(0.914, 0.710, 0.227, 0.95));
            let _: () = msg1(strip_cursor_layer, c"setBorderWidth:", 2.0f64);
            let _: () = msg1(strip_cursor_layer, c"setCornerRadius:", 10.0f64);
            let sm_root: Id = msg0(strip_metal_view, c"layer");
            let _: () = msg1(sm_root, c"addSublayer:", strip_cursor_layer);

            let arena_w = (win_w - 392.0) as f32;
            let arena_h = (win_h - 66.0 - 154.0) as f32;
            let mut play_ctrl = PetController::new_pet(appearance, arena_w * 0.52, arena_h * 0.55, 1.25, false);
            play_ctrl.set_bounds(arena_w, arena_h);
            let mut play_yarn = YarnBall::new();
            play_yarn.set_bounds(76.0, arena_w - 30.0, 30.0, arena_h - 24.0, 1.25, true);
            play_yarn.x = arena_w * 0.34;
            play_yarn.z = (arena_h * 0.36) / SIN_E;

            // -------- Right "Choose your animal" Drawer --------
            let drawer_view: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(win_w - 384.0, 72.0, 372.0, win_h - 84.0));
            style_view(drawer_view, [0.975, 0.975, 0.968, 0.99], 18.0, 1.0, [0.84, 0.84, 0.82, 1.0]);
            let _: () = msg1(root_view, c"addSubview:", drawer_view);

            let drawer_title_lbl = make_label("Choose your animal", 15.0, true, [0.10, 0.10, 0.10], 0);
            let _: () = msg1(drawer_view, c"addSubview:", drawer_title_lbl);
            let drawer_close_btn = make_pill_btn(ctrl, c"onDrawerClose:", 0, "✕", 12.0, true);
            paint_pill(drawer_close_btn, "✕", 12.0, true, true, 13.0);
            let _: () = msg1(drawer_view, c"addSubview:", drawer_close_btn);

            let mut drawer_cat_btns = Vec::with_capacity(PetCategory::ALL.len());
            for (ci, &cat) in PetCategory::ALL.iter().enumerate() {
                let b = make_pill_btn(ctrl, c"onDrawerCat:", ci as isize, cat.label(), 11.0, true);
                let _: () = msg1(drawer_view, c"addSubview:", b);
                drawer_cat_btns.push(b);
            }

            let drawer_scroll: Id = msg1(msg0::<Id>(cls(c"NSScrollView"), c"alloc"), c"initWithFrame:", CGRect::new(10.0, 82.0, 352.0, 320.0));
            let _: () = msg1(drawer_scroll, c"setHasVerticalScroller:", YES);
            let _: () = msg1(drawer_scroll, c"setDrawsBackground:", NO);
            let _: () = msg1(drawer_scroll, c"setBorderType:", 0usize);
            let drawer_doc: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 352.0, 320.0));
            let _: () = msg1(drawer_scroll, c"setDocumentView:", drawer_doc);
            let _: () = msg1(drawer_view, c"addSubview:", drawer_scroll);

            let mut drawer_card_views = Vec::with_capacity(13);
            let mut drawer_card_imgs = Vec::with_capacity(13);
            let mut drawer_card_badges = Vec::with_capacity(13);
            let mut drawer_card_btns = Vec::with_capacity(13);
            for slot in 0..13 {
                let cv: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 108.0, 82.0));
                style_view(cv, [0.992, 0.992, 0.986, 1.0], 14.0, 1.0, [0.87, 0.87, 0.85, 1.0]);
                let iv: Id = msg1(msg0::<Id>(cls(c"NSImageView"), c"alloc"), c"initWithFrame:", CGRect::new(22.0, 4.0, 64.0, 50.0));
                let _: () = msg1(iv, c"setImageScaling:", 3usize);
                let _: () = msg1(cv, c"addSubview:", iv);
                let badge = make_pill_btn(ctrl, c"onDrawerCard:", slot as isize, "", 10.0, true);
                let _: () = msg1(cv, c"addSubview:", badge);
                let hit: Id = msg1(msg0::<Id>(cls(c"NSButton"), c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 108.0, 82.0));
                let _: () = msg1(hit, c"setBordered:", NO);
                let _: () = msg1(hit, c"setTransparent:", YES);
                let _: () = msg1(hit, c"setTarget:", ctrl);
                let _: () = msg1(hit, c"setAction:", sel(c"onDrawerCard:"));
                let _: () = msg1(hit, c"setTag:", slot as isize);
                let _: () = msg1(cv, c"addSubview:", hit);
                let _: () = msg1(drawer_doc, c"addSubview:", cv);
                drawer_card_views.push(cv);
                drawer_card_imgs.push(iv);
                drawer_card_badges.push(badge);
                drawer_card_btns.push(hit);
            }

            let drawer_custom_panel: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(10.0, 410.0, 352.0, 176.0));
            let _: () = msg1(drawer_view, c"addSubview:", drawer_custom_panel);
            let drawer_div_layer: Id = msg0(cls(c"CALayer"), c"layer");
            let _: () = msg1(drawer_div_layer, c"setBackgroundColor:", cg_color(0.86, 0.86, 0.84, 1.0));
            let cp_layer: Id = msg0(drawer_custom_panel, c"layer");
            let _: () = msg1(cp_layer, c"addSublayer:", drawer_div_layer);

            let shade_lbl = make_label("Shading", 12.0, true, [0.12, 0.12, 0.12], 0);
            let shade_sub_lbl = make_label("Soft light and shadow", 10.5, false, [0.46, 0.46, 0.44], 0);
            let shade_toggle_btn = make_pill_btn(ctrl, c"onDrawerShading:", 0, "On", 11.0, true);
            for v in [shade_lbl, shade_sub_lbl, shade_toggle_btn] {
                let _: () = msg1(drawer_custom_panel, c"addSubview:", v);
            }

            let mut rb_buf = vec![0u8; 36 * 36 * 4];
            draw_rainbow_dot_bgra(&mut rb_buf, 36, 18.0, 18.0, 14.0);
            let rainbow_img = nsimage_from_bgra(36, 36, &rb_buf, 22.0, 22.0);

            let make_swatch_circle = |action: &CStr, tag: isize| -> Id {
                let b: Id = msg1(msg0::<Id>(cls(c"NSButton"), c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 24.0, 24.0));
                let _: () = msg1(b, c"setBordered:", NO);
                let _: () = msg1(b, c"setButtonType:", 0usize);
                let _: () = msg1(b, c"setTitle:", ns_string(""));
                let _: () = msg1(b, c"setTarget:", ctrl);
                let _: () = msg1(b, c"setAction:", sel(action));
                let _: () = msg1(b, c"setTag:", tag);
                let _: () = msg1(drawer_custom_panel, c"addSubview:", b);
                b
            };
            let make_rainbow_circle = |action: &CStr| -> Id {
                let b = make_swatch_circle(action, -1);
                let _: () = msg1(b, c"setImagePosition:", 1usize);
                let _: () = msg1(b, c"setImageScaling:", 3usize);
                if !rainbow_img.is_null() {
                    let _: () = msg1(b, c"setImage:", rainbow_img);
                }
                b
            };
            let make_bar = || -> Id {
                let iv: Id = msg1(msg0::<Id>(picker_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 160.0, 20.0));
                let _: () = msg1(iv, c"setEditable:", NO);
                let _: () = msg1(iv, c"setImageScaling:", 1usize);
                let _: () = msg1(drawer_custom_panel, c"addSubview:", iv);
                iv
            };

            let coat_sec_lbl = make_label("Coat colours", 11.5, true, [0.16, 0.16, 0.16], 0);
            let _: () = msg1(drawer_custom_panel, c"addSubview:", coat_sec_lbl);
            let coat_swatch_btns: Vec<Id> = (0..8).map(|i| make_swatch_circle(c"onCoatSwatch:", i as isize)).collect();
            let coat_custom_btn = make_rainbow_circle(c"onCoatSwatch:");
            let coat_hue_view = make_bar();
            let coat_tone_view = make_bar();

            let eye_sec_lbl = make_label("Eye ring colours", 11.5, true, [0.16, 0.16, 0.16], 0);
            let _: () = msg1(drawer_custom_panel, c"addSubview:", eye_sec_lbl);
            let eye_swatch_btns: Vec<Id> = (0..EYE_PRESETS.len()).map(|i| make_swatch_circle(c"onEyeSwatch:", i as isize)).collect();
            let eye_custom_btn = make_rainbow_circle(c"onEyeSwatch:");
            let eye_hue_view = make_bar();
            let eye_tone_view = make_bar();

            // -------- Online-Only Mandatory Update Lock Overlay --------
            let lock_view: Id = msg1(msg0::<Id>(lock_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, win_w, win_h));
            style_view(lock_view, [0.08, 0.08, 0.10, 0.56], 0.0, 0.0, [0.0; 4]);
            let _: () = msg1(lock_view, c"setHidden:", YES);
            let lock_card: Id = msg1(msg0::<Id>(flipped_cls, c"alloc"), c"initWithFrame:", CGRect::new(0.0, 0.0, 440.0, 240.0));
            style_view(lock_card, [0.985, 0.985, 0.978, 1.0], 20.0, 1.0, [0.80, 0.80, 0.78, 1.0]);
            let _: () = msg1(lock_view, c"addSubview:", lock_card);
            let lock_icon_iv: Id = msg1(msg0::<Id>(cls(c"NSImageView"), c"alloc"), c"initWithFrame:", CGRect::new(192.0, 16.0, 56.0, 56.0));
            let _: () = msg1(lock_icon_iv, c"setImageScaling:", 3usize);
            let lock_title_lbl = make_label("Update Required", 18.0, true, [0.08, 0.08, 0.08], 1);
            let lock_body_lbl = make_label("A new version of Pet cursor is ready.", 12.5, false, [0.28, 0.28, 0.28], 1);
            let lock_install_btn = make_pill_btn(ctrl, c"onStudioUpdateClick:", 0, "Install Update & Restart", 13.0, true);
            paint_amber_pill(lock_install_btn, "Install Update & Restart", 13.0, true, true, 16.0);
            let lock_coffee_btn = make_pill_btn(ctrl, c"onStudioCoffeeClick:", 0, " Buy me a coffee", 11.5, true);
            if !cup_img.is_null() {
                let _: () = msg1(lock_coffee_btn, c"setImage:", cup_img);
                let _: () = msg1(lock_coffee_btn, c"setImagePosition:", 2usize);
            }
            paint_coffee_pill(lock_coffee_btn, " Buy me a coffee", 11.5, 16.0);
            for v in [lock_icon_iv, lock_title_lbl, lock_body_lbl, lock_install_btn, lock_coffee_btn] {
                let _: () = msg1(lock_card, c"addSubview:", v);
            }
            let _: () = msg1(root_view, c"addSubview:", lock_view);

            let (ch, ct) = rgb_to_hue_tone(appearance.coat_rgb());
            let (eh, et) = rgb_to_hue_tone(appearance.eye_rgb());
            let strip_frames = vec![GpuFrame::default(); 16];

            let mut st = Box::new(Self {
                window,
                visible: true,
                pointer_inside: false,
                tab: StudioTab::Play,
                _root_view: root_view,
                header_view,
                logo_iv,
                title_lbl,
                tab_play_btn,
                tab_sheet_btn,
                animals_btn,
                scroll_unlock_btn,
                desktop_mode_btn,
                replace_btn,
                coffee_btn,
                update_btn,
                sound_btn,
                drawer_open: true,
                drawer_cat: appearance.species.category(),
                coat_custom_open: appearance.custom_coat_rgb.is_some(),
                eye_custom_open: appearance.custom_eye_rgb.is_some(),
                coat_hue: ch,
                coat_tone: ct,
                eye_hue: eh,
                eye_tone: et,
                drawer_view,
                drawer_title_lbl,
                drawer_close_btn,
                drawer_cat_btns,
                drawer_scroll,
                drawer_doc,
                drawer_card_views,
                drawer_card_imgs,
                drawer_card_badges,
                drawer_card_btns,
                drawer_custom_panel,
                drawer_div_layer,
                shade_lbl,
                shade_sub_lbl,
                shade_toggle_btn,
                coat_sec_lbl,
                coat_swatch_btns,
                coat_custom_btn,
                coat_hue_view,
                coat_tone_view,
                eye_sec_lbl,
                eye_swatch_btns,
                eye_custom_btn,
                eye_hue_view,
                eye_tone_view,
                lock_view,
                lock_card,
                lock_icon_iv,
                lock_title_lbl,
                lock_body_lbl,
                lock_install_btn,
                lock_coffee_btn,
                was_lock_shown: false,
                play_container,
                play_arena_view,
                play_metal_view,
                play_surface,
                vol_view,
                vol_fill_layer,
                vol_knob_layer,
                vol_icon_iv,
                vol_dragging: false,
                vol_hover: false,
                meow_card_view,
                meow_badge,
                meow_name_lbl,
                meow_copy_view,
                meow_copy_badge,
                meow_modal_view,
                meow_modal_title,
                meow_modal_body,
                _meow_modal_close,
                meow_menu,
                restore_meow_btn,
                dock_bg,
                dock_halos,
                dock_btns,
                featured_btns,
                moves_toggle_btn,
                all_moves_open: false,
                dock_hover_idx: None,
                dock_anim_prev: None,
                dock_anim_phase: 0.0,
                dock_anim_accum: 0.0,
                dock_live_img: NIL,
                load_progress_layer,
                play_ctrl,
                play_yarn,
                play_yarn_held: false,
                play_pointer: (arena_w * 0.52, arena_h * 0.55),
                play_dot: (arena_w * 0.52, arena_h * 0.55),
                play_inside: false,
                play_hover_arena: false,
                play_btn_pressed: false,
                play_input_ms: 0.0,
                empty_cursor,
                cocoa_cursor_hidden: false,
                draw_play_dot: false,
                play_ripple: None,
                play_prev_pos: None,
                play_state: PetState::Idle,
                play_away: 0.0,
                meow_card: MeowCardState {
                    x: meow_x,
                    y: meow_y,
                    dragging: false,
                    drag_grabbed: false,
                    drag_start_ms: 0.0,
                    drag_is_copy: false,
                    selected: false,
                    drag_off_x: 0.0,
                    drag_off_y: 0.0,
                    moved_px: 0.0,
                    trashed: false,
                    renamed_purr: false,
                    duplicated: false,
                    ctrl_down: false,
                    copy_x: meow_x,
                    copy_y: meow_y + 92.0,
                    open_modal: 0,
                },
                play_demo: PlayDemo {
                    active_btn: None,
                    timer: 0.0,
                    mode: 0,
                },
                last_occ_ms: -1e9,
                last_occ_res: true,
                sheet_container,
                turntable_stage,
                turntable_metal_view,
                turntable_surface,
                turntable_hint_lbl,
                turntable_disc_layer,
                turntable_dir_dots,
                inspector_card,
                clip_btns,
                play_pause_btn,
                prev_btn,
                next_btn,
                frame_lbl,
                scrubber,
                speed_btns,
                compass_btns,
                bones_btn,
                strip_card,
                strip_view,
                strip_metal_view,
                strip_surface,
                strip_cursor_layer,
                sheet_clip: ClipId::Idle,
                sheet_phase: 0.0,
                sheet_playing: true,
                sheet_speed: 1.0,
                sheet_dir_idx: 6,
                sheet_base_yaw: -0.7854,
                sheet_orbit_yaw: 0.0,
                sheet_dragging: false,
                sheet_last_x: 0.0,
                sheet_show_bones: false,
                last_scrub_frame: -1,
                turntable_dirty: true,
                last_play_sig: 0,
                cached_strip_key: None,
                win_w,
                win_h,
                backing,
                appearance,
                volume: 0.5,
                sound_on: true,
                listen_ok: false,
                pending_cmd: StudioCommand::None,
                cached_thumb_app: None,
                cached_grid_shading: None,
                gpu_frame: Box::new(GpuFrame::default()),
                strip_frames,
                species_imgs: Vec::new(),
                dock_imgs: Vec::new(),
                _cup_img: cup_img,
                _rainbow_img: rainbow_img,
            });

            STUDIO_PTR = &mut *st;
            st.rebuild_species_thumbnails(metal);
            st.rebuild_dock_icons(metal, appearance);
            st.refresh_drawer_ui();
            st.refresh_vol_ui();
            st.layout(win_w, win_h);
            st.refresh_tab_buttons();
            st.refresh_sheet_controls();
            st.show_and_focus();
            st
        }
    }

    pub fn tab(&self) -> StudioTab {
        self.tab
    }

    pub fn wants_play_dot(&self) -> bool {
        self.visible
            && self.tab == StudioTab::Play
            && self.play_inside
            && self.meow_card.open_modal == 0
            && !is_update_locked()
    }

    pub fn set_play_cursor_hidden(&mut self, hide_arrow: bool, draw_soft_dot: bool) {
        self.draw_play_dot = draw_soft_dot;
        unsafe {
            if hide_arrow {
                if !self.cocoa_cursor_hidden {
                    self.cocoa_cursor_hidden = true;
                    let _: () = msg1(self.window, c"invalidateCursorRectsForView:", self.play_container);
                    if !self.empty_cursor.is_null() {
                        let _: () = msg0(self.empty_cursor, c"set");
                    }
                }
            } else if self.cocoa_cursor_hidden {
                self.cocoa_cursor_hidden = false;
                let _: () = msg1(self.window, c"invalidateCursorRectsForView:", self.play_container);
                let arrow: Id = msg0(cls(c"NSCursor"), c"arrowCursor");
                if !arrow.is_null() {
                    let _: () = msg0(arrow, c"set");
                }
            }
        }
    }

    fn refresh_meow_selection(&self) {
        unsafe {
            let sel_main = self.meow_card.selected && !self.meow_card.drag_is_copy;
            let sel_copy = self.meow_card.selected && self.meow_card.drag_is_copy;
            if sel_main {
                style_view(self.meow_badge, [0.90, 0.94, 0.99, 1.0], 7.0, 1.5, [0.22, 0.50, 0.94, 1.0]);
            } else {
                style_view(self.meow_badge, [0.985, 0.985, 0.975, 1.0], 7.0, 1.0, [0.80, 0.80, 0.78, 1.0]);
            }
            if sel_copy {
                style_view(self.meow_copy_badge, [0.90, 0.94, 0.99, 1.0], 7.0, 1.5, [0.22, 0.50, 0.94, 1.0]);
            } else {
                style_view(self.meow_copy_badge, [0.985, 0.985, 0.975, 1.0], 7.0, 1.0, [0.80, 0.80, 0.78, 1.0]);
            }
        }
    }

    pub fn sync_pointer_from_screen(&mut self, gx_cocoa: f64, gy_cocoa: f64, now_ms: f64) {
        if !self.visible || self.tab != StudioTab::Play || self.meow_card.open_modal != 0 {
            return;
        }
        unsafe {
            let win_pt: CGPoint = msg1(self.window, c"convertPointFromScreen:", CGPoint { x: gx_cocoa, y: gy_cocoa });
            let f_conv: unsafe extern "C" fn(Id, crate::macos::objc::Sel, CGPoint, Id) -> CGPoint =
                std::mem::transmute(crate::macos::objc::objc_msgSend as *const c_void);
            let pc = f_conv(self.play_container, sel(c"convertPoint:fromView:"), win_pt, NIL);
            let pr: CGRect = msg0(self.play_container, c"bounds");
            if pc.x >= 0.0 && pc.x <= pr.size.width && pc.y >= 0.0 && pc.y <= pr.size.height {
                self.play_dot = (pc.x as f32, pc.y as f32);
            }
            let ap = f_conv(self.play_arena_view, sel(c"convertPoint:fromView:"), win_pt, NIL);
            let ar: CGRect = msg0(self.play_arena_view, c"bounds");
            if ap.x >= 0.0 && ap.x <= ar.size.width && ap.y >= 0.0 && ap.y <= ar.size.height {
                let ax = ap.x as f32;
                let ay = ap.y as f32;
                if (ax - self.play_pointer.0).abs() > 0.4 || (ay - self.play_pointer.1).abs() > 0.4 {
                    self.play_pointer = (ax, ay);
                    self.play_dot = (ax, ay);
                    self.play_input_ms = now_ms;
                    if self.play_demo.mode != 1 {
                        self.play_ctrl.pointer_move(ax, ay, now_ms);
                    }
                }
            }
            let dp = f_conv(self.dock_bg, sel(c"convertPoint:fromView:"), win_pt, NIL);
            let dr: CGRect = msg0(self.dock_bg, c"bounds");
            let mut next_hover = None;
            if dp.x >= 0.0 && dp.x <= dr.size.width && dp.y >= 0.0 && dp.y <= dr.size.height {
                for (i, &b) in self.dock_btns.iter().enumerate() {
                    let bf: CGRect = msg0(b, c"frame");
                    if dp.x >= bf.origin.x
                        && dp.x <= bf.origin.x + bf.size.width
                        && dp.y >= bf.origin.y
                        && dp.y <= bf.origin.y + bf.size.height
                    {
                        next_hover = Some(i);
                        break;
                    }
                }
                let clamp_y = (ar.size.height as f32 - 6.0).max(20.0);
                let clamp_x = (dp.x as f32).clamp(24.0, (ar.size.width as f32 - 24.0).max(24.0));
                if (clamp_x - self.play_pointer.0).abs() > 0.5 && self.play_demo.mode != 1 {
                    self.play_pointer = (clamp_x, clamp_y);
                    self.play_input_ms = now_ms;
                    self.play_ctrl.pointer_move(clamp_x, clamp_y, now_ms);
                }
            }
            if next_hover != self.dock_hover_idx {
                self.dock_hover_idx = next_hover;
                self.refresh_dock_highlight();
            }
        }
    }

    pub fn is_on_screen(&self) -> bool {
        if !self.visible {
            return false;
        }
        unsafe {
            let is_vis: i8 = msg0(self.window, c"isVisible");
            let is_mini: i8 = msg0(self.window, c"isMiniaturized");
            let occ: usize = msg0(self.window, c"occlusionState");
            is_vis != 0 && is_mini == 0 && (occ & 2) != 0
        }
    }

    pub fn desired_hz(&self) -> f64 {
        if !self.is_on_screen() {
            return 8.0;
        }
        match self.tab {
            StudioTab::SpriteSheet => {
                if self.sheet_playing || self.turntable_dirty { 60.0 } else { 10.0 }
            }
            StudioTab::Play => {
                let yarn_moving = self.play_yarn_held || self.play_yarn.vx.hypot(self.play_yarn.vz) > 4.0 || self.play_yarn.y > 0.5;
                let dock_anim = self.dock_hover_idx.is_some() || self.play_demo.active_btn.is_some();
                let recent_in = unsafe { (CACurrentMediaTime() * 1000.0 - self.play_input_ms) < 500.0 };
                if self.play_demo.mode != 0
                    || dock_anim
                    || recent_in
                    || yarn_moving
                    || self.meow_card.dragging
                    || self.play_ripple.is_some()
                    || self.play_away > 1.0
                {
                    60.0
                } else {
                    match self.play_state {
                        PetState::Sleep => 10.0,
                        PetState::Idle | PetState::Sit => 20.0,
                        _ => 60.0,
                    }
                }
            }
        }
    }

    pub fn on_scroll(&mut self, dx: f32, dy: f32, now_ms: f64) {
        if !self.visible {
            return;
        }
        match self.tab {
            StudioTab::Play => {
                if self.vol_hover {
                    self.volume = (self.volume - dy * 0.002).clamp(0.0, 1.0);
                    self.sound_on = self.volume > 0.01;
                    self.refresh_vol_ui();
                    self.pending_cmd = StudioCommand::SetVolume(self.volume);
                } else {
                    self.play_ctrl.scroll(dx, dy, now_ms);
                }
            }
            StudioTab::SpriteSheet => {
                self.sheet_orbit_yaw = (self.sheet_orbit_yaw + dx * 0.006 - dy * 0.006).rem_euclid(std::f32::consts::TAU);
                self.turntable_dirty = true;
            }
        }
    }

    pub fn show_and_focus(&mut self) {
        self.visible = true;
        unsafe {
            let _: () = msg1(self.window, c"makeKeyAndOrderFront:", NIL);
            let app: Id = msg0(cls(c"NSApplication"), c"sharedApplication");
            let _: () = msg1(app, c"activateIgnoringOtherApps:", YES);
        }
    }

    pub fn is_cursor_inside(&mut self, gx_cocoa: f64, gy_cocoa: f64, prim_h: f64) -> bool {
        if !self.is_on_screen() {
            self.pointer_inside = false;
            self.play_inside = false;
            return false;
        }
        unsafe {
            let wf: CGRect = msg0(self.window, c"frame");
            let in_rect = gx_cocoa >= wf.origin.x
                && gx_cocoa <= wf.origin.x + wf.size.width
                && gy_cocoa >= wf.origin.y
                && gy_cocoa <= wf.origin.y + wf.size.height;
            if !in_rect {
                self.pointer_inside = false;
                self.play_inside = false;
                self.last_occ_ms = -1e9;
                return false;
            }

            let now_ms = CACurrentMediaTime() * 1000.0;
            let mut unoccluded = self.last_occ_res;
            if (now_ms - self.last_occ_ms).abs() >= 110.0 {
                self.last_occ_ms = now_ms;
                unoccluded = true;
                let win_num: isize = msg0(self.window, c"windowNumber");
                let my_pid = std::process::id() as i64;
                let gx_cg = gx_cocoa;
                let gy_cg = prim_h - gy_cocoa;
                let arr = CGWindowListCopyWindowInfo(1 | 16, 0);
                if !arr.is_null() {
                    let count = CFArrayGetCount(arr);
                    let mut found_self = false;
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
                        let bounds_ref = CFDictionaryGetValue(dict, kCGWindowBounds);
                        if bounds_ref.is_null() {
                            continue;
                        }
                        let mut b = CGRect::default();
                        if CGRectMakeWithDictionaryRepresentation(bounds_ref, &mut b) == 0 {
                            continue;
                        }
                        if gx_cg < b.origin.x
                            || gx_cg > b.origin.x + b.size.width
                            || gy_cg < b.origin.y
                            || gy_cg > b.origin.y + b.size.height
                        {
                            continue;
                        }
                        let pid_ref = CFDictionaryGetValue(dict, kCGWindowOwnerPID);
                        let mut pid = 0i64;
                        if !pid_ref.is_null() {
                            let _ = CFNumberGetValue(pid_ref, 4, &mut pid as *mut i64 as *mut c_void);
                        }
                        if pid == my_pid {
                            let num_ref = CFDictionaryGetValue(dict, kCGWindowNumber);
                            let mut num = 0i64;
                            if !num_ref.is_null() {
                                let _ = CFNumberGetValue(num_ref, 4, &mut num as *mut i64 as *mut c_void);
                            }
                            if num == win_num as i64 {
                                found_self = true;
                                break;
                            }
                            continue;
                        } else if pid > 0 {
                            // Skip system chrome layers (1..=25) such as Dock's full-screen layer-20 container,
                            // Menubar (24), and Notch overlays (25) so they don't falsely mark Studio occluded.
                            let layer_ref = CFDictionaryGetValue(dict, kCGWindowLayer);
                            let mut w_layer = 0i64;
                            if !layer_ref.is_null() {
                                let _ = CFNumberGetValue(layer_ref, 4, &mut w_layer as *mut i64 as *mut c_void);
                            }
                            if w_layer == 0 || w_layer > 25 {
                                unoccluded = false;
                                break;
                            }
                        }
                    }
                    CFRelease(arr);
                    if !found_self {
                        unoccluded = false;
                    }
                }
                self.last_occ_res = unoccluded;
            }

            self.pointer_inside = unoccluded;
            let cv: Id = msg0(self.window, c"contentView");
            let cf: CGRect = msg0(cv, c"bounds");
            let top_in_win = (wf.origin.y + cf.size.height) - gy_cocoa;
            let x_in_win = gx_cocoa - wf.origin.x;
            self.play_inside = unoccluded
                && self.tab == StudioTab::Play
                && top_in_win >= 66.0
                && !is_update_locked()
                && x_in_win < self.left_stage_w();
            unoccluded
        }
    }

    #[inline]
    fn left_stage_w(&self) -> f64 {
        if self.drawer_open {
            (self.win_w - 392.0).max(460.0)
        } else {
            self.win_w
        }
    }

    pub fn demo_configure_v2(
        &mut self,
        coat_custom: bool,
        eye_custom: bool,
        all_moves: bool,
    ) {
        self.coat_custom_open = coat_custom;
        self.eye_custom_open = eye_custom;
        self.all_moves_open = all_moves;
        let (w, h) = (self.win_w, self.win_h);
        self.layout(w, h);
        self.refresh_drawer_ui();
    }

    pub fn trigger_volume_key(&mut self, loud: f32) {
        self.play_ctrl.meow(loud);
        self.play_demo.active_btn = Some(7);
        self.play_demo.mode = 0;
        self.play_demo.timer = 1.1;
        self.refresh_dock_highlight();
    }

    fn open_meow_modal(&mut self, kind: u8) {
        self.meow_card.open_modal = kind;
        unsafe {
            let name = if self.meow_card.renamed_purr { "purr.txt" } else { "meow.txt" };
            let cw = (self.win_w - 320.0) * 0.5;
            let ch = (self.win_h - 360.0) * 0.5;
            let _: () = msg1(self.meow_modal_view, c"setFrame:", CGRect::new(cw, ch, 320.0, 190.0));
            if kind == 1 {
                set_label_text(self.meow_modal_title, name, 13.0, true, [0.09, 0.09, 0.09], 0);
                set_label_text(
                    self.meow_modal_body,
                    "meow.\nmeow meow meow...\npurr ~ (pet cursor note)",
                    12.5,
                    false,
                    [0.20, 0.20, 0.20],
                    0,
                );
            } else {
                set_label_text(self.meow_modal_title, &format!("{name} Info"), 13.0, true, [0.09, 0.09, 0.09], 0);
                set_label_text(
                    self.meow_modal_body,
                    "Kind: Plain Text Document\nSize: 34 bytes on disk\nWhere: ~/Play/Desktop\nCreated: Today",
                    11.5,
                    false,
                    [0.25, 0.25, 0.25],
                    0,
                );
            }
            let _: () = msg1(self.meow_modal_view, c"setHidden:", NO);
            let _: () = msg1(self.window, c"invalidateCursorRectsForView:", self.play_container);
        }
    }

    fn refresh_vol_ui(&self) {
        unsafe {
            ca_transaction_begin_no_actions();
            let v = if self.sound_on { self.volume.clamp(0.0, 1.0) } else { 0.0 };
            let track_h = 170.0;
            let fill_h = (track_h * v as f64).max(3.0);
            let knob_y = 16.0 + track_h * (1.0 - v as f64) - 7.0;
            let _: () = msg1(self.vol_fill_layer, c"setFrame:", CGRect::new(17.5, 186.0 - fill_h, 5.0, fill_h));
            let _: () = msg1(self.vol_knob_layer, c"setFrame:", CGRect::new(13.0, knob_y, 14.0, 14.0));
            let sym_name = if !self.sound_on || v <= 0.01 {
                "speaker.slash.fill"
            } else if v < 0.45 {
                "speaker.wave.1.fill"
            } else {
                "speaker.wave.2.fill"
            };
            let sym: Id = msg2(
                cls(c"NSImage"),
                c"imageWithSystemSymbolName:accessibilityDescription:",
                ns_string(sym_name),
                ns_string("Volume"),
            );
            if !sym.is_null() {
                let _: () = msg1(sym, c"setTemplate:", YES);
                let _: () = msg1(self.vol_icon_iv, c"setImage:", sym);
            }
            ca_transaction_commit();
        }
    }

    pub fn sync_header_state(
        &mut self,
        metal: &MetalContext,
        appearance: PetAppearance,
        paused: bool,
        cursor_replace: bool,
        sound: bool,
        volume: f32,
        listen_ok: bool,
    ) {
        if self.appearance != appearance {
            self.appearance = appearance;
            self.drawer_cat = appearance.species.category();
            let (ch, ct) = rgb_to_hue_tone(appearance.coat_rgb());
            let (eh, et) = rgb_to_hue_tone(appearance.eye_rgb());
            self.coat_hue = ch;
            self.coat_tone = ct;
            self.eye_hue = eh;
            self.eye_tone = et;
            self.play_ctrl.set_appearance(appearance);
            self.turntable_dirty = true;
            self.cached_strip_key = None;
            self.rebuild_species_thumbnails(metal);
            self.rebuild_dock_icons(metal, appearance);
            let (w, h) = (self.win_w, self.win_h);
            self.refresh_drawer_grid(w, h);
            self.refresh_drawer_ui();
            self.refresh_sheet_controls();
        }
        if (self.volume - volume).abs() > 0.01 || self.sound_on != sound {
            self.volume = volume;
            self.sound_on = sound;
            self.refresh_vol_ui();
        }
        self.listen_ok = listen_ok;
        unsafe {
            paint_amber_pill(
                self.animals_btn,
                &format!(" {}", self.appearance.species.short_label()),
                11.0,
                true,
                self.drawer_open,
                16.0,
            );
            let d_txt = if paused { "Desktop: Off" } else { "Desktop: On" };
            paint_amber_pill(self.desktop_mode_btn, d_txt, 11.5, true, !paused, 16.0);
            let r_txt = if cursor_replace { "Pointer: Dot" } else { "Pointer: Arrow" };
            paint_amber_pill(self.replace_btn, r_txt, 11.5, false, cursor_replace, 16.0);
            let _: () = msg1(self.scroll_unlock_btn, c"setHidden:", if listen_ok { YES } else { NO });
            if !listen_ok {
                paint_amber_pill(self.scroll_unlock_btn, "Unlock Scroll", 11.0, true, true, 16.0);
            }
            paint_coffee_pill(self.coffee_btn, " Buy me a coffee", 11.0, 16.0);
            match current_state() {
                UpdateState::Available { version, .. } => {
                    paint_amber_pill(self.update_btn, &format!("v{version}!"), 11.0, true, true, 16.0);
                }
                UpdateState::Checking => {
                    paint_amber_pill(self.update_btn, "Check...", 11.0, false, false, 16.0);
                }
                UpdateState::Downloading { .. } => {
                    paint_amber_pill(self.update_btn, "Getting...", 11.0, true, true, 16.0);
                }
                UpdateState::Installing { .. } => {
                    paint_amber_pill(self.update_btn, "Restart...", 11.0, true, true, 16.0);
                }
                UpdateState::UpToDate(_) => {
                    paint_amber_pill(self.update_btn, &format!("v{APP_VERSION}"), 11.0, false, false, 16.0);
                }
                UpdateState::Idle | UpdateState::Failed(_) => {
                    paint_amber_pill(self.update_btn, "Update", 11.0, false, false, 16.0);
                }
            }
            let sound_sym = if sound { "speaker.wave.2.fill" } else { "speaker.slash.fill" };
            let sym: Id = msg2(
                cls(c"NSImage"),
                c"imageWithSystemSymbolName:accessibilityDescription:",
                ns_string(sound_sym),
                ns_string("Sound"),
            );
            if !sym.is_null() {
                let _: () = msg1(sym, c"setTemplate:", YES);
                let _: () = msg1(self.sound_btn, c"setImage:", sym);
                let _: () = msg1(self.sound_btn, c"setImagePosition:", 1usize);
                paint_pill(self.sound_btn, "", 12.0, false, false, 16.0);
            } else {
                paint_pill(self.sound_btn, if sound { "On" } else { "Mute" }, 11.5, false, false, 16.0);
            }
        }
        self.refresh_lock_overlay();
    }

    fn refresh_lock_overlay(&mut self) {
        let locked = is_update_locked();
        unsafe {
            let _: () = msg1(self.lock_view, c"setHidden:", if locked { NO } else { YES });
            if !locked {
                return;
            }
            let (title, body, btn_lbl) = match current_state() {
                UpdateState::Available { version, .. } => (
                    "Update Required",
                    format!(
                        "Pet cursor v{version} is ready (current: v{APP_VERSION}).\nUpdate inside the app to continue using Pet cursor."
                    ),
                    format!("Install v{version} & Restart"),
                ),
                UpdateState::Downloading { version } => (
                    "Downloading Update...",
                    format!("Downloading Pet cursor v{version}. Please keep the app open."),
                    format!("Downloading v{version}..."),
                ),
                UpdateState::Installing { version } => (
                    "Installing Update...",
                    format!("Installing Pet cursor v{version} and relaunching automatically..."),
                    "Restarting...".to_string(),
                ),
                _ => (
                    "Update Required",
                    "A required update is available.".to_string(),
                    "Install Update".to_string(),
                ),
            };
            set_label_text(self.lock_title_lbl, title, 18.0, true, [0.08, 0.08, 0.08], 1);
            set_label_text(self.lock_body_lbl, &body, 12.5, false, [0.28, 0.28, 0.28], 1);
            paint_amber_pill(self.lock_install_btn, &btn_lbl, 13.0, true, true, 16.0);
        }
    }

    fn refresh_drawer_ui(&mut self) {
        unsafe {
            let _: () = msg1(self.drawer_view, c"setHidden:", if self.drawer_open { NO } else { YES });
            paint_amber_pill(
                self.animals_btn,
                &format!(" {}", self.appearance.species.short_label()),
                11.0,
                true,
                self.drawer_open,
                16.0,
            );
            for (ci, &cat) in PetCategory::ALL.iter().enumerate() {
                let active = cat == self.drawer_cat;
                let bg = if active { [0.12, 0.12, 0.13, 1.0] } else { [0.93, 0.93, 0.915, 1.0] };
                let fg = if active { [0.99, 0.99, 0.98] } else { [0.24, 0.24, 0.24] };
                let bd = if active { [0.10, 0.10, 0.11, 1.0] } else { [0.85, 0.85, 0.83, 1.0] };
                style_view(self.drawer_cat_btns[ci], bg, 13.0, 1.0, bd);
                let astr = make_attributed(cat.label(), 10.5, true, fg, 1);
                let _: () = msg1(self.drawer_cat_btns[ci], c"setAttributedTitle:", astr);
                let _: () = msg0(astr, c"release");
            }
            let list = self.drawer_cat.species();
            for (slot, &sp) in list.iter().enumerate() {
                let selected = sp == self.appearance.species;
                let card_bg = if selected { [0.995, 0.988, 0.955, 1.0] } else { [0.992, 0.992, 0.986, 1.0] };
                let card_bd = if selected { [0.914, 0.710, 0.227, 1.0] } else { [0.86, 0.86, 0.84, 1.0] };
                style_view(self.drawer_card_views[slot], card_bg, 14.0, if selected { 2.0 } else { 1.0 }, card_bd);
                paint_amber_pill(self.drawer_card_badges[slot], sp.label(), 9.5, true, selected, 9.0);
                if let Some(&img) = self.species_imgs.get(sp as usize) {
                    if !img.is_null() {
                        let _: () = msg1(self.drawer_card_imgs[slot], c"setImage:", img);
                    }
                }
            }
            paint_amber_pill(
                self.shade_toggle_btn,
                if self.appearance.shading { "On" } else { "Off" },
                11.0,
                true,
                self.appearance.shading,
                13.0,
            );
            let presets = self.appearance.species.coat_presets();
            for (i, &btn) in self.coat_swatch_btns.iter().enumerate() {
                if let Some(p) = presets.get(i) {
                    let _: () = msg1(btn, c"setHidden:", NO);
                    let r = ((p.hex >> 16) & 0xFF) as f64 / 255.0;
                    let g = ((p.hex >> 8) & 0xFF) as f64 / 255.0;
                    let b = (p.hex & 0xFF) as f64 / 255.0;
                    let sel = self.appearance.custom_coat_rgb.is_none() && self.appearance.coat_preset as usize == i;
                    let bd = if sel { [0.12, 0.12, 0.12, 1.0] } else { [0.78, 0.78, 0.76, 1.0] };
                    style_view(btn, [r, g, b, 1.0], 11.0, if sel { 2.4 } else { 1.0 }, bd);
                } else {
                    let _: () = msg1(btn, c"setHidden:", YES);
                }
            }
            let c_cust = self.appearance.custom_coat_rgb.is_some() || self.coat_custom_open;
            style_view(
                self.coat_custom_btn,
                [0.97, 0.97, 0.96, 1.0],
                11.0,
                if c_cust { 2.4 } else { 1.0 },
                if c_cust { [0.12, 0.12, 0.12, 1.0] } else { [0.78, 0.78, 0.76, 1.0] },
            );

            for (i, preset) in EYE_PRESETS.iter().enumerate() {
                let hex = preset.hex.unwrap_or_else(|| self.appearance.species.default_eye_hex());
                let r = ((hex >> 16) & 0xFF) as f64 / 255.0;
                let g = ((hex >> 8) & 0xFF) as f64 / 255.0;
                let b = (hex & 0xFF) as f64 / 255.0;
                let sel = self.appearance.custom_eye_rgb.is_none() && self.appearance.eye_preset as usize == i;
                let bd = if sel { [0.12, 0.12, 0.12, 1.0] } else { [0.78, 0.78, 0.76, 1.0] };
                style_view(self.eye_swatch_btns[i], [r, g, b, 1.0], 11.0, if sel { 2.4 } else { 1.0 }, bd);
            }
            let e_cust = self.appearance.custom_eye_rgb.is_some() || self.eye_custom_open;
            style_view(
                self.eye_custom_btn,
                [0.97, 0.97, 0.96, 1.0],
                11.0,
                if e_cust { 2.4 } else { 1.0 },
                if e_cust { [0.12, 0.12, 0.12, 1.0] } else { [0.78, 0.78, 0.76, 1.0] },
            );

            let _: () = msg1(self.coat_hue_view, c"setHidden:", if self.coat_custom_open { NO } else { YES });
            let _: () = msg1(self.coat_tone_view, c"setHidden:", if self.coat_custom_open { NO } else { YES });
            let _: () = msg1(self.eye_hue_view, c"setHidden:", if self.eye_custom_open { NO } else { YES });
            let _: () = msg1(self.eye_tone_view, c"setHidden:", if self.eye_custom_open { NO } else { YES });

            if self.coat_custom_open {
                let mut hbuf = vec![0u8; 256 * 22 * 4];
                draw_hue_bar_bgra(&mut hbuf, 256, 6.0, 5.0, 244.0, 12.0, self.coat_hue);
                let himg = nsimage_from_bgra(256, 22, &hbuf, 256.0, 22.0);
                if !himg.is_null() {
                    let _: () = msg1(self.coat_hue_view, c"setImage:", himg);
                    let _: () = msg0(himg, c"release");
                }
                let mut tbuf = vec![0u8; 256 * 22 * 4];
                draw_tone_bar_bgra(&mut tbuf, 256, 6.0, 5.0, 244.0, 12.0, self.coat_hue, self.coat_tone);
                let timg = nsimage_from_bgra(256, 22, &tbuf, 256.0, 22.0);
                if !timg.is_null() {
                    let _: () = msg1(self.coat_tone_view, c"setImage:", timg);
                    let _: () = msg0(timg, c"release");
                }
            }
            if self.eye_custom_open {
                let mut hbuf = vec![0u8; 256 * 22 * 4];
                draw_hue_bar_bgra(&mut hbuf, 256, 6.0, 5.0, 244.0, 12.0, self.eye_hue);
                let himg = nsimage_from_bgra(256, 22, &hbuf, 256.0, 22.0);
                if !himg.is_null() {
                    let _: () = msg1(self.eye_hue_view, c"setImage:", himg);
                    let _: () = msg0(himg, c"release");
                }
                let mut tbuf = vec![0u8; 256 * 22 * 4];
                draw_tone_bar_bgra(&mut tbuf, 256, 6.0, 5.0, 244.0, 12.0, self.eye_hue, self.eye_tone);
                let timg = nsimage_from_bgra(256, 22, &tbuf, 256.0, 22.0);
                if !timg.is_null() {
                    let _: () = msg1(self.eye_tone_view, c"setImage:", timg);
                    let _: () = msg0(timg, c"release");
                }
            }
        }
    }

    fn refresh_drawer_grid(&self, _w: f64, _h: f64) {
        unsafe {
            let sr: CGRect = msg0(self.drawer_scroll, c"bounds");
            let sw = (sr.size.width - 16.0).max(240.0);
            let cw = ((sw - 18.0) / 3.0).max(74.0);
            let list = self.drawer_cat.species();
            let rows = (list.len() + 2) / 3;
            let doc_h = ((rows as f64) * 88.0 + 8.0).max(sr.size.height);
            let _: () = msg1(self.drawer_doc, c"setFrame:", CGRect::new(0.0, 0.0, sw, doc_h));
            for slot in 0..13 {
                let cv = self.drawer_card_views[slot];
                if slot < list.len() {
                    let col = (slot % 3) as f64;
                    let row = (slot / 3) as f64;
                    let cx = 4.0 + col * (cw + 5.0);
                    let cy = 4.0 + row * 88.0;
                    let _: () = msg1(cv, c"setHidden:", NO);
                    let _: () = msg1(cv, c"setFrame:", CGRect::new(cx, cy, cw, 82.0));
                    let _: () = msg1(self.drawer_card_imgs[slot], c"setFrame:", CGRect::new((cw - 62.0) * 0.5, 4.0, 62.0, 52.0));
                    let _: () = msg1(self.drawer_card_badges[slot], c"setFrame:", CGRect::new(6.0, 58.0, cw - 12.0, 18.0));
                    let _: () = msg1(self.drawer_card_btns[slot], c"setFrame:", CGRect::new(0.0, 0.0, cw, 82.0));
                } else {
                    let _: () = msg1(cv, c"setHidden:", YES);
                }
            }
        }
    }

    pub fn set_tab(&mut self, tab: StudioTab) {
        self.tab = tab;
        self.turntable_dirty = true;
        self.last_play_sig = 0;
        unsafe {
            let _: () = msg1(self.play_container, c"setHidden:", if tab == StudioTab::Play { NO } else { YES });
            let _: () = msg1(self.sheet_container, c"setHidden:", if tab == StudioTab::SpriteSheet { NO } else { YES });
            let _: () = msg1(self.window, c"invalidateCursorRectsForView:", self.play_container);
        }
        self.refresh_tab_buttons();
    }

    pub fn set_sheet_preview(&mut self, clip: ClipId, bones: bool, orbit_yaw: f32) {
        self.sheet_clip = clip;
        self.sheet_show_bones = bones;
        self.sheet_orbit_yaw = orbit_yaw;
        self.sheet_playing = true;
        self.turntable_dirty = true;
        self.refresh_sheet_controls();
    }

    fn refresh_tab_buttons(&mut self) {
        unsafe {
            paint_pill(self.tab_play_btn, "Play", 13.0, true, self.tab == StudioTab::Play, 16.0);
            paint_pill(self.tab_sheet_btn, "Sprite sheet", 13.0, true, self.tab == StudioTab::SpriteSheet, 16.0);
        }
    }

    fn refresh_sheet_controls(&mut self) {
        let meta = self.sheet_clip.meta();
        let n_frames = meta.frames.max(1);
        let animal = self.appearance.animal();
        unsafe {
            for (i, &clip) in ClipId::ALL.iter().enumerate() {
                let name = clip.sheet_label(animal);
                paint_amber_pill(self.clip_btns[i], name, 11.0, clip == self.sheet_clip, clip == self.sheet_clip, 9.0);
            }
            paint_amber_pill(
                self.play_pause_btn,
                if self.sheet_playing { "⏸ Pause" } else { "▶ Play" },
                11.5,
                true,
                self.sheet_playing,
                10.0,
            );
            paint_pill(self.prev_btn, "‹", 13.0, true, false, 9.0);
            paint_pill(self.next_btn, "›", 13.0, true, false, 9.0);
            paint_amber_pill(self.bones_btn, "Show bones", 11.5, self.sheet_show_bones, self.sheet_show_bones, 10.0);
            for (i, &spd) in SPEEDS.iter().enumerate() {
                let txt = if (spd - 1.0).abs() < 0.01 { "1x".to_string() } else { format!("{spd}x") };
                paint_amber_pill(self.speed_btns[i], &txt, 11.0, true, (self.sheet_speed - spd).abs() < 0.05, 9.0);
            }
            for (i, &(_, sym, _)) in COMPASS_DIRS.iter().enumerate() {
                paint_amber_pill(self.compass_btns[i], sym, 12.0, true, self.sheet_dir_idx == i, 8.0);
            }
            let frame_num = ((self.sheet_phase * n_frames as f32).floor() as usize).min(n_frames - 1) + 1;
            set_label_text(self.frame_lbl, &format!("Frame {frame_num} of {n_frames}"), 11.5, true, [0.22, 0.22, 0.22], 2);
            let _: () = msg1(self.scrubber, c"setDoubleValue:", self.sheet_phase as f64);

            // Highlight active azimuth dot on turntable disc
            let total_yaw = (self.sheet_base_yaw + self.sheet_orbit_yaw).rem_euclid(std::f32::consts::TAU);
            let nearest_dot = ((total_yaw / std::f32::consts::TAU) * 8.0).round() as usize % 8;
            for (i, &dot) in self.turntable_dir_dots.iter().enumerate() {
                let col = if i == nearest_dot {
                    cg_color(0.914, 0.710, 0.227, 1.0)
                } else {
                    cg_color(0.75, 0.75, 0.72, 1.0)
                };
                let _: () = msg1(dot, c"setBackgroundColor:", col);
            }
        }
    }

    pub fn trigger_dock_action(&mut self, idx: usize) {
        self.play_demo.active_btn = Some(idx);
        self.play_demo.timer = 0.0;
        self.play_demo.mode = 0;
        self.play_ctrl.set_loading(false);
        let r: CGRect = unsafe { msg0(self.play_arena_view, c"bounds") };
        let aw = r.size.width as f32;
        let ah = r.size.height as f32;
        let now_ms = unsafe { CACurrentMediaTime() } * 1000.0;
        match idx {
            0 => {
                self.play_demo.mode = 1;
                self.play_demo.timer = 2.4;
            }
            1 => self.play_ctrl.press(SwatSide::Left, aw * 0.52, ah * 0.55, now_ms),
            2 => self.play_ctrl.press(SwatSide::Right, aw * 0.52, ah * 0.55, now_ms),
            3 => self.play_ctrl.press(SwatSide::Both, aw * 0.52, ah * 0.55, now_ms),
            4 => {
                self.play_demo.mode = 2;
                self.play_demo.timer = 2.4;
                self.play_yarn.push(460.0, 140.0, 190.0);
                self.play_ctrl.pointer_move(self.play_yarn.x, self.play_yarn.z * SIN_E, now_ms);
            }
            5 => {
                self.play_ctrl.set_loading(true);
                self.play_demo.mode = 3;
                self.play_demo.timer = 3.0;
            }
            6 => self.play_ctrl.scroll(0.0, -90.0, now_ms),
            7 => self.play_ctrl.meow(1.0),
            8 => self.play_ctrl.trigger(ClipId::Purr360),
            9 => self.play_ctrl.trigger(ClipId::SpinFall),
            10 => self.play_ctrl.trigger(ClipId::LieDown),
            _ => {}
        }
        self.refresh_dock_highlight();
    }

    fn refresh_dock_highlight(&self) {
        unsafe {
            ca_transaction_begin_no_actions();
            for (i, &(lbl, _, _)) in DOCK_SPECS.iter().enumerate() {
                let active = self.play_demo.active_btn == Some(i);
                let hover = self.dock_hover_idx == Some(i);
                let halo_bg = if active {
                    [0.914, 0.710, 0.227, 0.92]
                } else if hover {
                    [0.84, 0.84, 0.81, 0.88]
                } else {
                    [0.85, 0.85, 0.83, 0.0]
                };
                style_view(self.dock_halos[i], halo_bg, 9.0, 0.0, [0.0; 4]);
                let astr = make_attributed(lbl, 11.0, active || hover, [0.16, 0.16, 0.16], 1);
                let _: () = msg1(self.dock_btns[i], c"setAttributedTitle:", astr);
                let _: () = msg0(astr, c"release");
            }
            for (fi, &(flbl, dock_idx)) in FEATURED_DOCK.iter().enumerate() {
                let active = self.play_demo.active_btn == Some(dock_idx);
                let bg = if active { [0.995, 0.955, 0.820, 1.0] } else { [0.972, 0.972, 0.964, 1.0] };
                let bd = if active { [0.914, 0.710, 0.227, 1.0] } else { [0.86, 0.86, 0.84, 1.0] };
                style_view(self.featured_btns[fi], bg, 14.0, if active { 2.0 } else { 1.0 }, bd);
                let astr = make_attributed(flbl, 12.5, true, [0.14, 0.14, 0.14], 0);
                let _: () = msg1(self.featured_btns[fi], c"setAttributedTitle:", astr);
                let _: () = msg0(astr, c"release");
            }
            if self.play_demo.mode == 3 && self.play_demo.timer > 0.0 {
                let bframe: CGRect = msg0(self.dock_btns[5], c"frame");
                let frac = (1.0 - (self.play_demo.timer / 3.0)).clamp(0.0, 1.0) as f64;
                let _: () = msg1(self.load_progress_layer, c"setHidden:", NO);
                let _: () = msg1(
                    self.load_progress_layer,
                    c"setFrame:",
                    CGRect::new(bframe.origin.x + 12.0, bframe.origin.y + bframe.size.height - 4.0, (bframe.size.width - 24.0) * frac, 3.0),
                );
            } else {
                let _: () = msg1(self.load_progress_layer, c"setHidden:", YES);
            }
            ca_transaction_commit();
        }
    }

    fn rebuild_species_thumbnails(&mut self, metal: &MetalContext) {
        if self.cached_grid_shading == Some(self.appearance.shading) && !self.species_imgs.is_empty() {
            return;
        }
        self.cached_grid_shading = Some(self.appearance.shading);
        unsafe {
            for old in self.species_imgs.drain(..) {
                let _: () = msg0(old, c"release");
            }
            let mut f = Box::new(GpuFrame::default());
            for &sp in &SpeciesId::ALL {
                let app = PetAppearance::from_species(sp).with_shading(self.appearance.shading);
                let mut pose = eval_clip(app.animal(), ClipId::Sit, 0.1, -0.58);
                pose.root.yaw += -0.58;
                pack_appearance_frame_opts(&mut f, app, &pose, 0.78, 84.0, 72.0, 42.0, 56.0, None, false);
                let bgra = metal.render_pet_offscreen_bgra(&f, 84, 72);
                let img = nsimage_from_bgra(84, 72, &bgra, 48.0, 42.0);
                self.species_imgs.push(img);
            }
        }
    }

    unsafe fn render_dock_btn_img(
        metal: &MetalContext,
        frame: &mut GpuFrame,
        appearance: PetAppearance,
        clip: ClipId,
        phase: f32,
        yu: Option<(&crate::yarn::GpuYarnUniforms, [f32; 4])>,
    ) -> Id {
        let mut pose = eval_clip(appearance.animal(), clip, phase, -0.78);
        pose.root.yaw += -0.78;
        if clip == ClipId::Meow {
            pose.fx.loud = 1.0;
            pose.fx.boil = 1.0;
        }
        let ay = if clip == ClipId::Meow { 68.0 } else { 64.0 };
        pack_appearance_frame_opts(frame, appearance, &pose, 0.56, 96.0, 84.0, 50.0, ay, None, false);
        let yarns: &[(&crate::yarn::GpuYarnUniforms, [f32; 4])] = if let Some(ref pair) = yu {
            std::slice::from_ref(pair)
        } else {
            &[]
        };
        let bgra = metal.render_offscreen_scene_bgra(
            128,
            112,
            96.0,
            84.0,
            [0.0, 0.0, 0.0, 0.0],
            yarns,
            &[(frame, [0.0, 0.0, 96.0, 84.0])],
            None,
        );
        nsimage_from_bgra(128, 112, &bgra, 48.0, 42.0)
    }

    fn rebuild_dock_icons(&mut self, metal: &MetalContext, appearance: PetAppearance) {
        if self.cached_thumb_app == Some(appearance) {
            return;
        }
        self.cached_thumb_app = Some(appearance);
        unsafe {
            if !self.dock_live_img.is_null() {
                let _: () = msg0(self.dock_live_img, c"release");
                self.dock_live_img = NIL;
                self.dock_anim_prev = None;
            }
            for old in self.dock_imgs.drain(..) {
                let _: () = msg0(old, c"release");
            }
            let mut frame = Box::new(GpuFrame::default());
            let mut yarn = YarnBall::new();
            yarn.set_bounds(0.0, 96.0, 0.0, 84.0, 0.72, true);
            yarn.x = 24.0;
            yarn.z = 54.0 / SIN_E;
            let yu = yarn.pack_uniforms(96.0, 84.0, 0.0, 0.0);

            let mut badge_pose = eval_clip(appearance.animal(), ClipId::Sit, 0.1, -0.62);
            badge_pose.root.yaw += -0.62;
            pack_appearance_frame_opts(&mut frame, appearance, &badge_pose, 0.68, 64.0, 64.0, 32.0, 48.0, None, false);
            let h_bgra = metal.render_pet_offscreen_bgra(&frame, 64, 64);
            let h_img = nsimage_from_bgra(64, 64, &h_bgra, 28.0, 28.0);
            if !h_img.is_null() {
                let _: () = msg1(self.logo_iv, c"setImage:", h_img);
                let _: () = msg1(self.animals_btn, c"setImage:", h_img);
                let _: () = msg1(self.lock_icon_iv, c"setImage:", h_img);
                self.dock_imgs.push(h_img);
            }

            for (i, &(_, clip, phase)) in DOCK_SPECS.iter().enumerate() {
                let y_pair = if i == 4 { Some((&yu, [0.0, 0.0, 96.0, 84.0])) } else { None };
                let img = Self::render_dock_btn_img(metal, &mut frame, appearance, clip, phase, y_pair);
                if !img.is_null() {
                    let _: () = msg1(self.dock_btns[i], c"setImage:", img);
                    for (fi, &(_, fd_idx)) in FEATURED_DOCK.iter().enumerate() {
                        if fd_idx == i {
                            let _: () = msg1(self.featured_btns[fi], c"setImage:", img);
                        }
                    }
                    self.dock_imgs.push(img);
                }
            }
        }
    }

    pub fn layout(&mut self, w: f64, h: f64) {
        self.win_w = w;
        self.win_h = h;
        self.turntable_dirty = true;
        self.last_play_sig = 0;
        unsafe {
            let _: () = msg1(self.header_view, c"setFrame:", CGRect::new(0.0, 0.0, w, 66.0));
            let _: () = msg1(self.title_lbl, c"setFrame:", CGRect::new(54.0, 21.0, 98.0, 24.0));
            let _: () = msg1(self.tab_play_btn, c"setFrame:", CGRect::new(156.0, 17.0, 60.0, 32.0));
            let _: () = msg1(self.tab_sheet_btn, c"setFrame:", CGRect::new(222.0, 17.0, 98.0, 32.0));

            let right = w - 16.0;
            let _: () = msg1(self.sound_btn, c"setFrame:", CGRect::new(right - 36.0, 17.0, 36.0, 32.0));
            let _: () = msg1(self.update_btn, c"setFrame:", CGRect::new(right - 106.0, 17.0, 64.0, 32.0));
            let _: () = msg1(self.coffee_btn, c"setFrame:", CGRect::new(right - 254.0, 17.0, 142.0, 32.0));
            let _: () = msg1(self.replace_btn, c"setFrame:", CGRect::new(right - 364.0, 17.0, 104.0, 32.0));
            let _: () = msg1(self.desktop_mode_btn, c"setFrame:", CGRect::new(right - 468.0, 17.0, 98.0, 32.0));
            let _: () = msg1(self.animals_btn, c"setFrame:", CGRect::new(right - 582.0, 17.0, 108.0, 32.0));
            let _: () = msg1(self.scroll_unlock_btn, c"setFrame:", CGRect::new(right - 676.0, 17.0, 88.0, 32.0));

            // Right Drawer Layout
            let lw = self.left_stage_w();
            if self.drawer_open {
                let dw = (w - lw - 16.0).max(340.0);
                let dh = (h - 80.0).max(400.0);
                let _: () = msg1(self.drawer_view, c"setFrame:", CGRect::new(lw + 4.0, 72.0, dw, dh));
                let _: () = msg1(self.drawer_title_lbl, c"setFrame:", CGRect::new(14.0, 14.0, dw - 54.0, 22.0));
                let _: () = msg1(self.drawer_close_btn, c"setFrame:", CGRect::new(dw - 38.0, 11.0, 26.0, 26.0));

                let mut cx = 12.0;
                let cat_w = (dw - 24.0 - 16.0) / 5.0;
                for &b in &self.drawer_cat_btns {
                    let _: () = msg1(b, c"setFrame:", CGRect::new(cx, 44.0, cat_w, 26.0));
                    cx += cat_w + 4.0;
                }

                let custom_h = 152.0
                    + if self.coat_custom_open { 48.0 } else { 0.0 }
                    + if self.eye_custom_open { 48.0 } else { 0.0 };
                let grid_h = (dh - 84.0 - custom_h).max(120.0);
                let _: () = msg1(self.drawer_scroll, c"setFrame:", CGRect::new(10.0, 78.0, dw - 20.0, grid_h));
                self.refresh_drawer_grid(w, h);

                let cy0 = 80.0 + grid_h;
                let pw = dw - 20.0;
                let _: () = msg1(self.drawer_custom_panel, c"setFrame:", CGRect::new(10.0, cy0, pw, custom_h));
                let _: () = msg1(self.drawer_div_layer, c"setFrame:", CGRect::new(0.0, 0.0, pw, 1.0));
                let _: () = msg1(self.shade_lbl, c"setFrame:", CGRect::new(4.0, 8.0, 120.0, 16.0));
                let _: () = msg1(self.shade_sub_lbl, c"setFrame:", CGRect::new(4.0, 24.0, pw - 74.0, 14.0));
                let _: () = msg1(self.shade_toggle_btn, c"setFrame:", CGRect::new(pw - 60.0, 10.0, 56.0, 26.0));

                let mut yy = 46.0;
                let _: () = msg1(self.coat_sec_lbl, c"setFrame:", CGRect::new(4.0, yy, pw - 8.0, 16.0));
                yy += 20.0;
                let mut sx = 4.0;
                let n_cp = self.appearance.species.coat_presets().len().min(self.coat_swatch_btns.len());
                for i in 0..n_cp {
                    let _: () = msg1(self.coat_swatch_btns[i], c"setFrame:", CGRect::new(sx, yy, 22.0, 22.0));
                    sx += 28.0;
                }
                let _: () = msg1(self.coat_custom_btn, c"setFrame:", CGRect::new(sx, yy, 22.0, 22.0));
                yy += 28.0;
                if self.coat_custom_open {
                    let _: () = msg1(self.coat_hue_view, c"setFrame:", CGRect::new(4.0, yy, pw - 8.0, 18.0));
                    let _: () = msg1(self.coat_tone_view, c"setFrame:", CGRect::new(4.0, yy + 22.0, pw - 8.0, 18.0));
                    yy += 48.0;
                }

                let _: () = msg1(self.eye_sec_lbl, c"setFrame:", CGRect::new(4.0, yy, pw - 8.0, 16.0));
                yy += 20.0;
                let mut ex = 4.0;
                for &b in &self.eye_swatch_btns {
                    let _: () = msg1(b, c"setFrame:", CGRect::new(ex, yy, 22.0, 22.0));
                    ex += 28.0;
                }
                let _: () = msg1(self.eye_custom_btn, c"setFrame:", CGRect::new(ex, yy, 22.0, 22.0));
                yy += 28.0;
                if self.eye_custom_open {
                    let _: () = msg1(self.eye_hue_view, c"setFrame:", CGRect::new(4.0, yy, pw - 8.0, 18.0));
                    let _: () = msg1(self.eye_tone_view, c"setFrame:", CGRect::new(4.0, yy + 22.0, pw - 8.0, 18.0));
                }
            }

            // Play Tab
            let ch = (h - 66.0).max(200.0);
            let _: () = msg1(self.play_container, c"setFrame:", CGRect::new(0.0, 66.0, lw, ch));
            let dock_reserve = if self.all_moves_open { 114.0 } else { 154.0 };
            let arena_h = (ch - dock_reserve).max(120.0);
            let _: () = msg1(self.play_arena_view, c"setFrame:", CGRect::new(0.0, 0.0, lw, arena_h));
            let _: () = msg1(self.play_metal_view, c"setFrame:", CGRect::new(0.0, 0.0, lw, ch));
            self.play_surface.resize(lw, ch, self.backing);
            self.play_ctrl.set_bounds(lw as f32, arena_h as f32);
            self.play_yarn.set_bounds(76.0, (lw as f32 - 26.0).max(120.0), 26.0, (arena_h as f32 - 24.0).max(80.0), 1.25, false);

            let vy = ((arena_h - 230.0) * 0.45).max(18.0);
            let _: () = msg1(self.vol_view, c"setFrame:", CGRect::new(22.0, vy, 40.0, 230.0));

            self.meow_card.x = self.meow_card.x.clamp(74.0, (lw as f32 - 84.0).max(74.0));
            self.meow_card.y = self.meow_card.y.clamp(16.0, (arena_h as f32 - 96.0).max(16.0));
            let _: () = msg1(
                self.meow_card_view,
                c"setFrame:",
                CGRect::new(self.meow_card.x as f64, self.meow_card.y as f64, 72.0, 82.0),
            );
            let _: () = msg1(self.restore_meow_btn, c"setFrame:", CGRect::new((lw - 148.0).max(80.0), 20.0, 128.0, 28.0));

            if self.all_moves_open {
                let _: () = msg1(self.dock_bg, c"setHidden:", NO);
                for &fb in &self.featured_btns {
                    let _: () = msg1(fb, c"setHidden:", YES);
                }
                let dock_w = (lw - 108.0).max(380.0);
                let _: () = msg1(self.dock_bg, c"setFrame:", CGRect::new(10.0, ch - 108.0, dock_w, 98.0));
                let cell_w = (dock_w / 11.0).max(34.0);
                for (i, &b) in self.dock_btns.iter().enumerate() {
                    let bx = i as f64 * cell_w;
                    let _: () = msg1(b, c"setFrame:", CGRect::new(bx, 4.0, cell_w - 2.0, 90.0));
                    let _: () = msg1(self.dock_halos[i], c"setFrame:", CGRect::new(bx + (cell_w - 48.0) * 0.5, 32.0, 46.0, 16.0));
                }
                paint_pill(self.moves_toggle_btn, "Less", 11.0, true, false, 14.0);
                let _: () = msg1(self.moves_toggle_btn, c"setFrame:", CGRect::new(lw - 92.0, ch - 44.0, 78.0, 28.0));
            } else {
                let _: () = msg1(self.dock_bg, c"setHidden:", YES);
                let grid_w = (lw - 120.0).min(460.0).max(280.0);
                let gx = (lw - grid_w) * 0.5;
                let gy = ch - 146.0;
                let cw = (grid_w - 16.0) * 0.5;
                for (fi, &fb) in self.featured_btns.iter().enumerate() {
                    let _: () = msg1(fb, c"setHidden:", NO);
                    let col = (fi % 2) as f64;
                    let row = (fi / 2) as f64;
                    let _: () = msg1(fb, c"setFrame:", CGRect::new(gx + col * (cw + 16.0), gy + row * 68.0, cw, 60.0));
                }
                paint_pill(self.moves_toggle_btn, "All moves", 11.0, true, false, 14.0);
                let _: () = msg1(self.moves_toggle_btn, c"setFrame:", CGRect::new((lw - 102.0).max(gx + grid_w + 8.0), ch - 44.0, 88.0, 28.0));
            }

            // Sprite Sheet Tab (resizes cleanly alongside right drawer)
            let _: () = msg1(self.sheet_container, c"setFrame:", CGRect::new(0.0, 66.0, lw, ch));
            let insp_w = if self.drawer_open { 290.0 } else { 344.0 };
            let stage_w = (lw - insp_w - 44.0).max(240.0);
            let top_h = (ch - 134.0).max(260.0);
            let _: () = msg1(self.turntable_stage, c"setFrame:", CGRect::new(16.0, 10.0, stage_w, top_h));
            let tm_w = stage_w.min(420.0);
            let tm_h = top_h.min(390.0);
            let tm_x = (stage_w - tm_w) * 0.5;
            let tm_y = ((top_h - tm_h) * 0.5 - 8.0).max(0.0);
            let _: () = msg1(self.turntable_metal_view, c"setFrame:", CGRect::new(tm_x, tm_y, tm_w, tm_h));
            self.turntable_surface.resize(tm_w, tm_h, self.backing);
            let _: () = msg1(self.turntable_hint_lbl, c"setFrame:", CGRect::new(14.0, top_h - 28.0, stage_w - 28.0, 18.0));

            let disc_rx = (stage_w * 0.24).min(130.0);
            let disc_ry = disc_rx * 0.38;
            let disc_cx = stage_w * 0.5;
            let disc_cy = tm_y + tm_h * 0.68;
            let _: () = msg1(
                self.turntable_disc_layer,
                c"setFrame:",
                CGRect::new(0.0, 0.0, stage_w, top_h),
            );
            let path = CGPathCreateWithEllipseInRect(
                CGRect::new(disc_cx - disc_rx, disc_cy - disc_ry, disc_rx * 2.0, disc_ry * 2.0),
                null_mut(),
            );
            let _: () = msg1(self.turntable_disc_layer, c"setPath:", path);
            CGPathRelease(path);
            for (i, &dot) in self.turntable_dir_dots.iter().enumerate() {
                let ang = (i as f64 / 8.0) * std::f64::consts::TAU;
                let dx = disc_cx + ang.sin() * (disc_rx + 14.0) - 4.0;
                let dy = disc_cy + ang.cos() * (disc_ry + 10.0) - 4.0;
                let _: () = msg1(dot, c"setFrame:", CGRect::new(dx, dy, 8.0, 8.0));
            }

            let _: () = msg1(self.inspector_card, c"setFrame:", CGRect::new(stage_w + 28.0, 10.0, insp_w, top_h));
            let col_w = (insp_w - 40.0) / 3.0;
            for (i, &b) in self.clip_btns.iter().enumerate() {
                let col = (i % 3) as f64;
                let row = (i / 3) as f64;
                let _: () = msg1(b, c"setFrame:", CGRect::new(14.0 + col * (col_w + 5.0), 14.0 + row * 33.0, col_w, 28.0));
            }
            let y_ctrl = 14.0 + 6.0 * 33.0 + 6.0;
            let _: () = msg1(self.play_pause_btn, c"setFrame:", CGRect::new(14.0, y_ctrl, 82.0, 30.0));
            let _: () = msg1(self.prev_btn, c"setFrame:", CGRect::new(100.0, y_ctrl, 30.0, 30.0));
            let _: () = msg1(self.next_btn, c"setFrame:", CGRect::new(134.0, y_ctrl, 30.0, 30.0));
            let _: () = msg1(self.frame_lbl, c"setFrame:", CGRect::new(168.0, y_ctrl + 6.0, insp_w - 180.0, 18.0));
            let _: () = msg1(self.scrubber, c"setFrame:", CGRect::new(14.0, y_ctrl + 36.0, insp_w - 28.0, 22.0));

            let spd_w = (insp_w - 46.0) / 4.0;
            for (i, &b) in self.speed_btns.iter().enumerate() {
                let _: () = msg1(b, c"setFrame:", CGRect::new(14.0 + i as f64 * (spd_w + 6.0), y_ctrl + 66.0, spd_w, 27.0));
            }

            let c_y = y_ctrl + 104.0;
            for (i, &b) in self.compass_btns.iter().enumerate() {
                let col = (i % 3) as f64;
                let row = (i / 3) as f64;
                let _: () = msg1(b, c"setFrame:", CGRect::new(14.0 + col * 38.0, c_y + row * 34.0, 34.0, 29.0));
            }
            let _: () = msg1(self.bones_btn, c"setFrame:", CGRect::new(138.0, c_y + 34.0, insp_w - 152.0, 32.0));

            let strip_y = ch - 114.0;
            let _: () = msg1(self.strip_card, c"setFrame:", CGRect::new(16.0, strip_y, lw - 32.0, 102.0));
            let _: () = msg1(self.strip_view, c"setFrame:", CGRect::new(8.0, 6.0, lw - 48.0, 90.0));
            let _: () = msg1(self.strip_metal_view, c"setFrame:", CGRect::new(0.0, 0.0, lw - 48.0, 90.0));
            self.strip_surface.resize(lw - 48.0, 90.0, self.backing);

            // Mandatory Update Lock Modal Overlay
            let _: () = msg1(self.lock_view, c"setFrame:", CGRect::new(0.0, 0.0, w, h));
            let mw = 440.0;
            let mh = 240.0;
            let _: () = msg1(self.lock_card, c"setFrame:", CGRect::new((w - mw) * 0.5, (h - mh) * 0.5, mw, mh));
            let _: () = msg1(self.lock_icon_iv, c"setFrame:", CGRect::new((mw - 56.0) * 0.5, 16.0, 56.0, 56.0));
            let _: () = msg1(self.lock_title_lbl, c"setFrame:", CGRect::new(20.0, 76.0, mw - 40.0, 26.0));
            let _: () = msg1(self.lock_body_lbl, c"setFrame:", CGRect::new(24.0, 106.0, mw - 48.0, 44.0));
            let _: () = msg1(self.lock_install_btn, c"setFrame:", CGRect::new(28.0, mh - 58.0, 224.0, 38.0));
            let _: () = msg1(self.lock_coffee_btn, c"setFrame:", CGRect::new(264.0, mh - 58.0, 148.0, 38.0));
        }
    }

    pub fn tick(&mut self, dt: f32, now_ms: f64, metal: &MetalContext, audio: &mut AudioEngine, active_audio: bool) {
        if !self.is_on_screen() {
            return;
        }
        let locked = is_update_locked();
        if locked != self.was_lock_shown || locked {
            self.was_lock_shown = locked;
            self.refresh_lock_overlay();
        }
        if locked {
            return;
        }
        match self.tab {
            StudioTab::Play => {
                if self.meow_card.dragging
                    && !self.meow_card.drag_grabbed
                    && (now_ms - self.meow_card.drag_start_ms) >= 180.0
                {
                    self.meow_card.drag_grabbed = true;
                    self.play_ctrl.pointer_move(self.play_pointer.0, self.play_pointer.1, now_ms);
                    self.play_ctrl.grab(16.0, 0.0, None);
                }
                if self.play_demo.timer > 0.0 {
                    self.play_demo.timer -= dt;
                    let aw = self.play_surface.width_pt as f32;
                    let ah = self.play_surface.height_pt as f32;
                    if self.play_demo.mode == 1 {
                        let a = (2.4 - self.play_demo.timer) * 2.8;
                        let px = aw * 0.5 + a.cos() * (aw * 0.24);
                        let py = ah * 0.5 + (a * 2.0).sin() * (ah * 0.16);
                        self.play_pointer = (px, py);
                        self.play_ctrl.pointer_move(px, py, now_ms);
                    } else if self.play_demo.mode == 3 {
                        self.refresh_dock_highlight();
                    }
                    if self.play_demo.timer <= 0.0 {
                        if self.play_demo.mode == 3 {
                            self.play_ctrl.set_loading(false);
                        }
                        self.play_demo.mode = 0;
                        self.play_demo.active_btn = None;
                        self.refresh_dock_highlight();
                    }
                }

                let out = self.play_ctrl.update(dt, Some(now_ms));
                self.play_state = out.state;
                self.play_away = out.away;
                if active_audio {
                    if let Some((prev, next)) = out.state_change {
                        audio.on_state_change(prev, next, now_ms);
                    }
                    if let Some(loud) = out.meow_event {
                        audio.play_meow(loud, now_ms);
                    }
                }
                if let Some(hit) = out.hit {
                    if active_audio {
                        audio.play_paw(hit.side);
                    }
                    self.play_ripple = Some((
                        (hit.x - out.x) / out.scale,
                        (hit.y - out.y) / out.scale,
                        0.0,
                        if hit.side == SwatSide::Both { 1.4 } else { 1.0 },
                    ));
                    let dx = self.play_yarn.x - hit.x;
                    let dz = self.play_yarn.z - hit.y / SIN_E;
                    let dist = dx.hypot(dz);
                    if dist <= self.play_yarn.r + 28.0 * out.scale {
                        let b = out.pose.root.yaw;
                        let ix = b.sin() + dx * 0.1;
                        let iz = b.cos() + dz * 0.1;
                        let il = ix.hypot(iz).max(1.0);
                        self.play_yarn.vx *= 0.2;
                        self.play_yarn.vz *= 0.2;
                        self.play_yarn.push(ix / il * 820.0, iz / il * 820.0, 210.0);
                    }
                }
                if active_audio {
                    audio.update_loops(out.state, now_ms);
                }

                if self.play_yarn_held {
                    let g = out.grip.map_or(0.0, |gr| gr.g);
                    let hx = out.hotspot_x;
                    let hy = out.hotspot_y + self.play_yarn.r * COS_E;
                    let gx = out.grip.map_or(0.0, |gr| gr.x + out.pose.root.yaw.sin() * self.play_yarn.r * 0.85);
                    let gy = out.grip.map_or(0.0, |gr| gr.y + out.pose.root.yaw.cos() * self.play_yarn.r * 0.85 * SIN_E);
                    self.play_yarn.carry(
                        self.play_yarn.x + ((hx + (gx - hx) * g) - self.play_yarn.x) * 0.55,
                        self.play_yarn.z + ((hy + (gy - hy) * g) / SIN_E - self.play_yarn.z) * 0.55,
                        dt,
                    );
                    self.play_prev_pos = None;
                } else {
                    let yaw = out.pose.root.yaw;
                    let cp = out.y / SIN_E;
                    let tx = out.x + yaw.sin() * 6.0 * out.scale;
                    let tz = cp + yaw.cos() * 6.0 * out.scale;
                    let (cvx, cvz) = self
                        .play_prev_pos
                        .map_or((0.0, 0.0), |(px, pz)| ((out.x - px) / dt, (cp - pz) / dt));
                    self.play_prev_pos = Some((out.x, cp));
                    if self.play_yarn.y <= self.play_yarn.r * 1.5 {
                        let dx = self.play_yarn.x - tx;
                        let dz = self.play_yarn.z - tz;
                        let dist = dx.hypot(dz).max(1.0);
                        let min_d = 13.0 * out.scale + self.play_yarn.r;
                        if dist < min_d {
                            let ex = dx / dist;
                            let ez = dz / dist;
                            let rel = (cvx - self.play_yarn.vx) * ex + (cvz - self.play_yarn.vz) * ez;
                            self.play_yarn.x += ex * (min_d - dist);
                            self.play_yarn.z += ez * (min_d - dist);
                            if rel > 0.0 {
                                self.play_yarn.push(ex * rel * 1.12, ez * rel * 1.12, if rel > 500.0 { 90.0 } else { 0.0 });
                            }
                        }
                    }
                }
                self.play_yarn.step(dt, self.play_yarn_held);

                let ripple_info = if let Some(mut rp) = self.play_ripple {
                    rp.2 += dt;
                    if rp.2 >= 0.5 {
                        self.play_ripple = None;
                        None
                    } else {
                        self.play_ripple = Some(rp);
                        Some((rp.0, rp.1, rp.2 / 0.5, rp.3))
                    }
                } else {
                    None
                };

                let vw = self.play_surface.width_pt as f32;
                let vh = self.play_surface.height_pt as f32;
                pack_appearance_frame_opts(
                    &mut self.gpu_frame,
                    self.appearance,
                    &out.pose,
                    out.scale,
                    vw,
                    vh,
                    out.x,
                    out.y,
                    ripple_info,
                    false,
                );
                let yu = self.play_yarn.pack_uniforms(vw, vh, 0.0, 0.0);
                let pressed_now = self.play_btn_pressed
                    || (self.play_inside && unsafe { crate::macos::objc::CGEventSourceButtonState(0, 0) != 0 });
                let dot = if self.draw_play_dot && self.wants_play_dot() {
                    Some(GpuDotUniforms {
                        geom: [self.play_dot.0, self.play_dot.1, 4.4, 2.5],
                        opts: [1.0, if pressed_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                    })
                } else if self.play_demo.mode == 1 {
                    Some(GpuDotUniforms {
                        geom: [self.play_pointer.0, self.play_pointer.1, 4.4, 2.5],
                        opts: [1.0, if pressed_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                    })
                } else {
                    None
                };
                let dot_sig = dot.as_ref().map(|d| [
                    d.geom[0], d.geom[1], d.geom[2], d.geom[3],
                    d.opts[0], d.opts[1], d.opts[2], d.opts[3],
                ]);
                let sig = scene_signature(Some(&self.gpu_frame), dot_sig, Some(&yu));
                if sig != self.last_play_sig {
                    self.last_play_sig = sig;
                    let prect = pet_tight_rect(&self.gpu_frame, vw, vh);
                    let yrect = yarn_tight_rect(&yu, vw, vh);
                    metal.render_scene(
                        &mut self.play_surface,
                        [0.0, 0.0, 0.0, 0.0],
                        &[(&yu, yrect)],
                        &[(&self.gpu_frame, prect)],
                        dot.as_ref(),
                    );
                }

                // Animate active or hovered #moves dock button icon smoothly (~24 Hz)
                let anim_idx = self.dock_hover_idx.or(self.play_demo.active_btn);
                if anim_idx != self.dock_anim_prev {
                    unsafe {
                        if let Some(prev) = self.dock_anim_prev {
                            if let Some(&rest_img) = self.dock_imgs.get(prev + 1) {
                                let _: () = msg1(self.dock_btns[prev], c"setImage:", rest_img);
                            }
                        }
                        if !self.dock_live_img.is_null() {
                            let _: () = msg0(self.dock_live_img, c"release");
                            self.dock_live_img = NIL;
                        }
                    }
                    self.dock_anim_prev = anim_idx;
                    self.dock_anim_phase = 0.0;
                    self.dock_anim_accum = 0.05;
                }
                if let Some(idx) = anim_idx {
                    let (_, clip, _) = DOCK_SPECS[idx];
                    self.dock_anim_phase = (self.dock_anim_phase + dt / clip.meta().duration.max(0.35)).fract();
                    self.dock_anim_accum += dt;
                    if self.dock_anim_accum >= 0.042 {
                        self.dock_anim_accum = 0.0;
                        let mut yarn_t = YarnBall::new();
                        yarn_t.set_bounds(0.0, 96.0, 0.0, 84.0, 0.72, true);
                        yarn_t.x = 24.0 + (self.dock_anim_phase * std::f32::consts::TAU).sin() * 6.0;
                        yarn_t.z = 54.0 / SIN_E;
                        let yu_t = yarn_t.pack_uniforms(96.0, 84.0, 0.0, 0.0);
                        let y_pair = if idx == 4 { Some((&yu_t, [0.0, 0.0, 96.0, 84.0])) } else { None };
                        unsafe {
                            let next_img = Self::render_dock_btn_img(
                                metal,
                                &mut self.gpu_frame,
                                self.appearance,
                                clip,
                                self.dock_anim_phase,
                                y_pair,
                            );
                            if !next_img.is_null() {
                                if !self.dock_live_img.is_null() {
                                    let _: () = msg0(self.dock_live_img, c"release");
                                }
                                self.dock_live_img = next_img;
                                let _: () = msg1(self.dock_btns[idx], c"setImage:", next_img);
                                for (fi, &(_, fd_idx)) in FEATURED_DOCK.iter().enumerate() {
                                    if fd_idx == idx {
                                        let _: () = msg1(self.featured_btns[fi], c"setImage:", next_img);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            StudioTab::SpriteSheet => {
                let meta = self.sheet_clip.meta();
                let n_frames = meta.frames.max(1);
                if self.sheet_playing {
                    self.sheet_phase = (self.sheet_phase + (dt * self.sheet_speed) / meta.duration.max(0.2)).fract();
                    self.turntable_dirty = true;
                    let cur_f = ((self.sheet_phase * n_frames as f32).floor() as isize).clamp(0, n_frames as isize - 1);
                    if cur_f != self.last_scrub_frame {
                        self.last_scrub_frame = cur_f;
                        unsafe {
                            let fnum = cur_f + 1;
                            set_label_text(self.frame_lbl, &format!("Frame {fnum} of {n_frames}"), 11.5, true, [0.22, 0.22, 0.22], 2);
                            let _: () = msg1(self.scrubber, c"setDoubleValue:", self.sheet_phase as f64);
                        }
                    }
                }

                let yaw = self.sheet_base_yaw + self.sheet_orbit_yaw;
                if self.turntable_dirty {
                    self.turntable_dirty = false;
                    let tw = self.turntable_surface.width_pt as f32;
                    let th = self.turntable_surface.height_pt as f32;
                    let mut pose = eval_clip(self.appearance.animal(), self.sheet_clip, self.sheet_phase, yaw);
                    pose.root.yaw += yaw;
                    if self.sheet_clip == ClipId::Meow {
                        pose.fx.loud = 1.0;
                        pose.fx.boil = 1.0;
                    }
                    let scale = (self.win_h as f32 / 340.0).clamp(1.6, 2.35);
                    pack_appearance_frame_opts(
                        &mut self.gpu_frame,
                        self.appearance,
                        &pose,
                        scale,
                        tw,
                        th,
                        tw * 0.5,
                        th * 0.68,
                        None,
                        self.sheet_show_bones,
                    );
                    let trect = pet_tight_rect(&self.gpu_frame, tw, th);
                    metal.render_scene(
                        &mut self.turntable_surface,
                        [0.0, 0.0, 0.0, 0.0],
                        &[],
                        &[(&self.gpu_frame, trect)],
                        None,
                    );
                }

                // Cache the 16-cell Metal strip; update ONLY when coat, clip, yaw, bones, or width changes!
                let sw = self.strip_surface.width_pt as f32;
                let sh = self.strip_surface.height_pt as f32;
                let n_cells = n_frames.min(16);
                let cell_w = sw / n_cells as f32;
                let strip_key = (
                    self.appearance,
                    self.sheet_clip,
                    (yaw * 100.0).round() as i32,
                    self.sheet_show_bones,
                    sw.round() as i32,
                    sh.round() as i32,
                );
                if self.cached_strip_key != Some(strip_key) {
                    self.cached_strip_key = Some(strip_key);
                    let f_scale = (sh / 165.0).clamp(0.42, 0.62);
                    let mut pet_draws: Vec<(&GpuFrame, [f32; 4])> = Vec::with_capacity(n_cells);
                    for i in 0..n_cells {
                        let ph = i as f32 / n_cells as f32;
                        let mut p = eval_clip(self.appearance.animal(), self.sheet_clip, ph, yaw);
                        p.root.yaw += yaw;
                        if self.sheet_clip == ClipId::Meow {
                            p.fx.loud = 1.0;
                        }
                        pack_appearance_frame_opts(
                            &mut self.strip_frames[i],
                            self.appearance,
                            &p,
                            f_scale,
                            sw,
                            sh,
                            cell_w * (i as f32 + 0.5),
                            sh * 0.68,
                            None,
                            self.sheet_show_bones,
                        );
                    }
                    for i in 0..n_cells {
                        let x0 = cell_w * i as f32;
                        pet_draws.push((&self.strip_frames[i], [x0, 0.0, x0 + cell_w, sh]));
                    }
                    metal.render_scene(
                        &mut self.strip_surface,
                        [0.965, 0.965, 0.953, 1.0],
                        &[],
                        &pet_draws,
                        None,
                    );
                }

                // Zero-GPU CoreAnimation highlight frame on active strip frame
                let act_idx = ((self.sheet_phase * n_cells as f32).floor() as usize).min(n_cells - 1);
                unsafe {
                    ca_transaction_begin_no_actions();
                    let _: () = msg1(
                        self.strip_cursor_layer,
                        c"setFrame:",
                        CGRect::new(act_idx as f64 * cell_w as f64 + 3.0, 3.0, (cell_w as f64 - 6.0).max(16.0), sh as f64 - 6.0),
                    );
                    ca_transaction_commit();
                }
            }
        }
        let _ = PetState::Idle;
    }
}
