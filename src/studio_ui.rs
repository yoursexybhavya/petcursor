#![allow(dead_code)]

use crate::audio::AudioEngine;
use crate::clips::{eval_clip, ClipId};
use crate::controller::{PetController, PetState, SwatSide};
use crate::math::{COS_E, SIN_E, TAU};
use crate::pose::{
    rgb_to_hue_tone, tone_sb_to_rgb, CoatId, PetAppearance, PetCategory, SpeciesId, EYE_PRESETS,
};
use crate::raster::{
    blit_bgra, draw_bmc_cup_bgra, draw_ellipse_bgra, draw_hue_bar_bgra, draw_rainbow_dot_bgra,
    draw_rrect_bgra, draw_text_bgra, draw_tone_bar_bgra, fill_rect_bgra, pet_tight_rect,
    render_scene_bgra, yarn_tight_rect, GpuDotUniforms,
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
    ToggleDesktopPause,
    ToggleDesktopReplace,
    ToggleSound,
    SetVolume(f32),
    SetAppearance(PetAppearance),
    CheckUpdates,
    OpenSupport,
}

const FEATURED_DOCK: [(&str, usize, ClipId, f32); 4] = [
    ("Click", 1, ClipId::PawLeft, 0.36),
    ("Scroll", 6, ClipId::Roll, 0.35),
    ("Rest", 10, ClipId::Sleep, 0.30),
    ("Volume keys", 7, ClipId::Meow, 0.48),
];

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

const COMPASS_DIRS: [(&str, f32); 9] = [
    ("↖", -2.356),
    ("↑", 3.1416),
    ("↗", 2.356),
    ("←", -1.5708),
    ("⟳", -0.7854),
    ("→", 1.5708),
    ("↙", -0.7854),
    ("↓", 0.0),
    ("↘", 0.7854),
];

const SPEEDS: [f32; 4] = [0.25, 0.5, 1.0, 1.5];

#[derive(Copy, Clone, Default)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl RectF {
    fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum PickerDrag {
    None,
    CoatHue,
    CoatTone,
    EyeHue,
    EyeTone,
}

pub struct StudioUi {
    pub w: f32,
    pub h: f32,
    pub tab: StudioTab,
    pub appearance: PetAppearance,
    pub coat: CoatId,
    pub drawer_open: bool,
    pub drawer_cat: PetCategory,
    pub drawer_scroll: f32,
    pub all_moves_open: bool,
    pub volume: f32,
    pub sound_on: bool,

    // Custom HSB sliders state
    pub coat_custom_open: bool,
    pub eye_custom_open: bool,
    pub coat_hue: f32,
    pub coat_tone: f32,
    pub eye_hue: f32,
    pub eye_tone: f32,
    picker_drag: PickerDrag,

    pub ptr: (f32, f32),
    pub pressed: bool,
    pub vol_dragging: bool,
    pub vol_hover: bool,

    pub ctrl: PetController,
    pub yarn: YarnBall,
    pub yarn_held: bool,
    pub prev_cat_pos: Option<(f32, f32)>,
    pub ripple: Option<(f32, f32, f32, f32)>,
    pub play_demo_idx: Option<usize>,
    pub play_demo_timer: f32,
    pub play_demo_mode: u8,
    pub dock_hover_idx: Option<usize>,
    pub dock_anim_phase: f32,
    pub play_input_ms: f64,

    // meow.txt card state
    pub meow_x: f32,
    pub meow_y: f32,
    pub copy_x: f32,
    pub copy_y: f32,
    pub meow_dragging: bool,
    pub meow_drag_is_copy: bool,
    pub meow_drag_grabbed: bool,
    pub meow_drag_start_ms: f64,
    pub meow_drag_off: (f32, f32),
    pub meow_moved_px: f32,
    pub meow_selected: bool,
    pub meow_trashed: bool,
    pub meow_renamed_purr: bool,
    pub meow_duplicated: bool,
    pub meow_menu_open: Option<(f32, f32)>,
    pub meow_modal: u8,

    // Sprite sheet state
    pub sheet_clip: ClipId,
    pub sheet_phase: f32,
    pub sheet_playing: bool,
    pub sheet_speed: f32,
    pub sheet_dir_idx: usize,
    pub sheet_base_yaw: f32,
    pub sheet_orbit_yaw: f32,
    pub sheet_dragging: bool,
    pub sheet_scrubber_dragging: bool,
    pub sheet_last_x: f32,
    pub sheet_bones: bool,

    // Cached offscreen thumbnails
    cached_thumb_app: Option<PetAppearance>,
    cached_grid_shading: Option<bool>,
    species_thumbs: Vec<Vec<u8>>, // 37 cards @ 76x64 BGRA
    dock_thumbs: Vec<Vec<u8>>,    // 11 dock icons @ 68x56 BGRA
    logo_img: Vec<u8>,            // 32x32 BGRA
    coffee_cup_img: Vec<u8>,      // 18x24 BGRA
    rainbow_dot_img: Vec<u8>,     // 16x16 BGRA
    frame: Box<GpuFrame>,
    strip_frames: Vec<GpuFrame>,
    cached_strip_key: Option<(PetAppearance, ClipId, i32, bool, i32, i32)>,
    strip_cache: Vec<u8>,
    strip_cache_dims: (usize, usize),
    chrome_cache: Vec<u8>,
    chrome_key: u64,
    last_render_sig: u64,
    pending_cmds: Vec<StudioCommand>,
}

impl StudioUi {
    pub fn new(coat: CoatId, w: f32, h: f32, volume: f32, sound_on: bool) -> Self {
        Self::new_pet(coat.to_appearance(), w, h, volume, sound_on)
    }

    pub fn new_pet(appearance: PetAppearance, w: f32, h: f32, volume: f32, sound_on: bool) -> Self {
        let coat = appearance.to_coat_fallback();
        let w = w.max(640.0);
        let h = h.max(480.0);
        let drawer_open = true;
        let left_w = (w - 392.0).max(460.0);
        let arena_h = (h - 66.0 - 148.0).max(150.0);
        let mut ctrl = PetController::new_pet(appearance, left_w * 0.52, arena_h * 0.55, 1.25, false);
        ctrl.set_bounds(left_w, arena_h);
        let mut yarn = YarnBall::new();
        yarn.set_bounds(76.0, (left_w - 28.0).max(120.0), 28.0, (arena_h - 24.0).max(80.0), 1.25, true);
        yarn.x = left_w * 0.34;
        yarn.z = (arena_h * 0.36) / SIN_E;
        let meow_x = (left_w - 102.0).max(84.0);
        let meow_y = 22.0f32;
        let (ch, ct) = rgb_to_hue_tone(appearance.coat_rgb());
        let (eh, et) = rgb_to_hue_tone(appearance.eye_rgb());

        let mut coffee_cup_img = vec![0u8; 18 * 24 * 4];
        draw_bmc_cup_bgra(&mut coffee_cup_img, 18, 0.5, 1.0, 22.0);
        let mut rainbow_dot_img = vec![0u8; 16 * 16 * 4];
        draw_rainbow_dot_bgra(&mut rainbow_dot_img, 16, 8.0, 8.0, 6.8);

        let mut ui = Self {
            w,
            h,
            tab: StudioTab::Play,
            appearance,
            coat,
            drawer_open,
            drawer_cat: appearance.species.category(),
            drawer_scroll: 0.0,
            all_moves_open: false,
            volume,
            sound_on,
            coat_custom_open: appearance.custom_coat_rgb.is_some(),
            eye_custom_open: appearance.custom_eye_rgb.is_some(),
            coat_hue: ch,
            coat_tone: ct,
            eye_hue: eh,
            eye_tone: et,
            picker_drag: PickerDrag::None,
            ptr: (left_w * 0.52, arena_h * 0.55),
            pressed: false,
            vol_dragging: false,
            vol_hover: false,
            ctrl,
            yarn,
            yarn_held: false,
            prev_cat_pos: None,
            ripple: None,
            play_demo_idx: None,
            play_demo_timer: 0.0,
            play_demo_mode: 0,
            dock_hover_idx: None,
            dock_anim_phase: 0.0,
            play_input_ms: -1e9,
            meow_x,
            meow_y,
            copy_x: meow_x,
            copy_y: meow_y + 94.0,
            meow_dragging: false,
            meow_drag_is_copy: false,
            meow_drag_grabbed: false,
            meow_drag_start_ms: 0.0,
            meow_drag_off: (0.0, 0.0),
            meow_moved_px: 0.0,
            meow_selected: false,
            meow_trashed: false,
            meow_renamed_purr: false,
            meow_duplicated: false,
            meow_menu_open: None,
            meow_modal: 0,
            sheet_clip: ClipId::Idle,
            sheet_phase: 0.0,
            sheet_playing: true,
            sheet_speed: 1.0,
            sheet_dir_idx: 6,
            sheet_base_yaw: -0.7854,
            sheet_orbit_yaw: 0.0,
            sheet_dragging: false,
            sheet_scrubber_dragging: false,
            sheet_last_x: 0.0,
            sheet_bones: false,
            cached_thumb_app: None,
            cached_grid_shading: None,
            species_thumbs: Vec::new(),
            dock_thumbs: Vec::new(),
            logo_img: Vec::new(),
            coffee_cup_img,
            rainbow_dot_img,
            frame: Box::new(GpuFrame::default()),
            strip_frames: vec![GpuFrame::default(); 16],
            cached_strip_key: None,
            strip_cache: Vec::new(),
            strip_cache_dims: (0, 0),
            chrome_cache: Vec::new(),
            chrome_key: 0,
            last_render_sig: 0,
            pending_cmds: Vec::new(),
        };
        ui.ensure_caches();
        ui
    }

    pub fn take_commands(&mut self) -> Vec<StudioCommand> {
        std::mem::take(&mut self.pending_cmds)
    }

    pub fn trigger_volume_key(&mut self, loud: f32) {
        if self.tab == StudioTab::Play {
            self.ctrl.meow(loud);
            self.play_demo_idx = Some(7);
            self.play_demo_timer = 1.1;
            self.play_demo_mode = 0;
        }
    }

    pub fn sync_external(&mut self, coat: CoatId, volume: f32, sound_on: bool) {
        let mut next = self.appearance;
        if next.to_coat_fallback() != coat {
            next = coat.to_appearance();
        }
        self.sync_external_appearance(next, volume, sound_on);
    }

    pub fn sync_external_appearance(&mut self, app: PetAppearance, volume: f32, sound_on: bool) {
        if self.appearance != app {
            self.appearance = app;
            self.coat = app.to_coat_fallback();
            self.ctrl.set_appearance(app);
            if app.custom_coat_rgb.is_some() {
                self.coat_custom_open = true;
                let (h, t) = rgb_to_hue_tone(app.coat_rgb());
                self.coat_hue = h;
                self.coat_tone = t;
            }
            if app.custom_eye_rgb.is_some() {
                self.eye_custom_open = true;
                let (h, t) = rgb_to_hue_tone(app.eye_rgb());
                self.eye_hue = h;
                self.eye_tone = t;
            }
            self.ensure_caches();
        }
        self.volume = volume;
        self.sound_on = sound_on;
    }

    fn update_play_bounds(&mut self) {
        let left_w = self.left_stage_w();
        let arena_h = self.arena_h();
        self.ctrl.set_bounds(left_w, arena_h);
        self.yarn.set_bounds(76.0, (left_w - 28.0).max(120.0), 26.0, (arena_h - 24.0).max(80.0), 1.25, false);
        self.meow_x = self.meow_x.clamp(74.0, (left_w - 86.0).max(74.0));
        self.meow_y = self.meow_y.clamp(16.0, (arena_h - 96.0).max(16.0));
    }

    pub fn resize(&mut self, w: f32, h: f32) {
        if (w - self.w).abs() < 1.0 && (h - self.h).abs() < 1.0 {
            return;
        }
        self.w = w.max(640.0);
        self.h = h.max(480.0);
        self.update_play_bounds();
    }

    #[inline]
    fn header_h(&self) -> f32 {
        66.0
    }

    #[inline]
    fn left_stage_w(&self) -> f32 {
        if self.drawer_open {
            (self.w - 392.0).max(460.0)
        } else {
            self.w
        }
    }

    #[inline]
    fn dock_h(&self) -> f32 {
        if self.all_moves_open { 108.0 } else { 154.0 }
    }

    #[inline]
    fn arena_h(&self) -> f32 {
        (self.h - self.header_h() - self.dock_h()).max(130.0)
    }

    // Returns (play_r, sheet_r, drawer_toggle_r, desk_r, repl_r, coffee_r, upd_r, sound_r)
    fn header_rects(&self) -> (RectF, RectF, RectF, RectF, RectF, RectF, RectF, RectF) {
        let play_r = RectF { x: 158.0, y: 17.0, w: 60.0, h: 32.0 };
        let sheet_r = RectF { x: 224.0, y: 17.0, w: 98.0, h: 32.0 };
        let right = self.w - 16.0;
        let sound_r = RectF { x: right - 36.0, y: 17.0, w: 36.0, h: 32.0 };
        let upd_r = RectF { x: right - 108.0, y: 17.0, w: 66.0, h: 32.0 };
        let coffee_r = RectF { x: right - 262.0, y: 17.0, w: 148.0, h: 32.0 };
        let repl_r = RectF { x: right - 374.0, y: 17.0, w: 106.0, h: 32.0 };
        let desk_r = RectF { x: right - 478.0, y: 17.0, w: 98.0, h: 32.0 };
        let drawer_toggle_r = RectF { x: right - 580.0, y: 17.0, w: 96.0, h: 32.0 };
        (play_r, sheet_r, drawer_toggle_r, desk_r, repl_r, coffee_r, upd_r, sound_r)
    }

    fn drawer_rect(&self) -> RectF {
        let lw = self.left_stage_w();
        RectF {
            x: lw + 6.0,
            y: self.header_h() + 6.0,
            w: (self.w - lw - 18.0).max(330.0),
            h: (self.h - self.header_h() - 18.0).max(400.0),
        }
    }

    fn drawer_layout(&self) -> (RectF, RectF, [RectF; 5], RectF, RectF, Vec<(u8, RectF)>, Option<(RectF, RectF)>, Vec<(u8, RectF)>, Option<(RectF, RectF)>, f32) {
        let dr = self.drawer_rect();
        let close_r = RectF { x: dr.x + dr.w - 38.0, y: dr.y + 10.0, w: 26.0, h: 26.0 };

        let tab_bar = RectF { x: dr.x + 14.0, y: dr.y + 44.0, w: dr.w - 28.0, h: 32.0 };
        let seg_w = tab_bar.w / 5.0;
        let mut cat_tabs = [RectF::default(); 5];
        for i in 0..5 {
            cat_tabs[i] = RectF { x: tab_bar.x + i as f32 * seg_w, y: tab_bar.y + 2.0, w: seg_w, h: tab_bar.h - 4.0 };
        }

        let grid_r = RectF { x: dr.x + 12.0, y: dr.y + 84.0, w: dr.w - 24.0, h: 162.0 };
        let rows = (self.drawer_cat.species().len() + 2) / 3;
        let row_h = 80.0;
        let max_scroll = ((rows as f32 * row_h) - grid_r.h).max(0.0);

        let shade_r = RectF { x: dr.x + 14.0, y: grid_r.y + grid_r.h + 8.0, w: dr.w - 28.0, h: 48.0 };

        // Coat swatches + Custom
        let mut y = shade_r.y + shade_r.h + 28.0;
        let sw_w = (dr.w - 38.0) * 0.5;
        let presets = self.appearance.species.coat_presets();
        let mut coat_btns = Vec::with_capacity(presets.len() + 1);
        for i in 0..=presets.len() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let tag = if i < presets.len() { i as u8 } else { 255 };
            coat_btns.push((tag, RectF { x: dr.x + 14.0 + col * (sw_w + 10.0), y: y + row * 31.0, w: sw_w, h: 27.0 }));
        }
        let coat_rows = ((presets.len() + 2) / 2) as f32;
        y += coat_rows * 31.0 + 4.0;
        let coat_pick = if self.coat_custom_open {
            let hr = RectF { x: dr.x + 16.0, y: y + 2.0, w: dr.w - 32.0, h: 14.0 };
            let tr = RectF { x: dr.x + 16.0, y: y + 22.0, w: dr.w - 32.0, h: 14.0 };
            y += 42.0;
            Some((hr, tr))
        } else {
            None
        };

        y += 22.0;
        let mut eye_btns = Vec::with_capacity(EYE_PRESETS.len() + 1);
        for i in 0..=EYE_PRESETS.len() {
            let col = (i % 2) as f32;
            let row = (i / 2) as f32;
            let tag = if i < EYE_PRESETS.len() { i as u8 } else { 255 };
            eye_btns.push((tag, RectF { x: dr.x + 14.0 + col * (sw_w + 10.0), y: y + row * 31.0, w: sw_w, h: 27.0 }));
        }
        let eye_rows = ((EYE_PRESETS.len() + 2) / 2) as f32;
        y += eye_rows * 31.0 + 4.0;
        let eye_pick = if self.eye_custom_open {
            let hr = RectF { x: dr.x + 16.0, y: y + 2.0, w: dr.w - 32.0, h: 14.0 };
            let tr = RectF { x: dr.x + 16.0, y: y + 22.0, w: dr.w - 32.0, h: 14.0 };
            Some((hr, tr))
        } else {
            None
        };

        (dr, close_r, cat_tabs, grid_r, shade_r, coat_btns, coat_pick, eye_btns, eye_pick, max_scroll)
    }

    fn grid_card_rect(&self, grid_r: RectF, idx: usize) -> RectF {
        let col = (idx % 3) as f32;
        let row = (idx / 3) as f32;
        let cw = (grid_r.w - 16.0) / 3.0;
        RectF {
            x: grid_r.x + 4.0 + col * (cw + 4.0),
            y: grid_r.y + 4.0 + row * 80.0 - self.drawer_scroll,
            w: cw,
            h: 76.0,
        }
    }

    fn vol_rect(&self) -> RectF {
        let vy = self.header_h() + ((self.arena_h() - 230.0) * 0.45).max(16.0);
        RectF { x: 20.0, y: vy, w: 40.0, h: 230.0 }
    }

    fn meow_rect(&self, copy: bool) -> RectF {
        let (x, y) = if copy { (self.copy_x, self.copy_y) } else { (self.meow_x, self.meow_y) };
        RectF { x, y: self.header_h() + y, w: 72.0, h: 82.0 }
    }

    fn restore_rect(&self) -> RectF {
        RectF { x: self.left_stage_w() - 144.0, y: self.header_h() + 20.0, w: 128.0, h: 28.0 }
    }

    fn modal_rect(&self) -> (RectF, RectF) {
        let mw = 320.0;
        let mh = 180.0;
        let r = RectF { x: (self.left_stage_w() - mw) * 0.5, y: self.header_h() + (self.arena_h() - mh) * 0.5, w: mw, h: mh };
        let close = RectF { x: r.x + mw - 36.0, y: r.y + 10.0, w: 24.0, h: 24.0 };
        (r, close)
    }

    fn update_lock_rects(&self) -> (RectF, RectF, RectF) {
        let mw = 460.0;
        let mh = 232.0;
        let r = RectF { x: (self.w - mw) * 0.5, y: (self.h - mh) * 0.5, w: mw, h: mh };
        let primary = RectF { x: r.x + 28.0, y: r.y + mh - 58.0, w: 236.0, h: 38.0 };
        let secondary = RectF { x: r.x + 276.0, y: r.y + mh - 58.0, w: 156.0, h: 38.0 };
        (r, primary, secondary)
    }

    fn dock_2x2_rects(&self) -> ([RectF; 4], RectF) {
        let lw = self.left_stage_w();
        let grid_w = (lw - 110.0).min(460.0);
        let gx = (lw - grid_w) * 0.5;
        let gy = self.h - 148.0;
        let cw = (grid_w - 24.0) * 0.5;
        let ch = 64.0;
        let cards = [
            RectF { x: gx, y: gy, w: cw, h: ch },
            RectF { x: gx + cw + 24.0, y: gy, w: cw, h: ch },
            RectF { x: gx, y: gy + ch + 8.0, w: cw, h: ch },
            RectF { x: gx + cw + 24.0, y: gy + ch + 8.0, w: cw, h: ch },
        ];
        let more = RectF { x: (lw - 102.0).max(gx + grid_w + 8.0), y: self.h - 42.0, w: 88.0, h: 28.0 };
        (cards, more)
    }

    fn dock_all_rects(&self) -> ([RectF; 11], RectF) {
        let lw = self.left_stage_w();
        let dock_w = (lw - 104.0).max(380.0);
        let dock_x = 12.0;
        let dock_y = self.h - 102.0;
        let cell_w = (dock_w / 11.0).max(34.0);
        let mut out = [RectF::default(); 11];
        for (i, r) in out.iter_mut().enumerate() {
            *r = RectF { x: dock_x + i as f32 * cell_w, y: dock_y, w: cell_w - 2.0, h: 90.0 };
        }
        let toggle = RectF { x: lw - 90.0, y: self.h - 42.0, w: 78.0, h: 28.0 };
        (out, toggle)
    }

    fn sheet_rects(&self) -> (RectF, RectF, [RectF; 16], RectF, RectF, RectF, RectF, [RectF; 4], [RectF; 9], RectF, RectF) {
        let lw = self.left_stage_w();
        let ch = (self.h - self.header_h()).max(260.0);
        let insp_w = 316.0f32.min(lw * 0.44);
        let stage_w = (lw - insp_w - 40.0).max(200.0);
        let top_h = (ch - 130.0).max(220.0);
        let stage = RectF { x: 16.0, y: self.header_h() + 8.0, w: stage_w, h: top_h };
        let insp = RectF { x: stage_w + 26.0, y: self.header_h() + 8.0, w: insp_w, h: top_h };
        let col_w = (insp_w - 36.0) / 3.0;
        let mut clips = [RectF::default(); 16];
        for (i, c) in clips.iter_mut().enumerate() {
            *c = RectF {
                x: insp.x + 12.0 + (i % 3) as f32 * (col_w + 5.0),
                y: insp.y + 12.0 + (i / 3) as f32 * 31.0,
                w: col_w,
                h: 26.0,
            };
        }
        let yc = insp.y + 12.0 + 6.0 * 31.0 + 6.0;
        let play_pause = RectF { x: insp.x + 12.0, y: yc, w: 82.0, h: 27.0 };
        let prev = RectF { x: insp.x + 98.0, y: yc, w: 28.0, h: 27.0 };
        let next = RectF { x: insp.x + 130.0, y: yc, w: 28.0, h: 27.0 };
        let scrub = RectF { x: insp.x + 12.0, y: yc + 32.0, w: insp_w - 24.0, h: 18.0 };
        let spd_w = (insp_w - 42.0) / 4.0;
        let mut spds = [RectF::default(); 4];
        for (i, r) in spds.iter_mut().enumerate() {
            *r = RectF { x: insp.x + 12.0 + i as f32 * (spd_w + 6.0), y: yc + 58.0, w: spd_w, h: 25.0 };
        }
        let cy = yc + 90.0;
        let mut dirs = [RectF::default(); 9];
        for (i, r) in dirs.iter_mut().enumerate() {
            *r = RectF {
                x: insp.x + 12.0 + (i % 3) as f32 * 36.0,
                y: cy + (i / 3) as f32 * 30.0,
                w: 31.0,
                h: 26.0,
            };
        }
        let bones = RectF { x: insp.x + 132.0, y: cy + 30.0, w: (insp_w - 144.0).max(76.0), h: 28.0 };
        let strip = RectF { x: 16.0, y: self.h - 110.0, w: lw - 32.0, h: 98.0 };
        (stage, insp, clips, play_pause, prev, next, scrub, spds, dirs, bones, strip)
    }

    fn ensure_caches(&mut self) {
        if self.cached_grid_shading != Some(self.appearance.shading) || self.species_thumbs.len() != SpeciesId::ALL.len() {
            self.cached_grid_shading = Some(self.appearance.shading);
            self.species_thumbs.clear();
            for &sp in &SpeciesId::ALL {
                let mut app = PetAppearance::from_species(sp);
                app.shading = self.appearance.shading;
                let mut p = eval_clip(sp.animal(), ClipId::Sit, 0.12, -0.58);
                p.root.yaw += -0.58;
                pack_appearance_frame_opts(&mut self.frame, app, &p, 0.66, 76.0, 62.0, 38.0, 46.0, None, false);
                let mut buf = vec![0u8; 76 * 62 * 4];
                render_scene_bgra(&mut buf, 76, 76.0, 62.0, 1.0, Some([0.0; 4]), &[], &[(&self.frame, [0.0, 0.0, 76.0, 62.0])], None);
                self.species_thumbs.push(buf);
            }
        }
        if self.cached_thumb_app == Some(self.appearance) {
            return;
        }
        self.cached_thumb_app = Some(self.appearance);

        let mut lp = eval_clip(self.appearance.species.animal(), ClipId::Sit, 0.12, -0.62);
        lp.root.yaw += -0.62;
        pack_appearance_frame_opts(&mut self.frame, self.appearance, &lp, 0.48, 32.0, 32.0, 16.0, 24.0, None, false);
        self.logo_img = vec![0u8; 32 * 32 * 4];
        render_scene_bgra(&mut self.logo_img, 32, 32.0, 32.0, 1.0, Some([0.0; 4]), &[], &[(&self.frame, [0.0, 0.0, 32.0, 32.0])], None);

        self.dock_thumbs.clear();
        let mut yarn = YarnBall::new();
        yarn.set_bounds(0.0, 68.0, 0.0, 56.0, 0.52, true);
        yarn.x = 18.0;
        yarn.z = 36.0 / SIN_E;
        let yu = yarn.pack_uniforms(68.0, 56.0, 0.0, 0.0);
        for (i, &(_, clip, phase)) in DOCK_SPECS.iter().enumerate() {
            let mut pose = eval_clip(self.appearance.species.animal(), clip, phase, -0.78);
            pose.root.yaw += -0.78;
            if clip == ClipId::Meow {
                pose.fx.loud = 1.0;
                pose.fx.boil = 1.0;
            }
            let ay = if clip == ClipId::Meow { 45.0 } else { 42.0 };
            pack_appearance_frame_opts(&mut self.frame, self.appearance, &pose, 0.39, 68.0, 56.0, 35.0, ay, None, false);
            let mut buf = vec![0u8; 68 * 56 * 4];
            let yarns: &[(&crate::yarn::GpuYarnUniforms, [f32; 4])] = if i == 4 { &[(&yu, [0.0, 0.0, 68.0, 56.0])] } else { &[] };
            render_scene_bgra(&mut buf, 68, 68.0, 56.0, 1.0, Some([0.0; 4]), yarns, &[(&self.frame, [0.0, 0.0, 68.0, 56.0])], None);
            self.dock_thumbs.push(buf);
        }
    }

    pub fn wants_hidden_os_cursor(&self) -> bool {
        !is_update_locked()
            && self.tab == StudioTab::Play
            && self.ptr.1 >= self.header_h()
            && self.ptr.0 < self.left_stage_w()
            && self.meow_modal == 0
            && self.meow_menu_open.is_none()
    }

    fn commit_appearance(&mut self, next: PetAppearance) {
        self.appearance = next;
        self.coat = next.to_coat_fallback();
        self.ctrl.set_appearance(next);
        self.ensure_caches();
        self.pending_cmds.push(StudioCommand::SetAppearance(next));
    }

    fn apply_custom_drag(&mut self, x: f32) {
        let (_, _, _, _, _, _, coat_pick, _, eye_pick, _) = self.drawer_layout();
        match self.picker_drag {
            PickerDrag::CoatHue | PickerDrag::CoatTone => {
                if let Some((hr, _)) = coat_pick {
                    let u = ((x - hr.x) / hr.w.max(1.0)).clamp(0.0, 1.0);
                    if self.picker_drag == PickerDrag::CoatHue {
                        self.coat_hue = u;
                    } else {
                        self.coat_tone = u;
                    }
                    let mut next = self.appearance;
                    next.custom_coat_rgb = Some(tone_sb_to_rgb(self.coat_hue, self.coat_tone));
                    self.commit_appearance(next);
                }
            }
            PickerDrag::EyeHue | PickerDrag::EyeTone => {
                if let Some((hr, _)) = eye_pick {
                    let u = ((x - hr.x) / hr.w.max(1.0)).clamp(0.0, 1.0);
                    if self.picker_drag == PickerDrag::EyeHue {
                        self.eye_hue = u;
                    } else {
                        self.eye_tone = u;
                    }
                    let mut next = self.appearance;
                    next.custom_eye_rgb = Some(tone_sb_to_rgb(self.eye_hue, self.eye_tone));
                    self.commit_appearance(next);
                }
            }
            PickerDrag::None => {}
        }
    }

    pub fn on_mouse_move(&mut self, x: f32, y: f32, now_ms: f64) {
        self.ptr = (x, y);
        self.play_input_ms = now_ms;
        if self.picker_drag != PickerDrag::None {
            self.apply_custom_drag(x);
            return;
        }
        if is_update_locked() {
            return;
        }
        let lw = self.left_stage_w();
        if x >= lw {
            self.dock_hover_idx = None;
            return;
        }
        if self.tab == StudioTab::Play {
            let vr = self.vol_rect();
            self.vol_hover = vr.contains(x, y);
            if self.vol_dragging {
                let v = ((vr.y + 186.0 - y) / (186.0 - 14.0)).clamp(0.0, 1.0);
                self.volume = v;
                self.sound_on = v > 0.01;
                self.pending_cmds.push(StudioCommand::SetVolume(v));
                return;
            }
            if self.meow_dragging {
                let arena_h = self.arena_h();
                let ax = x.min(lw);
                let ay = (y - self.header_h()).clamp(0.0, arena_h);
                let nx = (ax - self.meow_drag_off.0).clamp(72.0, (lw - 84.0).max(72.0));
                let ny = (ay - self.meow_drag_off.1).clamp(16.0, (arena_h - 96.0).max(16.0));
                if self.meow_drag_is_copy {
                    self.meow_moved_px += (nx - self.copy_x).hypot(ny - self.copy_y);
                    self.copy_x = nx;
                    self.copy_y = ny;
                } else {
                    self.meow_moved_px += (nx - self.meow_x).hypot(ny - self.meow_y);
                    self.meow_x = nx;
                    self.meow_y = ny;
                }
                if !self.meow_drag_grabbed
                    && (self.meow_moved_px > 2.0 || (now_ms - self.meow_drag_start_ms) >= 180.0)
                {
                    self.meow_drag_grabbed = true;
                    self.ctrl.grab(16.0, 0.0, None);
                }
                self.ctrl.pointer_move(ax, ay, now_ms);
                return;
            }
            if self.all_moves_open {
                let (rects, _) = self.dock_all_rects();
                self.dock_hover_idx = rects.iter().position(|r| r.contains(x, y));
            } else {
                let (cards, _) = self.dock_2x2_rects();
                self.dock_hover_idx = cards
                    .iter()
                    .position(|r| r.contains(x, y))
                    .map(|ci| FEATURED_DOCK[ci].1);
            }
            if y >= self.header_h() {
                let ay = (y - self.header_h()).clamp(0.0, self.arena_h());
                if self.play_demo_mode != 1 {
                    self.ctrl.pointer_move(x, ay, now_ms);
                }
            }
        } else {
            let (stage, _, _, _, _, _, scrub, _, _, _, _) = self.sheet_rects();
            if self.sheet_dragging {
                let dx = x - self.sheet_last_x;
                self.sheet_last_x = x;
                self.sheet_orbit_yaw = (self.sheet_orbit_yaw - dx * 0.015).rem_euclid(TAU);
            } else if self.sheet_scrubber_dragging && stage.w > 0.0 {
                self.sheet_playing = false;
                self.sheet_phase = ((x - scrub.x) / scrub.w.max(1.0)).clamp(0.0, 0.999);
            }
        }
    }

    pub fn on_mouse_down(&mut self, btn: u8, x: f32, y: f32, ctrl: bool, dbl_click: bool, now_ms: f64) {
        self.ptr = (x, y);
        self.play_input_ms = now_ms;
        self.pressed = btn == 0;

        if is_update_locked() {
            if btn == 0 {
                let (_, primary, secondary) = self.update_lock_rects();
                if primary.contains(x, y) {
                    self.pending_cmds.push(StudioCommand::CheckUpdates);
                } else if secondary.contains(x, y) {
                    self.pending_cmds.push(StudioCommand::OpenSupport);
                }
            }
            return;
        }

        if let Some((mx, my)) = self.meow_menu_open {
            let mr = RectF { x: mx, y: my, w: 140.0, h: 120.0 };
            if btn == 0 && mr.contains(x, y) {
                let idx = ((y - my - 4.0) / 22.0).floor() as i32;
                self.meow_menu_open = None;
                match idx {
                    0 => self.meow_modal = 1,
                    1 => self.meow_modal = 2,
                    2 => {
                        self.meow_duplicated = true;
                        self.copy_x = self.meow_x;
                        self.copy_y = (self.meow_y + 92.0).min((self.arena_h() - 96.0).max(16.0));
                    }
                    3 => self.meow_renamed_purr = !self.meow_renamed_purr,
                    4 => {
                        self.meow_trashed = true;
                        self.meow_duplicated = false;
                        self.meow_modal = 0;
                    }
                    _ => {}
                }
                return;
            }
            self.meow_menu_open = None;
        }

        let (play_r, sheet_r, drawer_r, desk_r, repl_r, coffee_r, upd_r, sound_r) = self.header_rects();
        if btn == 0 && y < self.header_h() {
            if play_r.contains(x, y) {
                self.tab = StudioTab::Play;
                return;
            }
            if sheet_r.contains(x, y) {
                self.tab = StudioTab::SpriteSheet;
                return;
            }
            if drawer_r.contains(x, y) {
                self.drawer_open = !self.drawer_open;
                self.update_play_bounds();
                return;
            }
            if desk_r.contains(x, y) {
                self.pending_cmds.push(StudioCommand::ToggleDesktopPause);
                return;
            }
            if repl_r.contains(x, y) {
                self.pending_cmds.push(StudioCommand::ToggleDesktopReplace);
                return;
            }
            if coffee_r.contains(x, y) {
                self.pending_cmds.push(StudioCommand::OpenSupport);
                return;
            }
            if upd_r.contains(x, y) {
                self.pending_cmds.push(StudioCommand::CheckUpdates);
                return;
            }
            if sound_r.contains(x, y) {
                self.pending_cmds.push(StudioCommand::ToggleSound);
                return;
            }
            return;
        }

        // Right Drawer hits
        if btn == 0 && self.drawer_open {
            let (dr, close_r, cat_tabs, grid_r, shade_r, coat_btns, coat_pick, eye_btns, eye_pick, _) = self.drawer_layout();
            if dr.contains(x, y) {
                if close_r.contains(x, y) {
                    self.drawer_open = false;
                    self.update_play_bounds();
                    return;
                }
                for (i, r) in cat_tabs.iter().enumerate() {
                    if r.contains(x, y) {
                        self.drawer_cat = PetCategory::ALL[i];
                        self.drawer_scroll = 0.0;
                        return;
                    }
                }
                if grid_r.contains(x, y) {
                    let sps = self.drawer_cat.species();
                    for (idx, &sp) in sps.iter().enumerate() {
                        let card = self.grid_card_rect(grid_r, idx);
                        if card.contains(x, y) {
                            let mut next = PetAppearance::from_species(sp);
                            next.shading = self.appearance.shading;
                            self.coat_custom_open = false;
                            self.eye_custom_open = false;
                            self.commit_appearance(next);
                            self.ctrl.meow(0.55);
                            return;
                        }
                    }
                    return;
                }
                if shade_r.contains(x, y) {
                    let mut next = self.appearance;
                    next.shading = !next.shading;
                    self.commit_appearance(next);
                    return;
                }
                for &(tag, r) in &coat_btns {
                    if r.contains(x, y) {
                        if tag == 255 {
                            self.coat_custom_open = !self.coat_custom_open;
                            if self.coat_custom_open {
                                let (h, t) = rgb_to_hue_tone(self.appearance.coat_rgb());
                                self.coat_hue = h;
                                self.coat_tone = t;
                                let mut next = self.appearance;
                                next.custom_coat_rgb = Some(tone_sb_to_rgb(h, t));
                                self.commit_appearance(next);
                            }
                        } else {
                            self.coat_custom_open = false;
                            let mut next = self.appearance;
                            next.coat_preset = tag;
                            next.custom_coat_rgb = None;
                            self.commit_appearance(next);
                        }
                        return;
                    }
                }
                if let Some((hr, tr)) = coat_pick {
                    if hr.contains(x, y) {
                        self.picker_drag = PickerDrag::CoatHue;
                        self.apply_custom_drag(x);
                        return;
                    }
                    if tr.contains(x, y) {
                        self.picker_drag = PickerDrag::CoatTone;
                        self.apply_custom_drag(x);
                        return;
                    }
                }
                for &(tag, r) in &eye_btns {
                    if r.contains(x, y) {
                        if tag == 255 {
                            self.eye_custom_open = !self.eye_custom_open;
                            if self.eye_custom_open {
                                let (h, t) = rgb_to_hue_tone(self.appearance.eye_rgb());
                                self.eye_hue = h;
                                self.eye_tone = t;
                                let mut next = self.appearance;
                                next.custom_eye_rgb = Some(tone_sb_to_rgb(h, t));
                                self.commit_appearance(next);
                            }
                        } else {
                            self.eye_custom_open = false;
                            let mut next = self.appearance;
                            next.eye_preset = tag;
                            next.custom_eye_rgb = None;
                            self.commit_appearance(next);
                        }
                        return;
                    }
                }
                if let Some((hr, tr)) = eye_pick {
                    if hr.contains(x, y) {
                        self.picker_drag = PickerDrag::EyeHue;
                        self.apply_custom_drag(x);
                        return;
                    }
                    if tr.contains(x, y) {
                        self.picker_drag = PickerDrag::EyeTone;
                        self.apply_custom_drag(x);
                        return;
                    }
                }
                return;
            }
        }

        if self.tab == StudioTab::Play {
            if self.meow_modal != 0 {
                let (mr, cr) = self.modal_rect();
                if cr.contains(x, y) || !mr.contains(x, y) {
                    self.meow_modal = 0;
                }
                return;
            }
            if self.meow_trashed && btn == 0 && self.restore_rect().contains(x, y) {
                self.meow_trashed = false;
                self.meow_duplicated = false;
                return;
            }
            let vr = self.vol_rect();
            if btn == 0 && vr.contains(x, y) {
                if y >= vr.y + 188.0 {
                    self.pending_cmds.push(StudioCommand::ToggleSound);
                } else {
                    self.vol_dragging = true;
                    let v = ((vr.y + 186.0 - y) / (186.0 - 14.0)).clamp(0.0, 1.0);
                    self.volume = v;
                    self.sound_on = v > 0.01;
                    self.pending_cmds.push(StudioCommand::SetVolume(v));
                }
                return;
            }
            if btn == 0 {
                if self.all_moves_open {
                    let (rects, toggle) = self.dock_all_rects();
                    if toggle.contains(x, y) {
                        self.all_moves_open = false;
                        self.update_play_bounds();
                        return;
                    }
                    if let Some(idx) = rects.iter().position(|r| r.contains(x, y)) {
                        self.trigger_dock(idx, now_ms);
                        return;
                    }
                } else {
                    let (cards, more) = self.dock_2x2_rects();
                    if more.contains(x, y) {
                        self.all_moves_open = true;
                        self.update_play_bounds();
                        return;
                    }
                    if let Some(ci) = cards.iter().position(|r| r.contains(x, y)) {
                        self.trigger_dock(FEATURED_DOCK[ci].1, now_ms);
                        return;
                    }
                }
            }
            let mr_main = self.meow_rect(false);
            let mr_copy = self.meow_rect(true);
            let hit_copy = self.meow_duplicated && !self.meow_trashed && mr_copy.contains(x, y);
            let hit_main = !self.meow_trashed && mr_main.contains(x, y);
            if hit_copy || hit_main {
                if btn == 1 {
                    self.meow_menu_open = Some((x.min(self.left_stage_w() - 150.0), y.min(self.h - 130.0)));
                    return;
                }
                if dbl_click {
                    self.meow_modal = 1;
                    return;
                }
                let ay = (y - self.header_h()).clamp(0.0, self.arena_h());
                let (bx, by) = if hit_copy { (self.copy_x, self.copy_y) } else { (self.meow_x, self.meow_y) };
                self.meow_selected = true;
                self.meow_drag_is_copy = hit_copy;
                self.meow_dragging = true;
                self.meow_drag_grabbed = false;
                self.meow_drag_start_ms = now_ms;
                self.meow_drag_off = (x - bx, ay - by);
                self.meow_moved_px = 0.0;
                return;
            }
            self.meow_selected = false;
            self.play_demo_mode = 0;
            self.play_demo_idx = None;
            let ay = (y - self.header_h()).clamp(0.0, self.arena_h());
            let (ycx, ycy) = self.yarn.center_2d();
            if btn == 0 && (x - ycx).hypot(ay - ycy) <= self.yarn.r + 18.0 {
                self.yarn_held = true;
                self.ctrl.pointer_move(x, ay, now_ms);
                self.ctrl.grab(self.yarn.r * 1.45 / 1.25, self.yarn.r * COS_E, None);
            } else {
                let side = if btn == 2 {
                    SwatSide::Both
                } else if btn == 1 || ctrl {
                    SwatSide::Right
                } else {
                    SwatSide::Left
                };
                self.ctrl.press(side, x, ay, now_ms);
            }
        } else if btn == 0 {
            let (stage, _, clips, play_pause, prev, next, scrub, spds, dirs, bones, strip) = self.sheet_rects();
            if stage.contains(x, y) {
                if dbl_click {
                    self.sheet_orbit_yaw = 0.0;
                }
                self.sheet_dragging = true;
                self.sheet_last_x = x;
                return;
            }
            if let Some(i) = clips.iter().position(|r| r.contains(x, y)) {
                self.sheet_clip = ClipId::ALL[i];
                self.sheet_phase = 0.0;
                self.sheet_playing = true;
                return;
            }
            if play_pause.contains(x, y) {
                self.sheet_playing = !self.sheet_playing;
                return;
            }
            if prev.contains(x, y) || next.contains(x, y) {
                let n = self.sheet_clip.meta().frames.max(1) as isize;
                self.sheet_playing = false;
                let cur = (self.sheet_phase * n as f32).round() as isize;
                let delta = if prev.contains(x, y) { -1 } else { 1 };
                self.sheet_phase = (cur + delta).rem_euclid(n) as f32 / n as f32;
                return;
            }
            if scrub.contains(x, y) {
                self.sheet_scrubber_dragging = true;
                self.sheet_playing = false;
                self.sheet_phase = ((x - scrub.x) / scrub.w.max(1.0)).clamp(0.0, 0.999);
                return;
            }
            if let Some(i) = spds.iter().position(|r| r.contains(x, y)) {
                self.sheet_speed = SPEEDS[i];
                return;
            }
            if let Some(i) = dirs.iter().position(|r| r.contains(x, y)) {
                self.sheet_dir_idx = i;
                self.sheet_base_yaw = COMPASS_DIRS[i].1;
                if i == 4 {
                    self.sheet_orbit_yaw = 0.0;
                }
                return;
            }
            if bones.contains(x, y) {
                self.sheet_bones = !self.sheet_bones;
                return;
            }
            if strip.contains(x, y) {
                let n_cells = self.sheet_clip.meta().frames.max(1).min(16);
                let cell = (((x - strip.x) / strip.w.max(1.0)) * n_cells as f32)
                    .floor()
                    .clamp(0.0, (n_cells - 1) as f32) as usize;
                self.sheet_playing = false;
                self.sheet_phase = cell as f32 / n_cells as f32;
            }
        }
    }

    pub fn on_mouse_up(&mut self, btn: u8, x: f32, y: f32, ctrl: bool, now_ms: f64) {
        self.ptr = (x, y);
        if btn == 0 {
            self.pressed = false;
            self.picker_drag = PickerDrag::None;
        }
        self.vol_dragging = false;
        self.sheet_dragging = false;
        self.sheet_scrubber_dragging = false;

        if self.meow_dragging {
            self.meow_dragging = false;
            if self.meow_drag_grabbed {
                self.meow_drag_grabbed = false;
                self.ctrl.drop();
            } else if self.meow_moved_px < 10.0 {
                let ay = (y - self.header_h()).clamp(0.0, self.arena_h());
                self.ctrl.press(if ctrl { SwatSide::Right } else { SwatSide::Left }, x, ay, now_ms);
                self.ctrl.meow((self.volume - 0.1).max(0.25));
            }
        }
        if self.yarn_held {
            self.yarn_held = false;
            self.ctrl.drop();
            self.yarn.release_throw();
        }
    }

    pub fn on_scroll(&mut self, dx: f32, dy: f32, now_ms: f64) {
        self.play_input_ms = now_ms;
        if is_update_locked() {
            return;
        }
        if self.drawer_open && self.drawer_rect().contains(self.ptr.0, self.ptr.1) {
            let (_, _, _, _, _, _, _, _, _, max_scroll) = self.drawer_layout();
            self.drawer_scroll = (self.drawer_scroll + dy * 0.45).clamp(0.0, max_scroll);
            return;
        }
        match self.tab {
            StudioTab::Play => {
                if self.vol_hover {
                    self.volume = (self.volume - dy * 0.002).clamp(0.0, 1.0);
                    self.sound_on = self.volume > 0.01;
                    self.pending_cmds.push(StudioCommand::SetVolume(self.volume));
                } else {
                    self.ctrl.scroll(dx, dy, now_ms);
                }
            }
            StudioTab::SpriteSheet => {
                self.sheet_orbit_yaw = (self.sheet_orbit_yaw + dx * 0.006 - dy * 0.006).rem_euclid(TAU);
            }
        }
    }

    fn trigger_dock(&mut self, idx: usize, now_ms: f64) {
        self.play_demo_idx = Some(idx);
        self.play_demo_timer = 0.0;
        self.play_demo_mode = 0;
        self.ctrl.set_loading(false);
        let aw = self.left_stage_w();
        let ah = self.arena_h();
        match idx {
            0 => {
                self.play_demo_mode = 1;
                self.play_demo_timer = 2.4;
            }
            1 => self.ctrl.press(SwatSide::Left, aw * 0.52, ah * 0.55, now_ms),
            2 => self.ctrl.press(SwatSide::Right, aw * 0.52, ah * 0.55, now_ms),
            3 => self.ctrl.press(SwatSide::Both, aw * 0.52, ah * 0.55, now_ms),
            4 => {
                self.play_demo_mode = 2;
                self.play_demo_timer = 2.4;
                self.yarn.push(460.0, 140.0, 190.0);
                self.ctrl.pointer_move(self.yarn.x, self.yarn.z * SIN_E, now_ms);
            }
            5 => {
                self.ctrl.set_loading(true);
                self.play_demo_mode = 3;
                self.play_demo_timer = 3.0;
            }
            6 => self.ctrl.scroll(0.0, -90.0, now_ms),
            7 => self.ctrl.meow(1.0),
            8 => self.ctrl.trigger(ClipId::Purr360),
            9 => self.ctrl.trigger(ClipId::SpinFall),
            10 => self.ctrl.trigger(ClipId::LieDown),
            _ => {}
        }
    }

    pub fn tick(&mut self, dt: f32, now_ms: f64, audio: &mut AudioEngine, active_audio: bool) {
        self.ensure_caches();
        if is_update_locked() {
            if active_audio {
                audio.update_loops(PetState::Idle, now_ms);
            }
            return;
        }
        if self.tab == StudioTab::Play {
            if self.meow_dragging && !self.meow_drag_grabbed && (now_ms - self.meow_drag_start_ms) >= 180.0 {
                self.meow_drag_grabbed = true;
                let ay = (self.ptr.1 - self.header_h()).clamp(0.0, self.arena_h());
                self.ctrl.pointer_move(self.ptr.0.min(self.left_stage_w()), ay, now_ms);
                self.ctrl.grab(16.0, 0.0, None);
            }
            if self.play_demo_timer > 0.0 {
                self.play_demo_timer -= dt;
                if self.play_demo_mode == 1 {
                    let aw = self.left_stage_w();
                    let ah = self.arena_h();
                    let a = (2.4 - self.play_demo_timer) * 2.8;
                    let px = aw * 0.5 + a.cos() * (aw * 0.24);
                    let py = ah * 0.5 + (a * 2.0).sin() * (ah * 0.16);
                    self.ctrl.pointer_move(px, py, now_ms);
                }
                if self.play_demo_timer <= 0.0 {
                    if self.play_demo_mode == 3 {
                        self.ctrl.set_loading(false);
                    }
                    self.play_demo_mode = 0;
                    self.play_demo_idx = None;
                }
            }
            let out = self.ctrl.update(dt, Some(now_ms));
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
                self.ripple = Some((
                    (hit.x - out.x) / out.scale,
                    (hit.y - out.y) / out.scale,
                    0.0,
                    if hit.side == SwatSide::Both { 1.4 } else { 1.0 },
                ));
            }
            if active_audio {
                audio.update_loops(out.state, now_ms);
            }
            self.yarn.interact_with_pet(&out, &mut self.prev_cat_pos, self.yarn_held, dt);
            if let Some(mut rp) = self.ripple {
                rp.2 += dt;
                self.ripple = if rp.2 >= 0.5 { None } else { Some(rp) };
            }
            if let Some(idx) = self.dock_hover_idx.or(self.play_demo_idx) {
                let dur = DOCK_SPECS[idx].1.meta().duration.max(0.35);
                self.dock_anim_phase = (self.dock_anim_phase + dt / dur).fract();
            }
        } else if self.sheet_playing {
            let dur = self.sheet_clip.meta().duration.max(0.2);
            self.sheet_phase = (self.sheet_phase + (dt * self.sheet_speed) / dur).fract();
        }
    }

    pub fn desired_hz(&self, now_ms: f64) -> f64 {
        if is_update_locked() {
            return 10.0;
        }
        match self.tab {
            StudioTab::SpriteSheet => {
                if self.sheet_playing || self.sheet_dragging || self.sheet_scrubber_dragging { 60.0 } else { 10.0 }
            }
            StudioTab::Play => {
                let out = self.ctrl.last_output.as_ref();
                let away = out.map_or(0.0, |o| o.away);
                let st = self.ctrl.last_state;
                let yarn_moving = self.yarn_held || self.yarn.vx.hypot(self.yarn.vz) > 4.0 || self.yarn.y > 0.5;
                let dock_anim = self.dock_hover_idx.is_some() || self.play_demo_idx.is_some();
                if self.play_demo_mode != 0
                    || dock_anim
                    || self.pressed
                    || self.vol_dragging
                    || self.picker_drag != PickerDrag::None
                    || (now_ms - self.play_input_ms) < 500.0
                    || yarn_moving
                    || self.meow_dragging
                    || self.ripple.is_some()
                    || away > 1.0
                {
                    60.0
                } else {
                    match st {
                        PetState::Sleep => 10.0,
                        PetState::Idle | PetState::Sit => 20.0,
                        _ => 60.0,
                    }
                }
            }
        }
    }

    fn compute_chrome_key(&self, desktop_paused: bool, cursor_replace: bool) -> u64 {
        let mut h = 0x517cc1b727220a95u64;
        #[inline]
        fn mix(h: &mut u64, v: u64) {
            *h ^= v;
            *h = h.wrapping_mul(0x100000001b3);
        }
        mix(&mut h, ((self.w.round() as u64) << 16) | (self.h.round() as u64));
        mix(&mut h, self.tab as u64);
        mix(&mut h, (self.appearance.species as u64) << 24 | ((self.appearance.coat_preset as u64) << 16) | ((self.appearance.eye_preset as u64) << 8) | (self.appearance.shading as u64));
        if let Some(c) = self.appearance.custom_coat_rgb {
            mix(&mut h, ((c[0] as u64) << 16) | ((c[1] as u64) << 8) | c[2] as u64 | (1 << 32));
        }
        if let Some(e) = self.appearance.custom_eye_rgb {
            mix(&mut h, ((e[0] as u64) << 16) | ((e[1] as u64) << 8) | e[2] as u64 | (1 << 33));
        }
        mix(&mut h, (self.drawer_open as u64) << 10 | ((self.drawer_cat as u64) << 4) | (self.all_moves_open as u64));
        mix(&mut h, (self.drawer_scroll.round() as u64) << 16 | ((self.coat_custom_open as u64) << 1) | (self.eye_custom_open as u64));
        mix(&mut h, ((self.coat_hue * 128.0).round() as u64) << 24 | ((self.coat_tone * 128.0).round() as u64) << 16 | ((self.eye_hue * 128.0).round() as u64) << 8 | ((self.eye_tone * 128.0).round() as u64));
        mix(&mut h, ((self.volume * 200.0).round() as u64) << 8 | (self.sound_on as u64));
        mix(&mut h, ((desktop_paused as u64) << 2) | (cursor_replace as u64));
        let upd_tag = match current_state() {
            UpdateState::Available { .. } => 1,
            UpdateState::Checking => 2,
            UpdateState::UpToDate(_) => 3,
            UpdateState::Idle => 4,
            UpdateState::Failed(_) => 5,
            UpdateState::Downloading { .. } => 6,
            UpdateState::Installing { .. } => 7,
        };
        mix(&mut h, upd_tag);
        if self.tab == StudioTab::Play {
            mix(&mut h, self.dock_hover_idx.map_or(99, |i| i as u64));
            mix(&mut h, self.play_demo_idx.map_or(99, |i| i as u64));
            mix(&mut h, (self.meow_x * 4.0) as u64);
            mix(&mut h, (self.meow_y * 4.0) as u64);
            mix(&mut h, (self.copy_x * 4.0) as u64);
            mix(&mut h, (self.copy_y * 4.0) as u64);
            let flags = (self.meow_selected as u64)
                | ((self.meow_drag_is_copy as u64) << 1)
                | ((self.meow_trashed as u64) << 2)
                | ((self.meow_renamed_purr as u64) << 3)
                | ((self.meow_duplicated as u64) << 4)
                | ((self.meow_modal as u64) << 5);
            mix(&mut h, flags);
            if let Some((mx, my)) = self.meow_menu_open {
                mix(&mut h, ((mx as u64) << 16) | (my as u64) | (1 << 40));
            }
        } else {
            mix(&mut h, self.sheet_clip as u64);
            mix(&mut h, (self.sheet_speed * 100.0).round() as u64);
            mix(&mut h, self.sheet_dir_idx as u64);
            mix(&mut h, self.sheet_playing as u64);
            mix(&mut h, self.sheet_bones as u64);
            let yaw = ((self.sheet_base_yaw + self.sheet_orbit_yaw) * 100.0).round() as i64 as u64;
            mix(&mut h, yaw);
        }
        h
    }

    pub fn needs_repaint(&mut self, desktop_paused: bool, cursor_replace: bool) -> bool {
        let w = self.w;
        let h = self.h;
        let ck = self.compute_chrome_key(desktop_paused, cursor_replace);
        let sig = if is_update_locked() {
            ck ^ 0xA55A_5AA5
        } else if self.tab == StudioTab::Play {
            let out = self.ctrl.last_output.as_ref().cloned().unwrap_or_else(|| self.ctrl.update(0.016, None));
            let hh = self.header_h();
            let ah = self.arena_h();
            let ripple_info = self.ripple.map(|r| (r.0, r.1, r.2 / 0.5, r.3));
            pack_appearance_frame_opts(&mut self.frame, self.appearance, &out.pose, out.scale, w, h, out.x, out.y + hh, ripple_info, false);
            let mut yu = self.yarn.pack_uniforms(w, ah, 0.0, 0.0);
            yu.vp_h = h;
            yu.center_y += hh;
            yu.ground_y += hh;
            for pt in &mut yu.tail_pts[..(yu.tail_count as usize).min(15)] {
                pt[1] += hh;
            }
            let dot_sig = if self.wants_hidden_os_cursor() || self.play_demo_mode == 1 {
                Some([self.ptr.0, self.ptr.1, 4.4, 2.5, 1.0, if self.pressed { 0.84 } else { 1.0 }, 0.18, 0.0])
            } else {
                None
            };
            ck ^ scene_signature(Some(&self.frame), dot_sig, Some(&yu))
        } else {
            ck ^ (((self.sheet_phase * 2048.0).round() as u64) << 12)
        };
        if sig == self.last_render_sig && self.last_render_sig != 0 {
            return false;
        }
        self.last_render_sig = sig;
        true
    }

    fn render_drawer(&self, buf: &mut [u8], stride_px: usize) {
        let paper = [0.965f32, 0.965, 0.953, 1.0];
        let track = [0.918f32, 0.918, 0.902, 1.0];
        let amber = [0.914f32, 0.710, 0.227, 1.0];
        let border = [0.83f32, 0.83, 0.81, 1.0];
        let ink = [0.09f32, 0.09, 0.09];
        let muted = [0.40f32, 0.40, 0.39];
        let (dr, close_r, cat_tabs, grid_r, shade_r, coat_btns, coat_pick, eye_btns, eye_pick, max_scroll) = self.drawer_layout();

        draw_rrect_bgra(buf, stride_px, dr.x, dr.y, dr.w, dr.h, 20.0, paper, 1.0, border);
        draw_text_bgra(buf, stride_px, "Choose your animal", dr.x + 16.0, dr.y + 16.0, 1.65, ink, 0, 240.0);
        draw_rrect_bgra(buf, stride_px, close_r.x, close_r.y, close_r.w, close_r.h, 13.0, track, 1.0, border);
        draw_text_bgra(buf, stride_px, "✕", close_r.x, close_r.y + 8.0, 1.35, ink, 1, close_r.w);

        // 5 category segmented control
        let tab_bar = RectF { x: dr.x + 14.0, y: dr.y + 44.0, w: dr.w - 28.0, h: 32.0 };
        draw_rrect_bgra(buf, stride_px, tab_bar.x, tab_bar.y, tab_bar.w, tab_bar.h, 16.0, track, 0.0, [0.0; 4]);
        for (i, r) in cat_tabs.iter().enumerate() {
            let cat = PetCategory::ALL[i];
            let active = cat == self.drawer_cat;
            if active {
                draw_rrect_bgra(buf, stride_px, r.x + 2.0, r.y, r.w - 4.0, r.h, 14.0, [1.0, 1.0, 1.0, 1.0], 0.0, [0.0; 4]);
            }
            let lbl = if cat == PetCategory::SmallPets { "Small" } else { cat.label() };
            draw_text_bgra(buf, stride_px, lbl, r.x, r.y + 9.0, 1.15, if active { ink } else { muted }, 1, r.w);
        }

        // Scrollable 3-column animal cards grid
        let sps = self.drawer_cat.species();
        for (idx, &sp) in sps.iter().enumerate() {
            let card = self.grid_card_rect(grid_r, idx);
            if card.y + 10.0 < grid_r.y || card.y + card.h - 10.0 > grid_r.y + grid_r.h {
                continue;
            }
            let selected = sp == self.appearance.species;
            let oval_col = if selected { amber } else { [0.87, 0.87, 0.85, 0.85] };
            draw_ellipse_bgra(buf, stride_px, card.x + card.w * 0.5, card.y + 46.0, 32.0, 11.0, oval_col, 0.0, [0.0; 4]);
            if let Some(thumb) = self.species_thumbs.get(sp as usize) {
                let tx = (card.x + (card.w - 76.0) * 0.5).round() as isize;
                let ty = (card.y + 2.0).round() as isize;
                blit_bgra(buf, stride_px, tx, ty, thumb, 76, 62);
            }
            draw_text_bgra(buf, stride_px, sp.short_label(), card.x, card.y + 62.0, 1.08, if selected { ink } else { muted }, 1, card.w);
        }
        if max_scroll > 1.0 {
            let frac = self.drawer_scroll / max_scroll;
            let th = (grid_r.h * 0.42).max(24.0);
            let ty = grid_r.y + frac * (grid_r.h - th);
            draw_rrect_bgra(buf, stride_px, dr.x + dr.w - 8.0, ty, 3.5, th, 1.75, [0.76, 0.76, 0.74, 0.9], 0.0, [0.0; 4]);
        }

        // Shading card + Pill switch
        draw_rrect_bgra(buf, stride_px, shade_r.x, shade_r.y, shade_r.w, shade_r.h, 14.0, track, 0.0, [0.0; 4]);
        draw_text_bgra(buf, stride_px, "Shading", shade_r.x + 14.0, shade_r.y + 10.0, 1.35, ink, 0, 160.0);
        draw_text_bgra(buf, stride_px, "Soft light and shadow", shade_r.x + 14.0, shade_r.y + 28.0, 1.1, muted, 0, 220.0);
        let sw_x = shade_r.x + shade_r.w - 58.0;
        let sw_y = shade_r.y + 12.0;
        let sw_col = if self.appearance.shading { amber } else { [0.78, 0.78, 0.75, 1.0] };
        draw_rrect_bgra(buf, stride_px, sw_x, sw_y, 44.0, 24.0, 12.0, sw_col, 0.0, [0.0; 4]);
        let kx = if self.appearance.shading { sw_x + 32.0 } else { sw_x + 12.0 };
        draw_ellipse_bgra(buf, stride_px, kx, sw_y + 12.0, 8.5, 8.5, [0.07, 0.07, 0.07, 1.0], 0.0, [0.0; 4]);

        // Coat swatches section
        let presets = self.appearance.species.coat_presets();
        let coat_title = format!("{} colours", self.appearance.species.short_label());
        draw_text_bgra(buf, stride_px, &coat_title, dr.x + 14.0, shade_r.y + shade_r.h + 10.0, 1.25, ink, 0, 260.0);
        for &(tag, r) in &coat_btns {
            let is_custom = tag == 255;
            let active = if is_custom {
                self.appearance.custom_coat_rgb.is_some() || self.coat_custom_open
            } else {
                self.appearance.custom_coat_rgb.is_none() && self.appearance.coat_preset == tag
            };
            let bg_p = if active { amber } else { [0.99, 0.99, 0.98, 1.0] };
            draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 13.5, bg_p, 1.0, if active { [0.85, 0.64, 0.16, 1.0] } else { border });
            if is_custom {
                blit_bgra(buf, stride_px, (r.x + 8.0) as isize, (r.y + 5.5) as isize, &self.rainbow_dot_img, 16, 16);
                draw_text_bgra(buf, stride_px, "Custom", r.x + 30.0, r.y + 9.0, 1.15, ink, 0, r.w - 34.0);
            } else {
                let pr = presets[tag as usize];
                let rgb = [((pr.hex >> 16) & 0xFF) as f32 / 255.0, ((pr.hex >> 8) & 0xFF) as f32 / 255.0, (pr.hex & 0xFF) as f32 / 255.0, 1.0];
                draw_ellipse_bgra(buf, stride_px, r.x + 15.0, r.y + 13.5, 7.5, 7.5, rgb, 1.0, [0.75, 0.75, 0.73, 1.0]);
                draw_text_bgra(buf, stride_px, pr.name, r.x + 28.0, r.y + 9.0, 1.15, ink, 0, r.w - 32.0);
            }
        }
        if let Some((hr, tr)) = coat_pick {
            draw_hue_bar_bgra(buf, stride_px, hr.x, hr.y, hr.w, hr.h, self.coat_hue);
            draw_tone_bar_bgra(buf, stride_px, tr.x, tr.y, tr.w, tr.h, self.coat_hue, self.coat_tone);
        }

        // Eye ring swatches section
        let eye_hdr_y = eye_btns.first().map_or(shade_r.y + 140.0, |p| p.1.y - 18.0);
        draw_text_bgra(buf, stride_px, "Eye ring colours", dr.x + 14.0, eye_hdr_y, 1.25, ink, 0, 220.0);
        for &(tag, r) in &eye_btns {
            let is_custom = tag == 255;
            let active = if is_custom {
                self.appearance.custom_eye_rgb.is_some() || self.eye_custom_open
            } else {
                self.appearance.custom_eye_rgb.is_none() && self.appearance.eye_preset == tag
            };
            let bg_p = if active { amber } else { [0.99, 0.99, 0.98, 1.0] };
            draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 13.5, bg_p, 1.0, if active { [0.85, 0.64, 0.16, 1.0] } else { border });
            if is_custom {
                blit_bgra(buf, stride_px, (r.x + 8.0) as isize, (r.y + 5.5) as isize, &self.rainbow_dot_img, 16, 16);
                draw_text_bgra(buf, stride_px, "Custom", r.x + 30.0, r.y + 9.0, 1.15, ink, 0, r.w - 34.0);
            } else {
                let pr = EYE_PRESETS[tag as usize];
                let hex = pr.hex.unwrap_or_else(|| self.appearance.species.default_eye_hex());
                let rgb = [((hex >> 16) & 0xFF) as f32 / 255.0, ((hex >> 8) & 0xFF) as f32 / 255.0, (hex & 0xFF) as f32 / 255.0, 1.0];
                draw_ellipse_bgra(buf, stride_px, r.x + 15.0, r.y + 13.5, 7.5, 7.5, rgb, 1.0, [0.75, 0.75, 0.73, 1.0]);
                draw_text_bgra(buf, stride_px, pr.name, r.x + 28.0, r.y + 9.0, 1.15, ink, 0, r.w - 32.0);
            }
        }
        if let Some((hr, tr)) = eye_pick {
            draw_hue_bar_bgra(buf, stride_px, hr.x, hr.y, hr.w, hr.h, self.eye_hue);
            draw_tone_bar_bgra(buf, stride_px, tr.x, tr.y, tr.w, tr.h, self.eye_hue, self.eye_tone);
        }
    }

    pub fn render_bgra(&mut self, buf: &mut [u8], stride_px: usize, desktop_paused: bool, cursor_replace: bool) {
        self.ensure_caches();
        let w = self.w;
        let h = self.h;
        let bg = [0.918, 0.918, 0.918, 1.0];
        let paper = [0.965, 0.965, 0.953, 1.0];
        let amber = [0.914, 0.710, 0.227, 1.0];
        let border = [0.83, 0.83, 0.81, 1.0];
        let ink = [0.09, 0.09, 0.09];
        let muted = [0.35, 0.35, 0.35];

        let w_u = stride_px;
        let h_u = (buf.len() / (w_u.max(1) * 4)).min(h.round() as usize);
        let can_cache = stride_px > 0 && (stride_px as f32 - w).abs() < 1.5 && buf.len() >= w_u * h_u * 4;
        let ckey = self.compute_chrome_key(desktop_paused, cursor_replace);
        if !can_cache || self.chrome_key != ckey || self.chrome_cache.len() != w_u * h_u * 4 {
            fill_rect_bgra(buf, stride_px, 0.0, 0.0, w, h, bg);

            // Header
            blit_bgra(buf, stride_px, 18, 17, &self.logo_img, 32, 32);
            draw_text_bgra(buf, stride_px, "Pet cursor", 54.0, 26.0, 1.85, ink, 0, 102.0);
            let (play_r, sheet_r, drawer_r, desk_r, repl_r, coffee_r, upd_r, sound_r) = self.header_rects();

            let paint_tab = |buf: &mut [u8], r: RectF, label: &str, active: bool| {
                let c = if active { paper } else { [0.918, 0.918, 0.910, 0.85] };
                draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 16.0, c, 1.0, border);
                draw_text_bgra(buf, stride_px, label, r.x, r.y + 11.0, 1.45, if active { ink } else { muted }, 1, r.w);
            };
            paint_tab(buf, play_r, "Play", self.tab == StudioTab::Play);
            paint_tab(buf, sheet_r, "Sprite sheet", self.tab == StudioTab::SpriteSheet);

            let paint_amber = |buf: &mut [u8], r: RectF, label: &str, active: bool| {
                let c = if active { amber } else { paper };
                draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 16.0, c, 1.0, if active { [0.85, 0.64, 0.16, 1.0] } else { border });
                draw_text_bgra(buf, stride_px, label, r.x, r.y + 11.0, 1.32, ink, 1, r.w);
            };
            paint_amber(buf, drawer_r, self.appearance.species.short_label(), self.drawer_open);
            paint_amber(buf, desk_r, if desktop_paused { "Desktop: Off" } else { "Desktop: On" }, !desktop_paused);
            paint_amber(buf, repl_r, if cursor_replace { "Pointer: Dot" } else { "Pointer: Arrow" }, cursor_replace);

            // Signature Buy me a coffee yellow pill + cup vector
            draw_rrect_bgra(buf, stride_px, coffee_r.x, coffee_r.y, coffee_r.w, coffee_r.h, 16.0, [1.0, 0.867, 0.0, 1.0], 1.0, [0.85, 0.71, 0.0, 1.0]);
            blit_bgra(buf, stride_px, (coffee_r.x + 11.0) as isize, (coffee_r.y + 4.0) as isize, &self.coffee_cup_img, 18, 24);
            draw_text_bgra(buf, stride_px, "Buy me a coffee", coffee_r.x + 31.0, coffee_r.y + 11.0, 1.25, [0.051, 0.047, 0.133], 0, coffee_r.w - 36.0);

            match current_state() {
                UpdateState::Available { .. } => paint_amber(buf, upd_r, "Update!", true),
                UpdateState::Checking => paint_amber(buf, upd_r, "Check...", false),
                UpdateState::Downloading { .. } => paint_amber(buf, upd_r, "Getting...", true),
                UpdateState::Installing { .. } => paint_amber(buf, upd_r, "Restart...", true),
                UpdateState::UpToDate(_) => paint_amber(buf, upd_r, &format!("v{APP_VERSION}"), false),
                UpdateState::Idle | UpdateState::Failed(_) => paint_amber(buf, upd_r, "Update", false),
            }
            draw_rrect_bgra(buf, stride_px, sound_r.x, sound_r.y, sound_r.w, sound_r.h, 16.0, paper, 1.0, border);
            draw_text_bgra(buf, stride_px, if self.sound_on { "On" } else { "Off" }, sound_r.x, sound_r.y + 11.0, 1.25, ink, 1, sound_r.w);

            if self.tab == StudioTab::Play {
                let lw = self.left_stage_w();
                let vr = self.vol_rect();
                draw_rrect_bgra(buf, stride_px, vr.x, vr.y, vr.w, vr.h, 20.0, paper, 1.0, border);
                let track_h = 170.0;
                draw_rrect_bgra(buf, stride_px, vr.x + 17.5, vr.y + 16.0, 5.0, track_h, 2.5, [0.84, 0.84, 0.81, 1.0], 0.0, [0.0; 4]);
                let v = if self.sound_on { self.volume.clamp(0.0, 1.0) } else { 0.0 };
                let fh = (track_h * v).max(3.0);
                draw_rrect_bgra(buf, stride_px, vr.x + 17.5, vr.y + 186.0 - fh, 5.0, fh, 2.5, [0.10, 0.10, 0.10, 1.0], 0.0, [0.0; 4]);
                let ky = vr.y + 16.0 + track_h * (1.0 - v);
                draw_ellipse_bgra(buf, stride_px, vr.x + 20.0, ky, 7.0, 7.0, [0.10, 0.10, 0.10, 1.0], 2.0, paper);
                draw_text_bgra(buf, stride_px, if self.sound_on { "Vol" } else { "Mute" }, vr.x, vr.y + 202.0, 1.2, ink, 1, vr.w);

                // Warm amber showcase mat behind play pet
                let mat_cx = lw * 0.45;
                let mat_cy = self.header_h() + self.arena_h() * 0.56;
                draw_ellipse_bgra(buf, stride_px, mat_cx, mat_cy, (lw * 0.25).min(175.0), (lw * 0.095).min(68.0), amber, 0.0, [0.0; 4]);

                // meow.txt card
                let draw_doc = |buf: &mut [u8], r: RectF, label: &str, sel: bool| {
                    let fill = if sel { [0.90, 0.94, 0.99, 1.0] } else { [0.985, 0.985, 0.975, 1.0] };
                    let bd = if sel { [0.22, 0.50, 0.94, 1.0] } else { border };
                    draw_rrect_bgra(buf, stride_px, r.x + 13.0, r.y + 4.0, 46.0, 54.0, 7.0, fill, if sel { 1.5 } else { 1.0 }, bd);
                    draw_text_bgra(buf, stride_px, "TXT", r.x + 13.0, r.y + 25.0, 1.4, [0.48, 0.48, 0.48], 1, 46.0);
                    draw_text_bgra(buf, stride_px, label, r.x, r.y + 64.0, 1.25, ink, 1, r.w);
                };
                if !self.meow_trashed {
                    let nm = if self.meow_renamed_purr { "purr.txt" } else { "meow.txt" };
                    draw_doc(buf, self.meow_rect(false), nm, self.meow_selected && !self.meow_drag_is_copy);
                    if self.meow_duplicated {
                        draw_doc(buf, self.meow_rect(true), "meow copy.txt", self.meow_selected && self.meow_drag_is_copy);
                    }
                } else {
                    paint_amber(buf, self.restore_rect(), "Restore meow.txt", true);
                }

                // Bottom actions (2x2 signature Click / Scroll / Rest / Volume keys OR All 11 moves toggle)
                if self.all_moves_open {
                    let (docks, toggle) = self.dock_all_rects();
                    for (i, r) in docks.iter().enumerate() {
                        let active = self.play_demo_idx == Some(i);
                        let hover = self.dock_hover_idx == Some(i);
                        if active || hover {
                            let hc = if active { amber } else { [0.84, 0.84, 0.81, 0.88] };
                            draw_rrect_bgra(buf, stride_px, r.x + (r.w - 48.0) * 0.5, r.y + 44.0, 48.0, 16.0, 8.0, hc, 0.0, [0.0; 4]);
                        }
                        blit_bgra(buf, stride_px, (r.x + (r.w - 68.0) * 0.5) as isize, r.y as isize, &self.dock_thumbs[i], 68, 56);
                        draw_text_bgra(buf, stride_px, DOCK_SPECS[i].0, r.x, r.y + 66.0, 1.05, if active || hover { ink } else { muted }, 1, r.w);
                    }
                    paint_tab(buf, toggle, "2x2 view", false);
                } else {
                    let (cards, more) = self.dock_2x2_rects();
                    for (ci, &(label, full_idx, _, _)) in FEATURED_DOCK.iter().enumerate() {
                        let r = cards[ci];
                        let active = self.play_demo_idx == Some(full_idx);
                        let hover = self.dock_hover_idx == Some(full_idx);
                        if active || hover {
                            let hc = if active { amber } else { [0.84, 0.84, 0.81, 0.88] };
                            draw_rrect_bgra(buf, stride_px, r.x + (r.w - 62.0) * 0.5, r.y + 32.0, 62.0, 16.0, 8.0, hc, 0.0, [0.0; 4]);
                        }
                        blit_bgra(buf, stride_px, (r.x + (r.w - 68.0) * 0.5) as isize, (r.y - 4.0) as isize, &self.dock_thumbs[full_idx], 68, 56);
                        draw_text_bgra(buf, stride_px, label, r.x, r.y + 49.0, 1.25, if active || hover { ink } else { muted }, 1, r.w);
                    }
                    paint_tab(buf, more, "All moves", false);
                }

                if self.meow_modal != 0 {
                    let (mr, cr) = self.modal_rect();
                    draw_rrect_bgra(buf, stride_px, mr.x, mr.y, mr.w, mr.h, 14.0, paper, 1.0, border);
                    let nm = if self.meow_renamed_purr { "purr.txt" } else { "meow.txt" };
                    let title = if self.meow_modal == 1 { nm.to_string() } else { format!("{nm} Info") };
                    draw_text_bgra(buf, stride_px, &title, mr.x + 16.0, mr.y + 16.0, 1.7, ink, 0, 240.0);
                    draw_rrect_bgra(buf, stride_px, cr.x, cr.y, cr.w, cr.h, 12.0, [0.91, 0.91, 0.89, 1.0], 1.0, border);
                    draw_text_bgra(buf, stride_px, "✕", cr.x, cr.y + 7.0, 1.4, ink, 1, cr.w);
                    if self.meow_modal == 1 {
                        draw_text_bgra(buf, stride_px, "meow.", mr.x + 16.0, mr.y + 54.0, 1.5, [0.22, 0.22, 0.22], 0, 280.0);
                        draw_text_bgra(buf, stride_px, "meow meow meow...", mr.x + 16.0, mr.y + 76.0, 1.5, [0.22, 0.22, 0.22], 0, 280.0);
                    } else {
                        draw_text_bgra(buf, stride_px, "Kind: Plain Text Document", mr.x + 16.0, mr.y + 54.0, 1.4, [0.22, 0.22, 0.22], 0, 280.0);
                        draw_text_bgra(buf, stride_px, "Size: 34 bytes on disk", mr.x + 16.0, mr.y + 76.0, 1.4, [0.22, 0.22, 0.22], 0, 280.0);
                    }
                }
                if let Some((mx, my)) = self.meow_menu_open {
                    draw_rrect_bgra(buf, stride_px, mx, my, 140.0, 120.0, 8.0, paper, 1.0, border);
                    for (k, lbl) in ["Open", "Get Info", "Duplicate", "Rename", "Move to Trash"].iter().enumerate() {
                        draw_text_bgra(buf, stride_px, lbl, mx + 12.0, my + 8.0 + k as f32 * 22.0, 1.4, ink, 0, 120.0);
                    }
                }
            } else {
                let (stage, insp, clips, play_pause, prev, next, _scrub, spds, dirs, bones, strip) = self.sheet_rects();
                draw_rrect_bgra(buf, stride_px, stage.x, stage.y, stage.w, stage.h, 18.0, [0.955, 0.955, 0.945, 1.0], 1.0, border);
                draw_rrect_bgra(buf, stride_px, insp.x, insp.y, insp.w, insp.h, 18.0, paper, 1.0, border);
                draw_rrect_bgra(buf, stride_px, strip.x, strip.y, strip.w, strip.h, 16.0, paper, 1.0, border);

                let yaw = self.sheet_base_yaw + self.sheet_orbit_yaw;
                let disc_cx = stage.x + stage.w * 0.5;
                let disc_cy = stage.y + stage.h * 0.68;
                let disc_rx = (stage.w * 0.24).min(120.0);
                let disc_ry = disc_rx * 0.38;
                draw_ellipse_bgra(buf, stride_px, disc_cx, disc_cy, disc_rx, disc_ry, [0.895, 0.895, 0.875, 0.65], 1.0, border);
                let nearest_dot = ((yaw.rem_euclid(TAU) / TAU) * 8.0).round() as usize % 8;
                for i in 0..8 {
                    let ang = (i as f32 / 8.0) * TAU;
                    let dx = disc_cx + ang.sin() * (disc_rx + 14.0);
                    let dy = disc_cy + ang.cos() * (disc_ry + 10.0);
                    draw_ellipse_bgra(buf, stride_px, dx, dy, 4.0, 4.0, if i == nearest_dot { amber } else { [0.75, 0.75, 0.72, 1.0] }, 0.0, [0.0; 4]);
                }
                draw_text_bgra(buf, stride_px, "Drag to turn - Double-click to reset", stage.x, stage.y + stage.h - 24.0, 1.2, [0.55, 0.55, 0.53], 1, stage.w);

                let animal = self.appearance.species.animal();
                for (i, r) in clips.iter().enumerate() {
                    let c = ClipId::ALL[i];
                    let active = c == self.sheet_clip;
                    draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 9.0, if active { amber } else { paper }, 1.0, border);
                    draw_text_bgra(buf, stride_px, c.sheet_label(animal), r.x, r.y + 8.0, 1.08, ink, 1, r.w);
                }
                draw_rrect_bgra(buf, stride_px, play_pause.x, play_pause.y, play_pause.w, play_pause.h, 10.0, if self.sheet_playing { amber } else { paper }, 1.0, border);
                draw_text_bgra(buf, stride_px, if self.sheet_playing { "⏸ Pause" } else { "▶ Play" }, play_pause.x, play_pause.y + 8.0, 1.2, ink, 1, play_pause.w);
                draw_rrect_bgra(buf, stride_px, prev.x, prev.y, prev.w, prev.h, 9.0, paper, 1.0, border);
                draw_text_bgra(buf, stride_px, "‹", prev.x, prev.y + 8.0, 1.35, ink, 1, prev.w);
                draw_rrect_bgra(buf, stride_px, next.x, next.y, next.w, next.h, 9.0, paper, 1.0, border);
                draw_text_bgra(buf, stride_px, "›", next.x, next.y + 8.0, 1.35, ink, 1, next.w);

                for (i, r) in spds.iter().enumerate() {
                    let active = (self.sheet_speed - SPEEDS[i]).abs() < 0.05;
                    let txt = if (SPEEDS[i] - 1.0).abs() < 0.01 { "1x".to_string() } else { format!("{}x", SPEEDS[i]) };
                    draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 9.0, if active { amber } else { paper }, 1.0, border);
                    draw_text_bgra(buf, stride_px, &txt, r.x, r.y + 7.0, 1.15, ink, 1, r.w);
                }
                for (i, r) in dirs.iter().enumerate() {
                    let active = self.sheet_dir_idx == i;
                    draw_rrect_bgra(buf, stride_px, r.x, r.y, r.w, r.h, 8.0, if active { amber } else { paper }, 1.0, border);
                    draw_text_bgra(buf, stride_px, COMPASS_DIRS[i].0, r.x, r.y + 7.0, 1.3, ink, 1, r.w);
                }
                draw_rrect_bgra(buf, stride_px, bones.x, bones.y, bones.w, bones.h, 10.0, if self.sheet_bones { amber } else { paper }, 1.0, border);
                draw_text_bgra(buf, stride_px, "Show bones", bones.x, bones.y + 8.0, 1.2, ink, 1, bones.w);

                let n_frames = self.sheet_clip.meta().frames.max(1);
                let n_cells = n_frames.min(16);
                let sw_u = strip.w.round().max(16.0) as usize;
                let sh_u = strip.h.round().max(16.0) as usize;
                let cell_w = strip.w / n_cells as f32;
                let key = (
                    self.appearance,
                    self.sheet_clip,
                    (yaw * 100.0).round() as i32,
                    self.sheet_bones,
                    sw_u as i32,
                    sh_u as i32,
                );
                if self.cached_strip_key != Some(key) || self.strip_cache.len() != sw_u * sh_u * 4 {
                    self.cached_strip_key = Some(key);
                    self.strip_cache_dims = (sw_u, sh_u);
                    self.strip_cache.resize(sw_u * sh_u * 4, 0);
                    let f_scale = (strip.h / 165.0).clamp(0.40, 0.56);
                    let mut pet_draws: Vec<(&GpuFrame, [f32; 4])> = Vec::with_capacity(n_cells);
                    for i in 0..n_cells {
                        let ph = i as f32 / n_cells as f32;
                        let mut p = eval_clip(self.appearance.species.animal(), self.sheet_clip, ph, yaw);
                        p.root.yaw += yaw;
                        if self.sheet_clip == ClipId::Meow {
                            p.fx.loud = 1.0;
                        }
                        pack_appearance_frame_opts(
                            &mut self.strip_frames[i],
                            self.appearance,
                            &p,
                            f_scale,
                            sw_u as f32,
                            sh_u as f32,
                            cell_w * (i as f32 + 0.5),
                            strip.h * 0.68,
                            None,
                            self.sheet_bones,
                        );
                    }
                    for i in 0..n_cells {
                        let x0 = cell_w * i as f32;
                        pet_draws.push((&self.strip_frames[i], [x0, 0.0, x0 + cell_w, strip.h]));
                    }
                    render_scene_bgra(&mut self.strip_cache, sw_u, sw_u as f32, sh_u as f32, 1.0, Some([0.0; 4]), &[], &pet_draws, None);
                }
                blit_bgra(buf, stride_px, strip.x as isize, strip.y as isize, &self.strip_cache, self.strip_cache_dims.0, self.strip_cache_dims.1);
            }

            if self.drawer_open {
                self.render_drawer(buf, stride_px);
            }

            if can_cache {
                self.chrome_key = ckey;
                let nbytes = w_u * h_u * 4;
                self.chrome_cache.resize(nbytes, 0);
                self.chrome_cache.copy_from_slice(&buf[..nbytes]);
            }
        } else {
            let nbytes = self.chrome_cache.len();
            buf[..nbytes].copy_from_slice(&self.chrome_cache);
        }

        if self.tab == StudioTab::Play {
            let out = self.ctrl.last_output.as_ref().cloned().unwrap_or_else(|| self.ctrl.update(0.016, None));
            let hh = self.header_h();
            let ah = self.arena_h();
            let ripple_info = self.ripple.map(|r| (r.0, r.1, r.2 / 0.5, r.3));
            pack_appearance_frame_opts(&mut self.frame, self.appearance, &out.pose, out.scale, w, h, out.x, out.y + hh, ripple_info, false);
            let mut yu = self.yarn.pack_uniforms(w, ah, 0.0, 0.0);
            yu.vp_h = h;
            yu.center_y += hh;
            yu.ground_y += hh;
            for pt in &mut yu.tail_pts[..(yu.tail_count as usize).min(15)] {
                pt[1] += hh;
            }
            let prect = pet_tight_rect(&self.frame, w, h);
            let yrect = yarn_tight_rect(&yu, w, h);
            let dot = if self.wants_hidden_os_cursor() || self.play_demo_mode == 1 {
                Some(GpuDotUniforms {
                    geom: [self.ptr.0, self.ptr.1, 4.4, 2.5],
                    opts: [1.0, if self.pressed { 0.84 } else { 1.0 }, 0.18, 0.0],
                })
            } else {
                None
            };
            render_scene_bgra(buf, stride_px, w, h, 1.0, None, &[(&yu, yrect)], &[(&self.frame, prect)], dot.as_ref());
        } else {
            let (stage, insp, _clips, play_pause, _prev, _next, scrub, _spds, _dirs, _bones, strip) = self.sheet_rects();
            let yaw = self.sheet_base_yaw + self.sheet_orbit_yaw;
            let disc_cx = stage.x + stage.w * 0.5;
            let disc_cy = stage.y + stage.h * 0.68;

            let mut pose = eval_clip(self.appearance.species.animal(), self.sheet_clip, self.sheet_phase, yaw);
            pose.root.yaw += yaw;
            if self.sheet_clip == ClipId::Meow {
                pose.fx.loud = 1.0;
                pose.fx.boil = 1.0;
            }
            let scale = (h / 340.0).clamp(1.3, 2.1);
            pack_appearance_frame_opts(&mut self.frame, self.appearance, &pose, scale, w, h, disc_cx, disc_cy, None, self.sheet_bones);
            let prect = pet_tight_rect(&self.frame, w, h);
            render_scene_bgra(buf, stride_px, w, h, 1.0, None, &[], &[(&self.frame, prect)], None);

            let n_frames = self.sheet_clip.meta().frames.max(1);
            let frame_num = ((self.sheet_phase * n_frames as f32).floor() as usize).min(n_frames - 1) + 1;
            draw_text_bgra(buf, stride_px, &format!("Frame {frame_num} of {n_frames}"), insp.x + 162.0, play_pause.y + 8.0, 1.15, ink, 0, 145.0);
            draw_rrect_bgra(buf, stride_px, scrub.x, scrub.y + 6.0, scrub.w, 6.0, 3.0, [0.81, 0.81, 0.79, 1.0], 0.0, [0.0; 4]);
            let kx = scrub.x + scrub.w * self.sheet_phase;
            draw_ellipse_bgra(buf, stride_px, kx, scrub.y + 9.0, 8.0, 8.0, [0.05, 0.05, 0.05, 1.0], 2.0, paper);

            let n_cells = n_frames.min(16);
            let cell_w = strip.w / n_cells as f32;
            let act_idx = ((self.sheet_phase * n_cells as f32).floor() as usize).min(n_cells - 1);
            draw_rrect_bgra(
                buf,
                stride_px,
                strip.x + act_idx as f32 * cell_w + 3.0,
                strip.y + 3.0,
                (cell_w - 6.0).max(14.0),
                strip.h - 6.0,
                9.0,
                [0.914, 0.710, 0.227, 0.14],
                2.0,
                amber,
            );
        }

        // Online-only Mandatory Update Lock Overlay
        if is_update_locked() {
            fill_rect_bgra(buf, stride_px, 0.0, 0.0, w, h, [0.08, 0.08, 0.08, 0.45]);
            let (mr, pri, sec) = self.update_lock_rects();
            draw_rrect_bgra(buf, stride_px, mr.x, mr.y, mr.w, mr.h, 22.0, paper, 1.5, border);
            let (title, body, btn_lbl) = match current_state() {
                UpdateState::Available { version, .. } => (
                    format!("Update Required: v{version}"),
                    format!("A new Pet cursor update (v{version}) is available online (yours: v{APP_VERSION}).\nUpdate to continue."),
                    format!("Install v{version} & Restart"),
                ),
                UpdateState::Downloading { version } => (
                    format!("Downloading v{version}..."),
                    "Fetching latest Pet cursor package in the background...".to_string(),
                    "Downloading...".to_string(),
                ),
                UpdateState::Installing { version } => (
                    format!("Installing v{version}..."),
                    "Applying update and restarting Pet cursor automatically...".to_string(),
                    "Restarting...".to_string(),
                ),
                _ => ("Update Required".to_string(), "Please update Pet cursor.".to_string(), "Update".to_string()),
            };
            draw_text_bgra(buf, stride_px, &title, mr.x + 28.0, mr.y + 28.0, 2.0, ink, 0, mr.w - 56.0);
            for (li, line) in body.lines().enumerate() {
                draw_text_bgra(buf, stride_px, line, mr.x + 28.0, mr.y + 72.0 + li as f32 * 24.0, 1.35, muted, 0, mr.w - 56.0);
            }
            draw_rrect_bgra(buf, stride_px, pri.x, pri.y, pri.w, pri.h, 19.0, amber, 1.0, [0.85, 0.64, 0.16, 1.0]);
            draw_text_bgra(buf, stride_px, &btn_lbl, pri.x, pri.y + 13.0, 1.35, ink, 1, pri.w);
            draw_rrect_bgra(buf, stride_px, sec.x, sec.y, sec.w, sec.h, 19.0, [0.92, 0.92, 0.91, 1.0], 1.0, border);
            draw_text_bgra(buf, stride_px, "Download Page", sec.x, sec.y + 13.0, 1.3, ink, 1, sec.w);
        }
    }
}
