use crate::clips::{
    apply_scream, eval_clip, meow_at, rise_at_wake, sit_at_lie_down, stretch_at, ClipId, HIT_T,
    MEOW_DOWN, MEOW_UP, REACH_Z,
};
use crate::math::{
    clamp, frac, mix, quintic_hermite, smoothstep, soft_cap, wrap_angle, DEG, SIN_E, TAU,
};
use crate::pose::{
    AnimalKind, CoatId, PetAppearance, Pose, CH_ROOT_YAW, CH_TAIL_END, CH_TAIL_START, IS_ANGLE_CH,
    N_CHANNELS,
};
use std::collections::VecDeque;
use std::f32::consts::PI;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SwatSide {
    Left,
    Right,
    Both,
}

impl SwatSide {
    fn clip(self) -> ClipId {
        match self {
            SwatSide::Left => ClipId::PawLeft,
            SwatSide::Right => ClipId::PawRight,
            SwatSide::Both => ClipId::PawBoth,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PetState {
    Idle,
    Walk,
    Run,
    Sit,
    Loading,
    LieDown,
    Sleep,
    Wake,
    PawLeft,
    PawRight,
    PawBoth,
    SpinFall,
    Purr360,
    Stretch,
    Meow,
    Roll,
}

impl PetState {
    fn from_clip(c: ClipId) -> Self {
        match c {
            ClipId::Idle => PetState::Idle,
            ClipId::Walk => PetState::Walk,
            ClipId::Run => PetState::Run,
            ClipId::Sit => PetState::Sit,
            ClipId::Loading => PetState::Loading,
            ClipId::LieDown => PetState::LieDown,
            ClipId::Sleep => PetState::Sleep,
            ClipId::Wake => PetState::Wake,
            ClipId::PawLeft => PetState::PawLeft,
            ClipId::PawRight => PetState::PawRight,
            ClipId::PawBoth => PetState::PawBoth,
            ClipId::SpinFall => PetState::SpinFall,
            ClipId::Purr360 => PetState::Purr360,
            ClipId::Stretch => PetState::Stretch,
            ClipId::Meow => PetState::Meow,
            ClipId::Roll => PetState::Roll,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct HitEvent {
    pub side: SwatSide,
    pub x: f32,
    pub y: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct GripInfo {
    pub x: f32,
    pub y: f32,
    pub g: f32,
}

#[derive(Clone, Debug)]
pub struct ControllerOutput {
    pub pose: Pose,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub state: PetState,
    pub hotspot_x: f32,
    pub hotspot_y: f32,
    pub grip: Option<GripInfo>,
    pub away: f32,
    pub state_change: Option<(PetState, PetState)>,
    pub hit: Option<HitEvent>,
    pub meow_event: Option<f32>,
    pub offscreen: bool,
}

#[derive(Copy, Clone, Debug)]
struct MediaRetreat {
    end_x: f32,
    end_z: f32,
    lure_x: f32,
    lure_z: f32,
    sx: f32,
    sy: f32,
    sw: f32,
    sh: f32,
    side_right: bool,
    offscreen: bool,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct MediaRetreatTracker {
    pub active: bool,
    last_input_ms: f64,
    anchor: (f32, f32),
    have_ptr: bool,
    wake_grace_until_ms: f64,
    cursor_hidden_since_ms: Option<f64>,
    media_idle_since_ms: Option<f64>,
}

impl MediaRetreatTracker {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shared cross-platform state machine matching OS cursor-hide and fullscreen video timing.
    pub fn update(
        &mut self,
        ptr_x: f32,
        ptr_y: f32,
        button_or_scroll_active: bool,
        external_desktop: bool,
        player_cursor_hidden: bool,
        media_playback_active: bool,
        now_ms: f64,
    ) -> bool {
        if !self.have_ptr {
            self.have_ptr = true;
            self.anchor = (ptr_x, ptr_y);
            self.last_input_ms = now_ms;
        }
        let moved = (ptr_x - self.anchor.0).hypot(ptr_y - self.anchor.1);
        let wake_thresh = if self.active { 4.5 } else { 2.0 };
        if moved >= wake_thresh || button_or_scroll_active {
            self.anchor = (ptr_x, ptr_y);
            self.last_input_ms = now_ms;
            self.cursor_hidden_since_ms = None;
            self.media_idle_since_ms = None;
            if self.active {
                self.active = false;
                self.wake_grace_until_ms = now_ms + 1400.0;
                return false;
            }
            self.wake_grace_until_ms = self.wake_grace_until_ms.max(now_ms + 300.0);
        }

        if !external_desktop {
            self.active = false;
            self.cursor_hidden_since_ms = None;
            self.media_idle_since_ms = None;
            return false;
        }

        if player_cursor_hidden {
            self.cursor_hidden_since_ms.get_or_insert(now_ms);
        } else {
            self.cursor_hidden_since_ms = None;
        }
        if media_playback_active {
            self.media_idle_since_ms.get_or_insert(now_ms);
        } else {
            self.media_idle_since_ms = None;
        }

        if self.active {
            if !player_cursor_hidden && !media_playback_active {
                self.active = false;
            }
            return self.active;
        }

        if now_ms >= self.wake_grace_until_ms {
            let idle_ms = (now_ms - self.last_input_ms).max(0.0);
            let hidden_ready = self.cursor_hidden_since_ms.is_some_and(|t| now_ms - t >= 250.0) && idle_ms >= 250.0;
            let media_ready = self.media_idle_since_ms.is_some_and(|t| now_ms - t >= 1400.0) && idle_ms >= 1400.0;
            if hidden_ready || media_ready {
                self.active = true;
                self.anchor = (ptr_x, ptr_y);
            }
        }
        self.active
    }
}

pub fn is_browser(lower: &str) -> bool {
    const BROWSERS: &[&str] = &[
        "chrome",
        "brave",
        "safari",
        "firefox",
        "edge",
        "arc",
        "opera",
        "vivaldi",
        "orion",
        "zen",
        "comet",
        "chromium",
        "librewolf",
        "waterfox",
        "browser",
    ];
    BROWSERS.iter().any(|k| lower.contains(k))
}

pub fn title_indicates_video(lower: &str) -> bool {
    const KEYS: &[&str] = &[
        "youtube",
        "youtu.be",
        "netflix",
        "prime video",
        "hotstar",
        "twitch",
        "disney+",
        "crunchyroll",
        "hulu",
        "apple tv",
        "quicktime",
        "vlc",
        "mpv",
        "iina",
        "potplayer",
        "mpc-hc",
        "mpc-be",
        "kmplayer",
        "celluloid",
        "totem",
        "smplayer",
        "kodi",
        "plex",
        "jellyfin",
        "emby",
        "stremio",
        "media player",
        "movies & tv",
        "films & tv",
        "vimeo",
        "bilibili",
        "dailymotion",
        "jiocinema",
        "sonyliv",
        "zee5",
        "kick.com",
        "rumble",
        ".mp4",
        ".mkv",
        ".mov",
        ".webm",
        ".avi",
        ".m4v",
        "video wake lock",
        "media playback",
        "playing movie",
    ];
    KEYS.iter().any(|k| lower.contains(k))
}

/// Matches standalone native media player applications (not browsers or editors)
/// whose fullscreen video playback may hide the cursor without updating system cursor images.
pub fn is_dedicated_video_player(lower: &str) -> bool {
    const PLAYERS: &[&str] = &[
        "quicktime",
        "vlc",
        "mpv",
        "iina",
        "apple tv",
        "infuse",
        "elmedia",
        "potplayer",
        "mpc-hc",
        "mpc-be",
        "kmplayer",
        "celluloid",
        "totem",
        "smplayer",
        "kodi",
        "plex",
        "stremio",
        "media player",
        "movies & tv",
        "films & tv",
    ];
    PLAYERS.iter().any(|k| lower.contains(k))
}

pub fn app_is_excluded_fullscreen(lower: &str) -> bool {
    const EXCLUDED: &[&str] = &[
        "visual studio code",
        "code.exe",
        "com.microsoft.vscode",
        "antigravity",
        "xcode",
        "intellij",
        "pycharm",
        "webstorm",
        "rustrover",
        "clion",
        "android studio",
        "terminal",
        "iterm",
        "windowsterminal",
        "powershell",
        "cmd.exe",
        "alacritty",
        "wezterm",
        "kitty",
        "finder",
        "explorer.exe",
        "pet cursor",
    ];
    EXCLUDED.iter().any(|k| lower.contains(k))
}

const HEADING_DEFAULT: f32 = -PI * 0.25;
const TOW: f32 = 0.026;
const TOW_MAX: f32 = 34.0;
const BACK_SPD: f32 = 200.0;
const BACK_LAG: f32 = 0.06;
const LEAD_LO: f32 = 0.045;
const LEAD_HI: f32 = 0.115;
const LOOK_AHEAD: f32 = 0.12;
const TURN_OMEGA: f32 = 21.0;
const TURN_MAX: f32 = 17.0;
const DASH_TIME: f32 = 0.3;
const JUMP_PX: f32 = 150.0;
const WALK_ON: f32 = 20.0;
const WALK_OFF: f32 = 9.0;
const RUN_ON: f32 = 185.0;
const RUN_OFF: f32 = 130.0;
const WALK_RATE: f32 = 3.5;
const RUN_RATE: f32 = 4.6;
const EASE_WALK: f32 = 2.4;
const EASE_RUN: f32 = 2.9;
const STEP_AT: f32 = 9.0;
const STEP_MAX: f32 = 17.0;
const SETTLE_AT: f32 = 2.2;
const SIT_AFTER: f32 = 1.0;
const SLEEP_AFTER: f32 = 2.2;
const FACE_AFTER: f32 = 0.5;
const WAKE_PX: f32 = 5.0;
const RUN_WAKE_PX: f32 = 26.0;
const FAST_WAKE: f32 = 0.26;
const COOLDOWN_S: f32 = 1.2;
const QUIET_S: f32 = 0.35;
const ROLL_RATE: [f32; 2] = [1.15, 3.0];
const ROLL_PX: [f32; 2] = [250.0, 4500.0];
const ROLL_QUIET_MS: f64 = 220.0;
const ROLL_FINISH: f32 = 3.3;
const ROLL_UP: f32 = 0.9;

#[derive(Copy, Clone, Debug)]
struct Stroke {
    len: f32,
    dur: f32,
    path: f32,
    ux: f32,
    uy: f32,
    t0: f64,
    t: f64,
    mx: f32,
    my: f32,
}

#[derive(Copy, Clone, Debug)]
struct PendingStroke {
    px: f32,
    py: f32,
    pt: f64,
    ex: f32,
    ey: f32,
    et: f64,
    path: f32,
    path_e: f32,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum ShakeKind {
    Soft,
    Hard,
}

#[derive(Copy, Clone, Debug)]
struct ShakeRead {
    kind: Option<ShakeKind>,
    n: usize,
    len: f32,
}

struct ShakeDetector {
    strokes: VecDeque<Stroke>,
    last: Option<(f32, f32, f64)>,
    cur: Option<PendingStroke>,
}

impl ShakeDetector {
    fn new() -> Self {
        Self {
            strokes: VecDeque::with_capacity(26),
            last: None,
            cur: None,
        }
    }

    fn reset(&mut self) {
        self.strokes.clear();
        self.last = None;
        self.cur = None;
    }

    fn add(&mut self, x: f32, y: f32, t_ms: f64) -> bool {
        let Some((lx, ly, _lt)) = self.last else {
            self.last = Some((x, y, t_ms));
            self.cur = Some(PendingStroke {
                px: x,
                py: y,
                pt: t_ms,
                ex: x,
                ey: y,
                et: t_ms,
                path: 0.0,
                path_e: 0.0,
            });
            return false;
        };
        let ga = (x - lx).hypot(y - ly);
        let cur = self.cur.as_mut().unwrap();
        if ga < 2.5 {
            if (cur.ex - cur.px).hypot(cur.ey - cur.py) < 4.0 {
                cur.pt = t_ms;
            }
            return false;
        }
        self.last = Some((x, y, t_ms));
        cur.path += ga;
        let dx = cur.ex - cur.px;
        let dy = cur.ey - cur.py;
        let pq = dx.hypot(dy);
        if pq < 4.0 {
            cur.ex = x;
            cur.ey = y;
            cur.et = t_ms;
            cur.path_e = cur.path;
            return false;
        }
        let proj = ((x - cur.ex) * dx + (y - cur.ey) * dy) / pq;
        if proj >= 0.0 {
            cur.ex = x;
            cur.ey = y;
            cur.et = t_ms;
            cur.path_e = cur.path;
            return false;
        }
        if -proj < (0.1 * pq).max(5.0) {
            return false;
        }
        self.strokes.push_back(Stroke {
            len: pq,
            dur: ((cur.et - cur.pt) as f32 / 1000.0).max(0.004),
            path: cur.path_e,
            ux: dx / pq,
            uy: dy / pq,
            t0: cur.pt,
            t: cur.et,
            mx: (cur.ex + cur.px) * 0.5,
            my: (cur.ey + cur.py) * 0.5,
        });
        if self.strokes.len() > 24 {
            self.strokes.pop_front();
        }
        let tail_d = (x - cur.ex).hypot(y - cur.ey);
        *cur = PendingStroke {
            px: cur.ex,
            py: cur.ey,
            pt: cur.et,
            ex: x,
            ey: y,
            et: t_ms,
            path: tail_d,
            path_e: tail_d,
        };
        true
    }

    fn read(&self, now_ms: f64) -> ShakeRead {
        let mut chain = Vec::with_capacity(24);
        for st in self.strokes.iter().rev() {
            if st.len < 7.0 || st.dur > 0.6 {
                break;
            }
            let straight_lim = 1.27 + (if st.len < 32.0 { 4.5 } else { 1.5 }) / st.len;
            if st.path / st.len > straight_lim {
                break;
            }
            if let Some(prev) = chain.last() as Option<&Stroke> {
                if st.ux * prev.ux + st.uy * prev.uy > -0.78 || prev.t0 - st.t > 60.0 {
                    break;
                }
            }
            chain.push(*st);
        }
        if chain.is_empty() || now_ms - chain[0].t >= 420.0 {
            return ShakeRead { kind: None, n: 0, len: 0.0 };
        }
        let n = chain.len();
        let top2 = &chain[..n.min(2)];
        let mut max_len = 0.0f32;
        for s in top2 {
            max_len = max_len.max(s.len);
        }
        let even = |sl: &[Stroke]| {
            let lo = sl.iter().map(|s| s.len).fold(f32::INFINITY, f32::min);
            let hi = sl.iter().map(|s| s.len).fold(0.0f32, f32::max);
            lo / hi.max(1e-5)
        };

        if n >= 4 {
            let h = &chain[..4];
            let sum_l: f32 = h.iter().map(|s| s.len).sum();
            let sum_d: f32 = h.iter().map(|s| s.dur).sum();
            if sum_d <= 1.0
                && sum_l / 4.0 >= 55.0
                && sum_l / sum_d >= 1100.0
                && h.iter().all(|s| s.len / s.dur >= 420.0)
                && even(h) >= 0.25
            {
                return ShakeRead { kind: Some(ShakeKind::Hard), n, len: max_len };
            }
        }

        let mut soft_count = 0usize;
        for st in &chain {
            if now_ms - st.t0 < 2600.0 && st.len <= 200.0 && st.dur >= 0.06 {
                soft_count += 1;
            } else {
                break;
            }
        }
        if soft_count >= 3 && soft_count == chain.len() {
            let wq = &chain[..soft_count];
            let sum_l: f32 = wq.iter().map(|s| s.len).sum();
            let sum_d: f32 = wq.iter().map(|s| s.dur).sum();
            let rate = |sl: &[Stroke]| {
                let l: f32 = sl.iter().map(|s| s.len).sum();
                let d: f32 = sl.iter().map(|s| s.dur).sum();
                l / d.max(1e-5)
            };
            let r_v = &wq[..3];
            let l_v = (r_v[0].mx - r_v[2].mx).hypot(r_v[0].my - r_v[2].my);
            let cur = self.cur.unwrap();
            let rv = ((cur.et - cur.pt) as f32 / 1000.0).max(0.03);
            let ev = (cur.ex - cur.px).hypot(cur.ey - cur.py);
            let mv = rate(&wq[..2]) > 1.5 * rate(&wq[2..])
                || (ev > 0.6 * wq[0].len && ev / rv > 1.5 * 1.25 * sum_l / sum_d);
            if ((now_ms - wq[soft_count - 1].t0) as f32 / 1000.0) >= 0.45
                && sum_d / soft_count as f32 <= 0.36
                && sum_l / sum_d >= 40.0
                && sum_l / sum_d < 1100.0
                && rate(&wq[..2]) < 1100.0
                && even(r_v) >= 0.3
                && l_v < 1.1 * sum_l / soft_count as f32
                && !mv
            {
                return ShakeRead { kind: Some(ShakeKind::Soft), n, len: max_len };
            }
        }

        ShakeRead { kind: None, n, len: max_len }
    }
}

#[derive(Copy, Clone, Debug)]
struct StepAnim {
    u: f32,
    dur: f32,
    x: f32,
    z: f32,
    tx: Option<f32>,
    tz: Option<f32>,
    h: f32,
}

#[derive(Copy, Clone, Debug)]
struct FootState {
    x: f32,
    z: f32,
    y: f32,
    bx: f32,
    bz: f32,
    rx: f32,
    rz: f32,
    h: f32,
    curl: f32,
    step: Option<StepAnim>,
    down: bool,
    init: bool,
}

impl Default for FootState {
    fn default() -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            y: 0.0,
            bx: 0.0,
            bz: 0.0,
            rx: 0.0,
            rz: 0.0,
            h: 0.0,
            curl: 0.0,
            step: None,
            down: true,
            init: false,
        }
    }
}

struct GaitFacts {
    stride: f32,
    mid_z: [f32; 4],
    air: [f32; 72],
}

impl GaitFacts {
    fn build(kind: AnimalKind, clip: ClipId) -> Self {
        let stride = clip.meta().stride_length;
        let mut min_z = [1e9f32; 4];
        let mut max_z = [-1e9f32; 4];
        let mut is_air = [false; 72];
        for i in 0..72 {
            let p = eval_clip(kind, clip, i as f32 / 72.0, 0.0);
            let mut min_y = 1e9f32;
            for leg in 0..4 {
                let l = p.leg(leg);
                min_y = min_y.min(l.y);
                min_z[leg] = min_z[leg].min(l.z);
                max_z[leg] = max_z[leg].max(l.z);
            }
            is_air[i] = min_y > 0.4;
        }
        let mut air = [-1.0f32; 72];
        for i in 0..72 {
            if !is_air[i] {
                continue;
            }
            let mut pre = 0usize;
            let mut post = 0usize;
            while pre < 72 && is_air[(i + 72 - pre - 1) % 72] {
                pre += 1;
            }
            while post < 72 && is_air[(i + post + 1) % 72] {
                post += 1;
            }
            air[i] = (pre as f32 + 0.5) / (pre + post + 1) as f32;
        }
        Self {
            stride,
            mid_z: [
                0.5 * (min_z[0] + max_z[0]),
                0.5 * (min_z[1] + max_z[1]),
                0.5 * (min_z[2] + max_z[2]),
                0.5 * (min_z[3] + max_z[3]),
            ],
            air,
        }
    }

    fn air_at(&self, phase: f32) -> f32 {
        let idx = (frac(phase) * 72.0).floor() as usize % 72;
        self.air[idx]
    }
}

struct ClipState {
    name: ClipId,
    t: f32,
    full: bool,
    hx: f32,
    hz: f32,
    len: f32,
    far: f32,
}

struct SwatState {
    side: SwatSide,
    t: f32,
    hit: bool,
    now: bool,
    chained: bool,
    hx: f32,
    hz: f32,
    mv: Option<f32>,
}

struct StretchState {
    on: bool,
    g: f32,
    h: f32,
    dy: f32,
    off: f32,
    t: f32,
    until: f64,
    x: f32,
    z: f32,
}

struct MeowState {
    t: f32,
    clock: f32,
    loud: f32,
    to: f32,
}

struct RollState {
    d: f32,
    rate: f32,
    dir: f32,
    until: f64,
    demo: f64,
    v: f32,
    sum: f32,
}

struct Transition {
    dur: f32,
    t: f32,
    fresh: bool,
}

pub struct PetController {
    appearance: PetAppearance,
    coat: CoatId,
    kind: AnimalKind,
    sit_at: f32,
    rise_at: f32,
    walk_facts: GaitFacts,
    run_facts: GaitFacts,
    reach: f32,

    scale: f32,
    reduced_motion: bool,
    bounds_x0: f32,
    bounds_y0: f32,
    bounds_w: f32,
    bounds_h: f32,

    ptr_x: f32,
    ptr_y: f32,
    ptr_t: Option<f64>,
    ptr_seen: bool,
    hist: VecDeque<(f32, f32, f64)>,

    shake: ShakeDetector,
    now_ms: f64,
    last_shake: ShakeRead,
    shake_at: f64,
    hard_until: f64,
    soft_until: f64,
    pending_shake: Option<ClipId>,
    shake_armed: bool,
    soft_done: bool,

    tx: f32,
    tz: f32,
    lx: f32,
    lz: f32,
    yaw: f32,
    yaw_vel: f32,
    turn_dir: i8,
    goal_yaw: f32,

    cx: f32,
    cz: f32,
    dash: Option<(f32, f32)>, // (v, max)
    back_accum: f32,
    back_dir: i8,
    turn_to: Option<(f32, f32)>, // (to, w)
    pending_rest: Option<ClipId>,

    smooth_speed: f32,
    gait: ClipId, // Idle, Walk, Run
    gait_phase: f32,
    idle_phase: f32,
    gait_hold: f32,
    run_hold: f32,
    air_hop: f32,

    still_time: f32,
    still_x: f32,
    still_y: f32,
    still_slop: f32,

    clip: ClipState,
    loading_on: bool,
    loading_until: f64,
    spin_alpha: f32,
    spin_phase: f32,
    wake_hop: f32,

    swat: Option<SwatState>,
    swat_queue: VecDeque<SwatSide>,
    dash_swat_queue: Option<VecDeque<SwatSide>>,
    meow: Option<MeowState>,
    stretch: Option<StretchState>,
    roll: RollState,

    trans: Option<Transition>,
    ch_cur: [f32; N_CHANNELS],
    ch_prev: [f32; N_CHANNELS],
    ch_next: [f32; N_CHANNELS],
    ch_diff: [f32; N_CHANNELS],
    ch_vel: [f32; N_CHANNELS],
    last_dt: f32,

    fx_phase: f32,
    eye_phase: f32,

    // Secondary spring physics
    lag_vx: f32,
    lag_vz: f32,
    lag_tx: f32,
    lag_tz: f32,
    lag_ax: f32,
    lag_az: f32,
    lag_yaw_x: f32,
    lag_yaw_v: f32,
    sec_yaw: f32,
    sec_ex: f32,
    sec_ey: f32,
    sec_w: f32,

    feet: [FootState; 4],
    retreat: Option<MediaRetreat>,
    pub last_state: PetState,
    pub last_output: Option<ControllerOutput>,
    pending_meow_ev: Option<f32>,
}

const F_Q: f32 = 0.542555; // sin(22deg)^0.62

impl PetController {
    pub fn new(coat: CoatId, x: f32, y: f32, scale: f32, reduced_motion: bool) -> Self {
        Self::new_pet(coat.to_appearance(), x, y, scale, reduced_motion)
    }

    pub fn new_pet(
        appearance: PetAppearance,
        x: f32,
        y: f32,
        scale: f32,
        reduced_motion: bool,
    ) -> Self {
        let coat = appearance.to_coat_fallback();
        let kind = appearance.species.animal();
        let reach = REACH_Z + 1.8;
        let yaw = HEADING_DEFAULT;
        let wx = x / scale;
        let wz = y / (scale * SIN_E);
        let tx = wx - reach * yaw.sin();
        let tz = wz - reach * yaw.cos();
        let idle0 = eval_clip(kind, ClipId::Idle, 0.0, 0.0);
        let ch0 = idle0.channels();

        Self {
            appearance,
            coat,
            kind,
            sit_at: sit_at_lie_down(kind),
            rise_at: rise_at_wake(kind),
            walk_facts: GaitFacts::build(kind, ClipId::Walk),
            run_facts: GaitFacts::build(kind, ClipId::Run),
            reach,
            scale,
            reduced_motion,
            bounds_x0: f32::NEG_INFINITY,
            bounds_y0: f32::NEG_INFINITY,
            bounds_w: f32::INFINITY,
            bounds_h: f32::INFINITY,
            ptr_x: x,
            ptr_y: y,
            ptr_t: None,
            ptr_seen: false,
            hist: VecDeque::with_capacity(420),
            shake: ShakeDetector::new(),
            now_ms: 0.0,
            last_shake: ShakeRead { kind: None, n: 0, len: 0.0 },
            shake_at: -1e9,
            hard_until: -1e9,
            soft_until: -1e9,
            pending_shake: None,
            shake_armed: true,
            soft_done: false,
            tx,
            tz,
            lx: 0.0,
            lz: 0.0,
            yaw,
            yaw_vel: 0.0,
            turn_dir: 0,
            goal_yaw: yaw,
            cx: wx,
            cz: wz,
            dash: None,
            back_accum: 0.0,
            back_dir: 0,
            turn_to: None,
            pending_rest: None,
            smooth_speed: 0.0,
            gait: ClipId::Idle,
            gait_phase: 0.0,
            idle_phase: 0.0,
            gait_hold: 0.0,
            run_hold: 0.0,
            air_hop: 0.0,
            still_time: 0.0,
            still_x: x,
            still_y: y,
            still_slop: 0.0,
            clip: ClipState {
                name: ClipId::Idle,
                t: 0.0,
                full: false,
                hx: 0.0,
                hz: 0.0,
                len: 40.0,
                far: 0.0,
            },
            loading_on: false,
            loading_until: 0.0,
            spin_alpha: 0.0,
            spin_phase: 0.0,
            wake_hop: 0.0,
            swat: None,
            swat_queue: VecDeque::with_capacity(4),
            dash_swat_queue: None,
            meow: None,
            stretch: None,
            roll: RollState { d: 0.0, rate: 0.0, dir: 1.0, until: -1e9, demo: -1e9, v: 0.0, sum: 0.0 },
            trans: None,
            ch_cur: ch0,
            ch_prev: ch0,
            ch_next: ch0,
            ch_diff: [0.0; N_CHANNELS],
            ch_vel: [0.0; N_CHANNELS],
            last_dt: 1.0 / 60.0,
            fx_phase: 0.0,
            eye_phase: 0.0,
            lag_vx: 0.0,
            lag_vz: 0.0,
            lag_tx: 0.0,
            lag_tz: 0.0,
            lag_ax: 0.0,
            lag_az: 0.0,
            lag_yaw_x: 0.0,
            lag_yaw_v: 0.0,
            sec_yaw: 0.0,
            sec_ex: 0.0,
            sec_ey: 0.0,
            sec_w: 1.0,
            feet: [FootState::default(); 4],
            retreat: None,
            last_state: PetState::Idle,
            last_output: None,
            pending_meow_ev: None,
        }
    }

    pub fn set_appearance(&mut self, appearance: PetAppearance) {
        if self.appearance == appearance {
            return;
        }
        self.appearance = appearance;
        self.coat = appearance.to_coat_fallback();
        let new_kind = appearance.species.animal();
        if new_kind != self.kind {
            self.kind = new_kind;
            self.sit_at = sit_at_lie_down(new_kind);
            self.rise_at = rise_at_wake(new_kind);
            self.walk_facts = GaitFacts::build(new_kind, ClipId::Walk);
            self.run_facts = GaitFacts::build(new_kind, ClipId::Run);
            self.start_trans(0.15);
        }
    }

    pub fn appearance(&self) -> PetAppearance {
        self.appearance
    }

    pub fn set_coat(&mut self, coat: CoatId) {
        self.set_appearance(coat.to_appearance());
    }

    pub fn coat(&self) -> CoatId {
        self.coat
    }

    pub fn set_scale(&mut self, scale: f32) {
        if !(scale > 0.0) || (scale - self.scale).abs() < 1e-5 {
            return;
        }
        let owx = self.ptr_x / self.scale;
        let owz = self.ptr_y / (self.scale * SIN_E);
        self.scale = scale;
        let nwx = self.ptr_x / self.scale;
        let nwz = self.ptr_y / (self.scale * SIN_E);
        let dx = nwx - owx;
        let dz = nwz - owz;
        self.tx += dx;
        self.tz += dz;
        self.cx += dx;
        self.cz += dz;
        self.clip.hx += dx;
        self.clip.hz += dz;
        if let Some(st) = self.stretch.as_mut() {
            st.x += dx;
            st.z += dz;
        }
        if let Some(sw) = self.swat.as_mut() {
            sw.hx += dx;
            sw.hz += dz;
        }
        for f in &mut self.feet {
            f.x += dx;
            f.z += dz;
            if let Some(s) = f.step.as_mut() {
                s.x += dx;
                s.z += dz;
                if let Some(tx) = s.tx.as_mut() {
                    *tx += dx;
                }
                if let Some(tz) = s.tz.as_mut() {
                    *tz += dz;
                }
            }
        }
    }

    pub fn set_bounds(&mut self, w: f32, h: f32) {
        if w > 0.0 && h > 0.0 {
            self.bounds_x0 = 0.0;
            self.bounds_y0 = 0.0;
            self.bounds_w = w;
            self.bounds_h = h;
        } else {
            self.bounds_x0 = f32::NEG_INFINITY;
            self.bounds_y0 = f32::NEG_INFINITY;
            self.bounds_w = f32::INFINITY;
            self.bounds_h = f32::INFINITY;
        }
        let nx = clamp(self.ptr_x, self.bounds_x0, self.bounds_w);
        let ny = clamp(self.ptr_y, self.bounds_y0, self.bounds_h);
        if (nx - self.ptr_x).abs() > 1e-3 || (ny - self.ptr_y).abs() > 1e-3 {
            self.ptr_x = nx;
            self.ptr_y = ny;
            self.hist.clear();
            self.shake.reset();
            self.start_dash();
        }
    }

    #[allow(dead_code)]
    pub fn set_reduced_motion(&mut self, rm: bool) {
        if self.reduced_motion != rm {
            self.reduced_motion = rm;
            self.start_trans(0.15);
        }
    }

    pub fn set_loading(&mut self, on: bool) {
        self.loading_on = on;
        if !on {
            self.loading_until = 0.0;
        }
    }

    pub fn is_loading(&self) -> bool {
        self.loading_on || self.now_ms < self.loading_until
    }

    #[inline]
    fn wx(&self, px: f32) -> f32 {
        px / self.scale
    }
    #[inline]
    fn wz(&self, py: f32) -> f32 {
        py / (self.scale * SIN_E)
    }
    #[inline]
    fn px(&self, wx: f32) -> f32 {
        wx * self.scale
    }
    #[inline]
    fn py(&self, wz: f32) -> f32 {
        wz * self.scale * SIN_E
    }

    fn start_trans(&mut self, dur: f32) {
        self.trans = Some(Transition { dur, t: 0.0, fresh: true });
    }

    fn switch_clip(&mut self, name: ClipId, trans_dur: f32, start_t: f32) {
        if self.clip.name == ClipId::Roll && name != ClipId::Roll {
            self.roll.d = 0.0;
            self.roll.rate = 0.0;
            self.roll.v = 0.0;
            self.roll.sum = 0.0;
            self.roll.until = -1e9;
            self.roll.demo = -1e9;
        }
        if matches!(self.clip.name, ClipId::SpinFall | ClipId::Purr360 | ClipId::LieDown) {
            let sy = self.ch_cur[CH_ROOT_YAW];
            self.yaw = wrap_angle(self.yaw + sy);
            self.goal_yaw = wrap_angle(self.goal_yaw + sy);
            self.ch_prev[CH_ROOT_YAW] -= sy;
            self.ch_cur[CH_ROOT_YAW] = 0.0;
            self.yaw_vel = 0.0;
        }
        self.clip.name = name;
        self.clip.t = start_t;
        self.clip.full = false;
        self.start_trans(trans_dur);
    }

    fn start_dash(&mut self) {
        let dist = (self.wx(self.ptr_x) - self.tx).hypot(self.wz(self.ptr_y) - self.tz) - self.reach;
        self.dash = Some((0.0, clamp(dist / DASH_TIME, 500.0, 9000.0)));
    }

    pub fn is_retreating(&self) -> bool {
        self.retreat.is_some()
    }

    pub fn is_offscreen(&self) -> bool {
        self.retreat.is_some_and(|r| r.offscreen)
    }

    /// Walk the pet smoothly off the nearest horizontal screen edge while media/video hides the cursor,
    /// and trot back from the nearest edge to the cursor as soon as the user interacts again.
    pub fn set_media_retreat(&mut self, active: bool, sx: f32, sy: f32, sw: f32, sh: f32) {
        if active {
            let sw = sw.max(320.0);
            let sh = sh.max(240.0);
            let pad = 165.0 * self.scale + self.reach * self.scale;
            if let Some(mut rt) = self.retreat {
                rt.sx = sx;
                rt.sy = sy;
                rt.sw = sw;
                rt.sh = sh;
                rt.end_x = self.wx(if rt.side_right { sx + sw + pad } else { sx - pad });
                self.retreat = Some(rt);
                return;
            }
            let pet_sx = self.px(self.tx);
            let pet_sy = self.py(self.tz);
            let side_right = (sx + sw - pet_sx) < (pet_sx - sx);
            let target_sx = if side_right { sx + sw + pad } else { sx - pad };
            let lo_y = (sy + 75.0 * self.scale).min(sy + sh * 0.5);
            let hi_y = (sy + sh - 75.0 * self.scale).max(sy + sh * 0.5);
            let target_sy = clamp(pet_sy, lo_y, hi_y);
            let end_x = self.wx(target_sx);
            let end_z = self.wz(target_sy);
            let dx = end_x - self.tx;
            let dz = end_z - self.tz;
            let d = dx.hypot(dz);
            let (ux, uz) = if d > 1e-3 {
                (dx / d, dz / d)
            } else {
                (if side_right { 1.0 } else { -1.0 }, 0.0)
            };
            let lure_x = self.tx + ux * (self.reach * 1.15);
            let lure_z = self.tz + uz * (self.reach * 1.15);
            self.pending_rest = None;
            self.swat = None;
            self.swat_queue.clear();
            self.dash = None;
            self.dash_swat_queue = None;
            self.turn_to = None;
            self.stretch = None;
            self.loading_until = 0.0;
            self.roll.until = -1e9;
            self.roll.demo = -1e9;
            self.still_time = 0.0;
            if matches!(
                self.clip.name,
                ClipId::Sit | ClipId::LieDown | ClipId::Sleep | ClipId::Loading | ClipId::Roll | ClipId::Purr360
            ) {
                self.wake_up(true);
            }
            let offscreen = if side_right {
                pet_sx >= sx + sw + 135.0 * self.scale
            } else {
                pet_sx <= sx - 135.0 * self.scale
            };
            self.retreat = Some(MediaRetreat {
                end_x,
                end_z,
                lure_x,
                lure_z,
                sx,
                sy,
                sw,
                sh,
                side_right,
                offscreen,
            });
        } else {
            let Some(rt) = self.retreat.take() else {
                return;
            };
            self.still_time = 0.0;
            self.still_x = self.ptr_x;
            self.still_y = self.ptr_y;
            self.still_slop = 0.0;
            if rt.offscreen {
                let sw = sw.max(rt.sw).max(320.0);
                let sh = sh.max(rt.sh).max(240.0);
                let enter_right = (sx + sw - self.ptr_x) < (self.ptr_x - sx);
                let entry_sx = if enter_right {
                    sx + sw + 120.0 * self.scale
                } else {
                    sx - 120.0 * self.scale
                };
                let lo_y = (sy + 75.0 * self.scale).min(sy + sh * 0.5);
                let hi_y = (sy + sh - 75.0 * self.scale).max(sy + sh * 0.5);
                let entry_sy = clamp(self.ptr_y, lo_y, hi_y);
                let ex = self.wx(entry_sx);
                let ez = self.wz(entry_sy);
                self.tx = ex;
                self.tz = ez;
                self.cx = ex;
                self.cz = ez;
                let dx = self.wx(self.ptr_x) - self.tx;
                let dz = self.wz(self.ptr_y) - self.tz;
                if dx.hypot(dz) > 1.0 {
                    self.yaw = dx.atan2(dz);
                    self.goal_yaw = self.yaw;
                    self.yaw_vel = 0.0;
                }
                for f in &mut self.feet {
                    f.init = false;
                }
            }
            self.wake_up(true);
            let dist = (self.wx(self.ptr_x) - self.tx).hypot(self.wz(self.ptr_y) - self.tz);
            if dist > self.reach + 24.0 {
                self.start_dash();
            }
        }
    }

    pub fn pointer_move(&mut self, x: f32, y: f32, now_ms: f64) {
        if !x.is_finite() || !y.is_finite() {
            return;
        }
        let mut t = if now_ms.is_finite() { now_ms } else { self.now_ms };
        let nx = clamp(x, self.bounds_x0, self.bounds_w);
        let ny = clamp(y, self.bounds_y0, self.bounds_h);
        let dist = (nx - self.ptr_x).hypot(ny - self.ptr_y);
        let dt_ms = self.ptr_t.map_or(1e9, |pt| t - pt);
        if dt_ms < 0.0 {
            t = self.ptr_t.unwrap_or(t);
        }
        let jumped = dist > JUMP_PX && (dt_ms > 70.0 || !self.ptr_seen);
        self.ptr_x = nx;
        self.ptr_y = ny;
        self.ptr_t = Some(t);
        self.ptr_seen = true;
        if self.retreat.is_none() {
            if jumped {
                self.start_dash();
                self.shake.reset();
                self.hist.clear();
            }
            self.hist.push_back((nx, ny, t));
            if self.hist.len() > 400 {
                for _ in 0..200 {
                    self.hist.pop_front();
                }
            }
            if !jumped && self.shake.add(nx, ny, t) {
                self.check_shake(t);
            }
        } else {
            self.shake.reset();
            self.hist.clear();
        }
    }

    fn check_shake(&mut self, t_ms: f64) {
        let r = self.shake.read(t_ms);
        self.last_shake = r;
        if r.n >= 2 {
            self.shake_at = t_ms;
        }
        if let Some(kind) = r.kind {
            if self.clip.name == ClipId::SpinFall
                || self.stretch.is_some()
                || !self.shake_armed
                || t_ms < self.hard_until
                || (kind == ShakeKind::Soft
                    && (self.soft_done || t_ms < self.soft_until || self.clip.name == ClipId::Purr360))
            {
                return;
            }
            self.pending_shake = Some(if kind == ShakeKind::Hard {
                ClipId::SpinFall
            } else {
                ClipId::Purr360
            });
            self.shake_armed = false;
        }
    }

    pub fn scroll(&mut self, dx: f32, dy: f32, now_ms: f64) {
        let c = if dy.abs() >= dx.abs() { dy } else { dx };
        if c == 0.0 || !c.is_finite() {
            return;
        }
        let clamped = clamp(c, -600.0, 600.0);
        self.roll.d = clamp(self.roll.d + clamped, -1800.0, 1800.0);
        self.roll.dir = c.signum();
        let t = if now_ms.is_finite() {
            now_ms.min(self.now_ms + 100.0)
        } else {
            self.now_ms
        };
        self.roll.demo = -1e9;
        self.roll.until = t + ROLL_QUIET_MS;
    }

    pub fn press(&mut self, side: SwatSide, x: f32, y: f32, now_ms: f64) {
        if x.is_finite() && y.is_finite() {
            self.pointer_move(x, y, now_ms);
        }
        self.pending_rest = None;
        self.still_time = 0.0;
        self.still_x = self.ptr_x;
        self.still_y = self.ptr_y;
        self.still_slop = 0.0;
        if self.clip.name == ClipId::SpinFall || self.stretch.as_ref().is_some_and(|s| s.on) {
            return;
        }
        if let Some(q) = self.dash_swat_queue.as_mut() {
            q.push_back(side);
            if q.len() > 3 {
                q.pop_front();
            }
            return;
        }
        if self.dash.is_some() {
            self.wake_up(true);
            let mut q = VecDeque::with_capacity(4);
            q.push_back(side);
            self.dash_swat_queue = Some(q);
            return;
        }
        self.queue_swat(side);
    }

    fn wake_up(&mut self, fast: bool) {
        match self.clip.name {
            ClipId::Sit | ClipId::Loading | ClipId::Roll => {
                self.switch_clip(ClipId::Idle, 0.17, 0.0);
                self.gait = ClipId::Idle;
                self.idle_phase = 0.0;
            }
            ClipId::LieDown if self.clip.t < self.sit_at + 0.12 => {
                self.switch_clip(ClipId::Idle, 0.17, 0.0);
                self.gait = ClipId::Idle;
                self.idle_phase = 0.0;
            }
            ClipId::Purr360 => {
                self.switch_clip(ClipId::Idle, 0.14, 0.0);
                self.gait = ClipId::Idle;
                self.idle_phase = 0.0;
            }
            ClipId::LieDown | ClipId::Sleep => {
                let start = if self.clip.name == ClipId::Sleep { 0.05 } else { 0.12 };
                self.switch_clip(ClipId::Wake, start, 0.0);
                self.clip.full = !fast;
                if fast && !self.reduced_motion {
                    self.wake_hop = 1.0;
                }
            }
            ClipId::Wake if fast && self.clip.full => {
                if self.clip.t > self.rise_at {
                    self.switch_clip(ClipId::Idle, 0.16, 0.0);
                    self.gait = ClipId::Idle;
                    self.idle_phase = 0.0;
                } else {
                    self.clip.full = false;
                }
            }
            _ => {}
        }
    }

    fn queue_swat(&mut self, side: SwatSide) {
        if self.clip.name == ClipId::Purr360 {
            self.switch_clip(ClipId::Idle, 0.12, 0.0);
        }
        if matches!(
            self.clip.name,
            ClipId::Sit | ClipId::LieDown | ClipId::Sleep | ClipId::Wake | ClipId::Loading | ClipId::Roll
        ) {
            self.switch_clip(ClipId::Idle, 0.13, 0.0);
            self.idle_phase = 0.0;
            self.gait = ClipId::Idle;
        }
        if self.swat.is_none() {
            self.swat = Some(SwatState {
                side,
                t: 0.0,
                hit: false,
                now: false,
                chained: false,
                hx: self.cx,
                hz: self.cz,
                mv: None,
            });
            self.swat_queue.clear();
        } else if self.swat_queue.len() < 3 {
            self.swat_queue.push_back(side);
        } else {
            self.swat_queue[2] = side;
        }
    }

    pub fn meow(&mut self, loud: f32) {
        if self.clip.name == ClipId::SpinFall {
            return;
        }
        let l = clamp(loud, 0.0, 1.0);
        self.still_time = 0.0;
        self.still_slop = 0.0;
        self.still_x = self.ptr_x;
        self.still_y = self.ptr_y;
        self.pending_meow_ev = Some(l);

        if matches!(self.clip.name, ClipId::LieDown | ClipId::Sleep | ClipId::Wake) {
            self.switch_clip(ClipId::Idle, 0.16, 0.0);
            self.idle_phase = 0.0;
            self.gait = ClipId::Idle;
        }
        let Some(m) = self.meow.as_mut() else {
            self.meow = Some(MeowState { t: 0.0, clock: 0.0, loud: l, to: l });
            return;
        };
        m.to = l;
        if m.t > MEOW_DOWN {
            let s = meow_at(m.t);
            let mut u = 0.05f32;
            let mut hi = MEOW_UP;
            for _ in 0..12 {
                let mid = 0.5 * (u + hi);
                if meow_at(mid) < s {
                    u = mid;
                } else {
                    hi = mid;
                }
            }
            m.t = u;
        } else if m.t > MEOW_UP {
            m.t = MEOW_UP;
        }
    }

    pub fn grab(&mut self, height: f32, dy: f32, until_ms: Option<f64>) -> bool {
        if self.clip.name == ClipId::SpinFall {
            return false;
        }
        self.turn_to = None;
        self.pending_rest = None;
        self.dash_swat_queue = None;
        self.swat = None;
        self.swat_queue.clear();
        self.still_slop = 0.0;
        if self.clip.name != ClipId::Idle {
            self.switch_clip(ClipId::Idle, 0.16, 0.0);
            self.idle_phase = 0.0;
            self.gait = ClipId::Idle;
        }
        let (prev_g, prev_off, prev_t) = self.stretch.as_ref().map_or((0.0, 0.0, 0.0), |s| (s.g, s.off, s.t));
        self.stretch = Some(StretchState {
            on: true,
            g: prev_g,
            h: height,
            dy,
            off: prev_off,
            t: prev_t,
            until: until_ms.unwrap_or(f64::INFINITY),
            x: 0.0,
            z: 0.0,
        });
        true
    }

    pub fn drop(&mut self) {
        if let Some(s) = self.stretch.as_mut() {
            s.on = false;
        }
    }

    pub fn trigger(&mut self, clip: ClipId) {
        if self.stretch.as_ref().is_some_and(|s| s.until.is_finite()) {
            self.drop();
        }
        self.dash = None;
        self.turn_to = None;
        self.pending_rest = None;
        let mark_demo = |c: &mut Self| {
            c.still_time = 0.0;
            c.still_x = c.ptr_x;
            c.still_y = c.ptr_y;
            c.still_slop = 24.0;
        };
        match clip {
            ClipId::PawLeft => {
                if self.clip.name != ClipId::SpinFall {
                    self.queue_swat(SwatSide::Left);
                    self.still_time = 0.0;
                }
            }
            ClipId::PawRight => {
                if self.clip.name != ClipId::SpinFall {
                    self.queue_swat(SwatSide::Right);
                    self.still_time = 0.0;
                }
            }
            ClipId::PawBoth => {
                if self.clip.name != ClipId::SpinFall {
                    self.queue_swat(SwatSide::Both);
                    self.still_time = 0.0;
                }
            }
            ClipId::SpinFall | ClipId::Purr360 => {
                self.swat = None;
                self.swat_queue.clear();
                self.dash_swat_queue = None;
                self.pending_shake = Some(clip);
                self.shake_armed = false;
                mark_demo(self);
            }
            ClipId::Meow => {
                self.meow(1.0);
            }
            ClipId::Stretch => {
                mark_demo(self);
                self.grab(0.0, 0.0, Some(self.now_ms + 2400.0));
            }
            ClipId::Roll => {
                self.roll.dir = 1.0;
                self.roll.rate = 1800.0;
                self.roll.d = 0.0;
                self.roll.demo = self.now_ms + 1600.0;
                self.roll.until = self.roll.demo;
                mark_demo(self);
            }
            ClipId::Loading => {
                self.loading_until = self.now_ms + 4000.0;
                mark_demo(self);
            }
            ClipId::Sit | ClipId::LieDown | ClipId::Sleep => {
                mark_demo(self);
                let rest = self.face_rest_yaw();
                if wrap_angle(rest - self.yaw).abs() > 0.05 || self.clip.name == ClipId::SpinFall {
                    if self.clip.name != ClipId::Idle {
                        self.switch_clip(ClipId::Idle, 0.16, 0.0);
                        self.idle_phase = 0.0;
                    }
                    self.gait = ClipId::Idle;
                    self.pending_rest = Some(clip);
                } else {
                    self.enter_rest(clip);
                }
            }
            ClipId::Idle => {
                self.switch_clip(ClipId::Idle, 0.16, 0.0);
                self.idle_phase = 0.0;
                self.gait = ClipId::Idle;
            }
            _ => {
                self.switch_clip(clip, 0.32, 0.0);
                self.clip.full = true;
            }
        }
    }

    fn enter_rest(&mut self, clip: ClipId) {
        self.pending_rest = None;
        self.still_time = if clip == ClipId::Sleep { SLEEP_AFTER } else { SIT_AFTER };
        self.switch_clip(clip, if clip == ClipId::LieDown { 0.16 } else { 0.32 }, 0.0);
    }

    fn cursor_velocity(&self) -> (f32, f32) {
        if self.hist.len() < 2 {
            return (0.0, 0.0);
        }
        let newest = self.hist.back().unwrap();
        let now = self.now_ms.max(newest.2);
        let cutoff = now - 50.0;
        let mut idx = self.hist.len() - 1;
        while idx > 0 && self.hist[idx].2 > cutoff {
            idx -= 1;
        }
        let mut u = self.hist[idx];
        if u.2 < cutoff && idx + 1 < self.hist.len() {
            let d = self.hist[idx + 1];
            u = if d.2 - u.2 > 120.0 {
                d
            } else {
                let k = clamp(((cutoff - u.2) / (d.2 - u.2).max(1.0)) as f32, 0.0, 1.0);
                (mix(u.0, d.0, k), mix(u.1, d.1, k), cutoff)
            };
        }
        ((newest.0 - u.0) / 0.05, (newest.1 - u.1) / 0.05)
    }

    fn face_rest_yaw(&self) -> f32 {
        let cur = wrap_angle(self.yaw);
        let edge_penalty = |a: f32| {
            let px = self.px(self.wx(self.ptr_x) - self.reach * a.sin());
            let py = self.py(self.wz(self.ptr_y) - self.reach * a.cos());
            let margin_x = if self.bounds_w.is_finite() {
                (20.0 - px / self.scale).max(px / self.scale - (self.bounds_w / self.scale - 20.0)).max(0.0)
            } else {
                0.0
            };
            let margin_y = if self.bounds_h.is_finite() {
                if py > self.bounds_y0 + 60.0 * self.scale && py < self.bounds_h { 0.0 } else { 50.0 }
            } else {
                0.0
            };
            0.06 * margin_x + margin_y
        };
        if cur > -1.35 && cur < -0.5 && edge_penalty(cur) == 0.0 {
            return cur;
        }
        let mut best = cur;
        let mut best_cost = 1e9f32;
        for d in -20..=20 {
            let u = d as f32 * PI / 20.0;
            let cost = wrap_angle(u - cur).abs()
                + 3.0 * wrap_angle(u - clamp(u, -1.1, -0.75)).abs()
                + edge_penalty(u);
            if cost < best_cost {
                best_cost = cost;
                best = u;
            }
        }
        best
    }

    fn step_steer(&mut self, dt: f32, target_x: f32, target_z: f32, vel_x: f32, vel_z: f32, hold: f32) {
        let mut sx = target_x - self.tx;
        let mut sz = target_z - self.tz;
        let mut m = sx.hypot(sz).max(1e-6);
        let spd = vel_x.hypot(vel_z * F_Q);

        if self.back_accum > 7.0 && spd > 110.0 && hold == 0.0 && self.turn_to.is_none() {
            // keep backing threshold
        }
        let lead_k = mix(LEAD_LO, LEAD_HI, smoothstep(150.0, 420.0, spd)) * (1.0 - hold);
        let mut lx = vel_x * lead_k;
        let mut lz = vel_z * lead_k;
        let lm = lx.hypot(lz);
        let l_max = 1.6 * self.reach;
        if lm > l_max {
            lx *= l_max / lm;
            lz *= l_max / lm;
        }
        let ax = sx + lx;
        let az = sz + lz;
        if let Some((to, w)) = self.turn_to {
            self.goal_yaw = wrap_angle(self.goal_yaw + clamp(wrap_angle(to - self.goal_yaw), -w * dt, w * dt));
        } else if hold < 0.3 && ax.hypot(az) > mix(0.45, 0.2, smoothstep(150.0, 420.0, spd)) * self.reach {
            self.goal_yaw = ax.atan2(az);
        }

        let mut dyaw = wrap_angle(self.goal_yaw - self.yaw);
        if dyaw.abs() > 2.6 && self.turn_dir == 0 {
            self.turn_dir = if self.yaw.sin() > 0.0 { -1 } else { 1 };
        }
        if dyaw.abs() > 2.4 && self.turn_dir != 0 && (dyaw.signum() as i8) != self.turn_dir {
            dyaw += TAU * self.turn_dir as f32;
        } else {
            self.turn_dir = if dyaw.abs() > 0.6 { dyaw.signum() as i8 } else { 0 };
        }

        let accel = TURN_OMEGA * TURN_OMEGA * dyaw - 2.0 * TURN_OMEGA * self.yaw_vel;
        self.yaw_vel = clamp(self.yaw_vel + accel * dt, -TURN_MAX, TURN_MAX);
        self.yaw = wrap_angle(self.yaw + self.yaw_vel * dt);

        let old_tx = self.tx;
        let old_tz = self.tz;

        if self.turn_to.is_some() {
            let ex = target_x - self.reach * self.yaw.sin() - self.tx;
            let ez = target_z - self.reach * self.yaw.cos() - self.tz;
            let k = (700.0 * dt / ex.hypot(ez).max(1.0)).min(1.0);
            self.tx += ex * k;
            self.tz += ez * k;
        } else if m > self.reach {
            let x_rem = m - self.reach;
            let next_rem = if let Some((ref mut dv, ref mut dmax)) = self.dash {
                *dmax = dmax.max(x_rem / 0.35);
                *dv = (*dv + *dmax / 0.07 * dt).min(*dmax).min(x_rem / 0.055 + 40.0);
                let nr = (x_rem - *dv * dt).max(0.0);
                if nr < 5.0 {
                    self.dash = None;
                }
                nr
            } else {
                (x_rem * (-dt / TOW).exp()).min(TOW_MAX)
            };
            self.tx += sx / m * (x_rem - next_rem);
            self.tz += sz / m * (x_rem - next_rem);
        } else {
            self.dash = None;
        }

        if self.turn_to.is_none() && self.dash.is_none() {
            sx = target_x - self.tx;
            sz = target_z - self.tz;
            m = sx.hypot(sz).max(1e-6);
            let sy = self.yaw.sin();
            let cy = self.yaw.cos();
            let ta = if m < 0.45 * self.reach {
                1.0
            } else {
                smoothstep(-0.1, 0.7, (sx * sy + sz * cy) / m)
            };
            let nax = sx - self.reach * sy;
            let naz = sz - self.reach * cy;
            let k = nax.hypot(naz);
            let s_lim = BACK_SPD
                * (k / nax.hypot(naz * F_Q).max(1.0))
                * ta
                * (1.0 - 0.92 * smoothstep(260.0, 700.0, spd))
                * if m < self.reach + 0.5 { 1.0 } else { 0.4 };
            let da = smoothstep(4.0, 13.0, self.back_accum) * (1.0 - smoothstep(95.0, 125.0, spd));
            let fwd_v = vel_x * sy + vel_z * cy;
            let ka = (1.0 - 0.85 * da * smoothstep(4.0, 25.0, -fwd_v))
                * (k * (1.0 - (-dt / BACK_LAG).exp())).min(s_lim * dt);
            if k > 1e-6 {
                self.tx += nax / k * ka;
                self.tz += naz / k * ka;
            }
            if fwd_v < -4.0 {
                self.back_accum = (self.back_accum - fwd_v * dt * sy.hypot(cy * F_Q)).min(60.0);
                let perp = vel_x * cy - vel_z * sy;
                if perp.abs() > 0.3 * spd && self.back_accum < 10.0 || self.back_dir == 0 {
                    self.back_dir = if perp.abs() > 0.3 * spd {
                        if perp > 0.0 { -1 } else { 1 }
                    } else if sy > 0.0 {
                        1
                    } else {
                        -1
                    };
                }
                let side_step = (5.5 * da * -fwd_v).min(430.0) * dt;
                self.tx += cy * side_step * self.back_dir as f32;
                self.tz -= sy * side_step * self.back_dir as f32;
            } else {
                self.back_accum = (self.back_accum - 40.0 * dt - fwd_v.max(0.0) * dt).max(0.0);
                if self.back_accum == 0.0 {
                    self.back_dir = 0;
                }
            }
        }

        self.lx = (self.tx - old_tx) / dt;
        self.lz = (self.tz - old_tz) / dt;
    }

    fn best_gait_phase(&self, gait: ClipId) -> f32 {
        let mut best_ph = 0.0f32;
        let mut best_err = 1e9f32;
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        for i in 0..24 {
            let ph = i as f32 / 24.0;
            let p = eval_clip(self.kind, gait, ph, 0.0);
            let mut err = 0.0f32;
            for leg in 0..4 {
                let f = &self.feet[leg];
                if !f.init {
                    return 0.0;
                }
                let vx = f.x - self.tx;
                let vz = f.z - self.tz;
                let lz = vx * sy + vz * cy;
                let lp = p.leg(leg);
                err += (lz - lp.z).powi(2) + 2.0 * (f.y - lp.y).powi(2);
            }
            if err < best_err {
                best_err = err;
                best_ph = ph;
            }
        }
        best_ph
    }

    pub fn update(&mut self, mut dt: f32, now_ms: Option<f64>) -> ControllerOutput {
        dt = clamp(dt, 0.0, 0.05);
        self.now_ms = now_ms.filter(|t| t.is_finite()).unwrap_or(self.now_ms + dt as f64 * 1000.0);
        if dt < 1e-4 {
            if let Some(ref last) = self.last_output {
                return last.clone();
            }
            dt = 1e-4;
        }

        let (vx_px, vy_px) = self.cursor_velocity();
        let v_px = vx_px.hypot(vy_px);
        let moved_px = (self.ptr_x - self.still_x).hypot(self.ptr_y - self.still_y);
        self.still_time += dt;

        let wake_slop = self.still_slop.max(match self.clip.name {
            ClipId::Sleep | ClipId::LieDown => WAKE_PX,
            ClipId::Sit | ClipId::Loading | ClipId::Roll => 3.5,
            _ => 2.5,
        });
        let moved = moved_px > wake_slop;

        if self.last_shake.n > 0 && self.now_ms - self.shake_at > QUIET_S as f64 * 1000.0 {
            self.last_shake.n = 0;
            self.last_shake.kind = None;
        }
        if self.now_ms - self.shake_at > QUIET_S as f64 * 1000.0
            && self.now_ms > self.hard_until
            && !matches!(self.clip.name, ClipId::SpinFall | ClipId::Purr360)
        {
            self.shake_armed = true;
            self.soft_done = false;
        }

        if let Some(st) = self.stretch.as_mut() {
            self.still_time = 0.0;
            if self.now_ms > st.until {
                st.on = false;
            }
        }

        if let Some(shake_clip) = self.pending_shake.take() {
            if !(shake_clip == ClipId::Purr360 && self.clip.name == ClipId::SpinFall) {
                self.swat = None;
                self.swat_queue.clear();
                self.dash_swat_queue = None;
                self.turn_to = None;
                self.dash = None;
                self.switch_clip(shake_clip, 0.1, 0.0);
                self.clip.hx = self.wx(self.ptr_x);
                self.clip.hz = self.wz(self.ptr_y);
                self.clip.len = self.wx(if self.last_shake.len > 0.0 { self.last_shake.len } else { 40.0 });
                if shake_clip == ClipId::Purr360 {
                    self.shake_armed = true;
                    self.clip.far = 0.0;
                }
                self.soft_done = true;
            }
        }

        let target_rate = if self.now_ms < self.roll.demo {
            1800.0
        } else {
            self.roll.d.abs() / dt
        };
        self.roll.rate += (target_rate - self.roll.rate) * (1.0 - (-dt / 0.14).exp());
        self.roll.d = 0.0;

        let rolling = self.now_ms < self.roll.until;
        if rolling && (self.swat.is_some() || self.dash_swat_queue.is_some()) {
            self.roll.until += dt as f64 * 1000.0;
        }
        if rolling
            && !matches!(self.clip.name, ClipId::Roll | ClipId::SpinFall)
            && self.swat.is_none()
            && self.dash_swat_queue.is_none()
            && self.stretch.is_none()
        {
            self.turn_to = None;
            self.pending_rest = None;
            self.switch_clip(ClipId::Roll, 0.15, 0.0);
            self.roll.v = 0.0;
            self.roll.sum = 0.0;
            let roll_yaw = 65.0 * DEG * if self.yaw.sin() > 0.0 { 1.0 } else { -1.0 };
            if self.dash.is_none() && self.smooth_speed < WALK_ON {
                self.turn_to = Some((roll_yaw, 260.0 / self.reach));
            }
        }

        let clip_meta = self.clip.name.meta();
        let dur = if self.reduced_motion && matches!(self.clip.name, ClipId::SpinFall | ClipId::Purr360) {
            1.5
        } else {
            clip_meta.duration
        };

        match self.clip.name {
            ClipId::SpinFall => {
                self.clip.t += dt / dur;
                self.still_time = 0.0;
                self.still_x = self.ptr_x;
                self.still_y = self.ptr_y;
                if self.clip.t >= 1.0 {
                    self.switch_clip(ClipId::Idle, 0.12, 0.0);
                    self.gait = ClipId::Idle;
                    self.idle_phase = 0.0;
                    self.hard_until = self.now_ms + COOLDOWN_S as f64 * 1000.0;
                    self.shake_armed = false;
                    if (self.wx(self.ptr_x) - self.tx).hypot(self.wz(self.ptr_y) - self.tz) > self.reach + 30.0 {
                        self.start_dash();
                    }
                }
            }
            ClipId::Purr360 => {
                self.clip.t += dt / dur;
                self.still_time = 0.0;
                self.still_x = self.ptr_x;
                self.still_y = self.ptr_y;
                let far = (self.wx(self.ptr_x) - self.clip.hx).hypot(self.wz(self.ptr_y) - self.clip.hz)
                    > (self.clip.len * 1.2).max(80.0);
                self.clip.far = if far { self.clip.far + dt } else { 0.0 };
                let broke = self.clip.far > 0.14;
                if self.clip.t >= 1.0 || broke {
                    self.switch_clip(ClipId::Idle, if broke { 0.14 } else { 0.1 }, 0.0);
                    self.gait = ClipId::Idle;
                    self.idle_phase = 0.0;
                    self.soft_until = self.now_ms + COOLDOWN_S as f64 * 1000.0;
                }
            }
            ClipId::Wake => {
                let fast = !self.clip.full;
                let eff_dur = if fast { FAST_WAKE / self.rise_at } else { dur };
                self.clip.t += dt / eff_dur;
                if self.clip.full && (moved_px > RUN_WAKE_PX.max(self.still_slop) || (v_px > 260.0 && moved_px > self.still_slop + 8.0)) {
                    self.wake_up(true);
                }
                if (fast && self.clip.t >= self.rise_at) || (!fast && self.clip.t >= 1.0) {
                    self.switch_clip(ClipId::Idle, if fast { 0.18 } else { 0.05 }, 0.0);
                    self.gait = ClipId::Idle;
                    self.idle_phase = 0.0;
                    self.still_time = 0.0;
                    self.still_x = self.ptr_x;
                    self.still_y = self.ptr_y;
                    self.still_slop = 0.0;
                }
            }
            ClipId::Sit | ClipId::LieDown | ClipId::Sleep => {
                self.clip.t += dt / dur;
                if moved || self.retreat.is_some() || (self.is_loading() && self.swat.is_none()) {
                    let fast = moved_px > RUN_WAKE_PX || v_px > 260.0 || self.is_loading() || self.retreat.is_some();
                    self.wake_up(fast);
                } else if self.clip.name == ClipId::LieDown && self.clip.t >= 1.0 {
                    self.switch_clip(ClipId::Sleep, 0.05, 0.0);
                } else if self.clip.name == ClipId::Sit && self.still_time > SLEEP_AFTER {
                    self.switch_clip(ClipId::LieDown, 0.12, self.sit_at);
                }
            }
            ClipId::Loading => {
                self.clip.t += dt / dur;
            }
            ClipId::Roll => {
                self.still_time = 0.0;
                if self.reduced_motion {
                    if !rolling && self.now_ms >= self.roll.demo {
                        self.roll.demo = -1e9;
                        self.switch_clip(ClipId::Idle, 0.26, 0.0);
                        self.gait = ClipId::Idle;
                        self.idle_phase = 0.0;
                        self.still_x = self.ptr_x;
                        self.still_y = self.ptr_y;
                        self.still_slop = 0.0;
                    }
                } else {
                    let active_roll = rolling || self.now_ms < self.roll.demo;
                    let target_v = if active_roll {
                        let spd_k = smoothstep(ROLL_PX[0], ROLL_PX[1], self.roll.rate);
                        self.roll.dir * mix(ROLL_RATE[0], ROLL_RATE[1], spd_k)
                    } else {
                        let s = if self.roll.v != 0.0 { self.roll.v.signum() } else { self.roll.dir };
                        s * self.roll.v.abs().max(ROLL_FINISH)
                    };
                    self.roll.v += (target_v - self.roll.v) * (1.0 - (-dt / 0.07).exp());
                    let a0 = self.clip.t - ROLL_UP;
                    self.clip.t += self.roll.v * dt;
                    self.roll.sum += self.roll.v.abs() * dt;
                    let a1 = self.clip.t - ROLL_UP;
                    let crossed_up = a0.floor() != a1.floor();
                    if !active_roll && crossed_up && self.roll.sum > 0.6 {
                        self.clip.t = ROLL_UP;
                        self.roll.v = 0.0;
                        self.roll.sum = 0.0;
                        self.roll.demo = -1e9;
                        self.switch_clip(ClipId::Idle, 0.26, 0.0);
                        self.gait = ClipId::Idle;
                        self.idle_phase = 0.0;
                        self.still_x = self.ptr_x;
                        self.still_y = self.ptr_y;
                        self.still_slop = 0.0;
                    }
                }
            }
            _ => {}
        }

        if moved && self.clip.name != ClipId::Wake {
            self.still_time = 0.0;
            self.still_x = self.ptr_x;
            self.still_y = self.ptr_y;
            self.still_slop = 0.0;
            if self.turn_to.is_some() && moved_px > 0.0 {
                self.turn_to = None;
            }
        }
        if self.swat.is_some() || self.dash.is_some() {
            self.still_time = self.still_time.min(0.05);
        }
        if self.retreat.is_some() {
            self.still_time = 0.0;
        }

        let loading_now = self.is_loading();
        if let Some(st) = self.stretch.as_mut() {
            st.off += ((if st.on { st.dy } else { 0.0 }) - st.off) * (1.0 - (-dt / 0.06).exp());
        }
        let off_y = self.stretch.as_ref().map_or(0.0, |s| s.off);
        let nx = self.wx(self.ptr_x);
        let nz = self.wz(self.ptr_y + off_y);
        let hvx = vx_px / self.scale;
        let hvz = vy_px / (self.scale * SIN_E);
        let (ax, az, hvx, hvz) = if let Some(mut rt) = self.retreat {
            if self.clip.name == ClipId::Idle && self.turn_to.is_none() {
                let dx = rt.end_x - rt.lure_x;
                let dz = rt.end_z - rt.lure_z;
                let rem = dx.hypot(dz);
                let step = (340.0 * dt).min(rem);
                if rem > 1e-4 {
                    rt.lure_x += dx / rem * step;
                    rt.lure_z += dz / rem * step;
                }
            }
            let pet_sx = self.px(self.tx);
            rt.offscreen = if rt.side_right {
                pet_sx >= rt.sx + rt.sw + 135.0 * self.scale
            } else {
                pet_sx <= rt.sx - 135.0 * self.scale
            };
            self.retreat = Some(rt);
            (rt.lure_x, rt.lure_z, 0.0, 0.0)
        } else if self.clip.name == ClipId::Purr360 {
            (self.clip.hx, self.clip.hz, 0.0, 0.0)
        } else {
            (nx, nz, hvx, hvz)
        };

        if self.pending_rest.is_some() && (moved || self.clip.name != ClipId::Idle) {
            self.pending_rest = None;
        }
        if let Some(rest_clip) = self.pending_rest {
            if self.turn_to.is_none()
                && (nx - self.tx - self.reach * self.yaw.sin())
                    .hypot(nz - self.tz - self.reach * self.yaw.cos())
                    < 6.0
            {
                let target_yaw = self.face_rest_yaw();
                if wrap_angle(target_yaw - self.yaw).abs() > 0.05 {
                    self.turn_to = Some((target_yaw, 150.0 / self.reach));
                } else {
                    self.enter_rest(rest_clip);
                }
            }
        }

        let can_idle_turn = self.clip.name == ClipId::Idle
            && self.stretch.is_none()
            && self.swat.is_none()
            && self.dash.is_none()
            && self.gait == ClipId::Idle
            && self.pending_rest.is_none();
        if can_idle_turn
            && self.turn_to.is_none()
            && self.still_time > (if loading_now { 0.2 } else { FACE_AFTER })
        {
            let target_yaw = self.face_rest_yaw();
            if wrap_angle(target_yaw - self.yaw).abs() > 0.25 {
                self.turn_to = Some((target_yaw, 95.0 / self.reach));
            }
        }
        if can_idle_turn && self.turn_to.is_none() && self.meow.as_ref().is_some_and(|m| m.t < 0.5) && self.yaw.cos() < 0.45 {
            self.turn_to = Some((self.face_rest_yaw(), 330.0 / self.reach));
        }
        if let Some((to, _)) = self.turn_to {
            if wrap_angle(to - self.yaw).abs() < 0.03 || self.swat.is_some() {
                self.turn_to = None;
            }
        }

        if self.clip.name == ClipId::SpinFall && self.clip.t > 0.05 && self.clip.t < 0.4 {
            let k = (dt / (0.4 - self.clip.t) / ClipId::SpinFall.meta().duration).min(1.0);
            self.yaw = wrap_angle(self.yaw + wrap_angle(HEADING_DEFAULT - self.yaw) * k);
            self.goal_yaw = self.yaw;
        }

        let is_resting = matches!(self.clip.name, ClipId::Sit | ClipId::LieDown | ClipId::Sleep);
        if self.clip.name != ClipId::SpinFall && !is_resting && !(self.clip.name == ClipId::Wake && self.clip.full) {
            let substeps = ((dt / 0.006).ceil() as usize).max(1);
            let sub_dt = dt / substeps as f32;
            let mut sum_lx = 0.0f32;
            let mut sum_lz = 0.0f32;
            let start_cx = self.cx;
            let start_cz = self.cz;
            for i in 1..=substeps {
                let f = i as f32 / substeps as f32;
                self.step_steer(sub_dt, mix(start_cx, ax, f), mix(start_cz, az, f), hvx, hvz, 0.0);
                sum_lx += self.lx / substeps as f32;
                sum_lz += self.lz / substeps as f32;
            }
            self.lx = sum_lx;
            self.lz = sum_lz;
        } else {
            self.lx = 0.0;
            self.lz = 0.0;
            self.yaw_vel *= (-dt / 0.05).exp();
        }
        self.cx = ax;
        self.cz = az;

        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        let proj_len = sy.hypot(cy * 0.72);
        let fwd_vel = self.lx * sy + self.lz * cy;
        let lat_vel = self.lx * cy - self.lz * sy;
        let total_vel = self.lx.hypot(self.lz);
        self.smooth_speed += (fwd_vel.hypot(0.45 * lat_vel) - self.smooth_speed) * (1.0 - (-dt / 0.045).exp());

        if self.dash_swat_queue.is_some() {
            let rem = (nx - self.tx).hypot(nz - self.tz) - self.reach;
            let eta = self.dash.map_or(0.0, |(v, _)| rem / v.max(1.0));
            if self.dash.is_none() || eta < 0.07 {
                let items = self.dash_swat_queue.take().unwrap();
                for side in items {
                    self.queue_swat(side);
                }
            }
        }

        let k_speed = self.smooth_speed * proj_len;
        if self.clip.name == ClipId::Idle {
            let prev_g = self.gait;
            if self.stretch.is_some() && self.gait == ClipId::Run {
                self.gait = ClipId::Walk;
            }
            self.gait_hold = if k_speed < WALK_OFF { self.gait_hold + dt } else { 0.0 };
            if self.reduced_motion {
                self.gait = if k_speed > WALK_ON {
                    ClipId::Walk
                } else if self.gait_hold > 0.05 {
                    ClipId::Idle
                } else {
                    self.gait
                };
            } else if self.gait == ClipId::Run {
                if k_speed < RUN_OFF {
                    self.gait = if k_speed < WALK_ON { ClipId::Idle } else { ClipId::Walk };
                }
            } else if k_speed > RUN_ON && self.stretch.is_none() {
                self.run_hold += dt;
                if self.run_hold > 0.07 * (1.0 - smoothstep(190.0, 290.0, k_speed)) {
                    self.gait = ClipId::Run;
                }
            } else if self.gait == ClipId::Walk {
                if self.gait_hold > 0.05 {
                    self.gait = ClipId::Idle;
                }
            } else if k_speed > WALK_ON && self.turn_to.is_none() {
                self.gait = ClipId::Walk;
            }
            if k_speed <= RUN_ON {
                self.run_hold = 0.0;
            }
            if self.gait != prev_g {
                if self.gait == ClipId::Idle {
                    self.idle_phase = 0.0;
                    self.start_trans(0.17);
                } else {
                    self.gait_phase = self.best_gait_phase(self.gait);
                    self.start_trans(if prev_g == ClipId::Idle { 0.13 } else { 0.11 });
                }
            }
            if self.gait == ClipId::Idle {
                self.idle_phase += dt / ClipId::Idle.meta().duration;
            }
        }

        let mut stride_stretch = 1.0f32;
        let mut run_over = 0.0f32;
        let mut air_target = 0.0f32;
        if self.clip.name == ClipId::Idle && self.gait != ClipId::Idle {
            let gf = if self.gait == ClipId::Run { &self.run_facts } else { &self.walk_facts };
            let ease = if self.gait == ClipId::Run { EASE_RUN } else { EASE_WALK };
            let rate = if self.gait == ClipId::Run { RUN_RATE } else { WALK_RATE };
            let max_s = mix(1.32, 1.8, cy.powi(4));
            stride_stretch = clamp(self.smooth_speed / (gf.stride * ease), 1.0, max_s);
            let mut m = (if fwd_vel.abs() > 0.4 * total_vel { fwd_vel } else { 0.0 }) / (gf.stride * stride_stretch);
            let max_r = rate * 1.02;
            run_over = if self.gait == ClipId::Run || self.reduced_motion {
                smoothstep(1.0, 1.25, m.abs() / max_r)
            } else {
                0.0
            };
            if self.gait == ClipId::Run && run_over > 0.0 {
                let sv = clamp(m.abs() / max_r, 1.0, 4.0);
                let air = gf.air_at(self.gait_phase);
                m = m.signum()
                    * if air >= 0.0 {
                        mix(max_r, 2.7, smoothstep(1.0, 2.0, sv))
                    } else {
                        max_r * mix(1.0, 1.45, smoothstep(1.0, 2.0, sv))
                    };
                air_target = if air >= 0.0 {
                    (PI * air).sin() * 9.0 * smoothstep(1.0, 2.4, sv)
                } else {
                    0.0
                };
            } else {
                m = clamp(m, -max_r, max_r);
            }
            if self.gait == ClipId::Run && m.abs() < 1.6 && m >= -0.3 {
                m = 1.6;
            }
            self.gait_phase = frac(self.gait_phase + m * dt);
        }
        self.air_hop += (air_target - self.air_hop) * (1.0 - (-dt / 0.03).exp());

        if self.clip.name == ClipId::Idle
            && self.swat.is_none()
            && self.dash_swat_queue.is_none()
            && self.dash.is_none()
            && self.turn_to.is_none()
            && self.gait == ClipId::Idle
            && self.pending_rest.is_none()
            && (can_idle_turn || self.reduced_motion)
        {
            if loading_now && self.still_time > 0.22 {
                self.switch_clip(ClipId::Loading, 0.3, 0.0);
            } else if !loading_now && self.still_time > SIT_AFTER {
                self.switch_clip(ClipId::Sit, 0.34, 0.0);
            }
        }
        if self.clip.name == ClipId::Loading {
            if moved {
                self.switch_clip(ClipId::Idle, 0.16, 0.0);
                self.gait = ClipId::Idle;
                self.idle_phase = 0.0;
            } else if !loading_now {
                let ct = frac(self.clip.t);
                self.switch_clip(ClipId::Sit, 0.2, ct);
                self.still_time = self.still_time.max(SIT_AFTER);
            }
        }

        // Base pose sampling
        let mut pose = if self.clip.name == ClipId::Idle {
            if self.gait == ClipId::Idle {
                eval_clip(self.kind, ClipId::Idle, if self.reduced_motion { 0.0 } else { frac(self.idle_phase) }, self.yaw)
            } else if self.reduced_motion && run_over > 0.0 {
                eval_clip(self.kind, ClipId::Idle, 0.0, self.yaw)
            } else {
                let mut p = eval_clip(self.kind, self.gait, self.gait_phase, self.yaw);
                if stride_stretch > 1.0 {
                    let gf = if self.gait == ClipId::Run { &self.run_facts } else { &self.walk_facts };
                    for leg in 0..4 {
                        let m = gf.mid_z[leg];
                        p.leg_mut(leg).z = m + (p.leg(leg).z - m) * stride_stretch;
                    }
                }
                p
            }
        } else if self.reduced_motion && self.clip.name == ClipId::Roll {
            eval_clip(self.kind, ClipId::Roll, 0.86, self.yaw)
        } else if self.reduced_motion && matches!(self.clip.name, ClipId::SpinFall | ClipId::Purr360) {
            let mut p = eval_clip(
                self.kind,
                self.clip.name,
                if self.clip.name == ClipId::SpinFall { 0.74 } else { 0.5 },
                self.yaw,
            );
            if self.clip.name == ClipId::Purr360 {
                p.root.yaw = 0.0;
            }
            p
        } else {
            let u = if self.clip.name.meta().is_loop {
                frac(self.clip.t)
            } else {
                self.clip.t.min(1.0)
            };
            eval_clip(self.kind, self.clip.name, u, self.yaw)
        };

        // Swat overlay
        self.apply_swat(&mut pose, dt);

        // Stretch/grab overlay
        if let Some(mut st) = self.stretch.take() {
            let in_reach = self.dash.is_none() && (nx - self.tx).hypot(nz - self.tz) < self.reach + 34.0;
            st.t += dt;
            let goal = if st.on && in_reach && self.clip.name == ClipId::Idle { 1.0 } else { 0.0 };
            st.g += (goal - st.g) * (1.0 - (-dt / 0.075).exp());
            if self.clip.name != ClipId::SpinFall && (st.on || st.g >= 0.01) {
                let sp = stretch_at(
                    self.kind,
                    if self.reduced_motion { 0.0 } else { frac(st.t / ClipId::Stretch.meta().duration) },
                    st.h,
                );
                let g = st.g;
                pose.pelvis.x = mix(pose.pelvis.x, sp.pelvis.x, g * 0.85);
                pose.pelvis.y = mix(pose.pelvis.y, sp.pelvis.y, g * 0.85);
                pose.pelvis.z = mix(pose.pelvis.z, sp.pelvis.z, g * 0.85);
                pose.pelvis.roll = mix(pose.pelvis.roll, sp.pelvis.roll, g * 0.85);
                pose.chest.x = mix(pose.chest.x, sp.chest.x, g * 0.9);
                pose.chest.y = mix(pose.chest.y, sp.chest.y, g * 0.9);
                pose.chest.z = mix(pose.chest.z, sp.chest.z, g * 0.9);
                pose.chest.roll = mix(pose.chest.roll, sp.chest.roll, g * 0.9);
                pose.head.x = mix(pose.head.x, sp.head.x, g * 0.9);
                pose.head.y = mix(pose.head.y, sp.head.y, g * 0.9);
                pose.head.z = mix(pose.head.z, sp.head.z, g * 0.9);
                pose.head.yaw = mix(pose.head.yaw, sp.head.yaw, g * 0.9);
                pose.head.pitch = mix(pose.head.pitch, sp.head.pitch, g * 0.9);
                pose.head.roll = mix(pose.head.roll, sp.head.roll, g * 0.9);
                pose.ear_l.pitch = mix(pose.ear_l.pitch, sp.ear_l.pitch, g);
                pose.ear_l.splay = mix(pose.ear_l.splay, sp.ear_l.splay, g);
                pose.ear_r.pitch = mix(pose.ear_r.pitch, sp.ear_r.pitch, g);
                pose.ear_r.splay = mix(pose.ear_r.splay, sp.ear_r.splay, g);
                pose.tail.lift = mix(pose.tail.lift, sp.tail.lift, g * 0.9);
                pose.tail.side = mix(pose.tail.side, sp.tail.side, g * 0.9);
                pose.tail.curl_up = mix(pose.tail.curl_up, sp.tail.curl_up, g * 0.9);
                pose.tail.curl_side = mix(pose.tail.curl_side, sp.tail.curl_side, g * 0.9);
                pose.leg_bl.z += -5.0 * g;
                pose.leg_br.z += -5.0 * g;
                for idx in [0, 1] {
                    let s_l = sp.leg(idx);
                    let d_l = pose.leg_mut(idx);
                    d_l.x = mix(d_l.x, s_l.x, g);
                    d_l.y = mix(d_l.y, s_l.y, g);
                    d_l.z = mix(d_l.z, s_l.z, g);
                    d_l.curl = mix(d_l.curl, s_l.curl, g);
                }
                self.stretch = Some(st);
            }
        }

        // Meow overlay
        if let Some(mut m) = self.meow.take() {
            m.t += dt / ClipId::Meow.meta().duration;
            m.clock += dt;
            m.loud += (m.to - m.loud) * (1.0 - (-dt / 0.05).exp());
            self.still_time = self.still_time.min(0.1);
            if m.t < 1.0 && self.clip.name != ClipId::SpinFall {
                apply_scream(self.kind, &mut pose, meow_at(m.t), m.loud, if self.reduced_motion { 0.0 } else { m.clock });
                self.meow = Some(m);
            }
        }

        // Quintic transition blending
        self.ch_next = pose.channels();
        if let Some(mut tr) = self.trans.take() {
            if tr.fresh {
                tr.fresh = false;
                for i in 0..N_CHANNELS {
                    let mut diff = self.ch_cur[i] - self.ch_next[i];
                    let mut vel = self.ch_cur[i] - self.ch_prev[i];
                    if IS_ANGLE_CH[i] {
                        diff = wrap_angle(diff);
                        vel = wrap_angle(vel);
                    }
                    vel /= self.last_dt;
                    let max_v = 3.0 * diff.abs() / tr.dur;
                    self.ch_diff[i] = diff;
                    self.ch_vel[i] = vel.signum() * vel.abs().min(if vel * diff > 0.0 { max_v * 0.5 } else { max_v });
                }
            }
            tr.t += dt;
            let (h0, h1) = quintic_hermite(tr.dur, tr.t);
            let (t0, t1) = quintic_hermite(tr.dur * 1.6, tr.t);
            for i in 0..N_CHANNELS {
                let (k0, k1) = if i >= CH_TAIL_START && i < CH_TAIL_END { (t0, t1) } else { (h0, h1) };
                self.ch_next[i] += self.ch_diff[i] * k0 + self.ch_vel[i] * k1;
            }
            pose.set_channels(&self.ch_next);
            pose.fx.zzz = clamp(pose.fx.zzz, 0.0, 1.0);
            pose.fx.hearts = clamp(pose.fx.hearts, 0.0, 1.0);
            pose.fx.stars = clamp(pose.fx.stars, 0.0, 1.0);
            pose.fx.impact_l = clamp(pose.fx.impact_l, 0.0, 1.0);
            pose.fx.impact_r = clamp(pose.fx.impact_r, 0.0, 1.0);
            pose.fx.purr = clamp(pose.fx.purr, 0.0, 1.0);
            pose.fx.meow = clamp(pose.fx.meow, 0.0, 1.0);
            pose.fx.loud = clamp(pose.fx.loud, 0.0, 1.0);
            pose.eyes.open = clamp(pose.eyes.open, 0.0, 1.0);
            pose.eyes.happy = clamp(pose.eyes.happy, 0.0, 1.0);
            pose.eyes.dizzy = clamp(pose.eyes.dizzy, 0.0, 1.0);
            let zero_roll = pose.root.roll == 0.0;
            for idx in 0..4 {
                let l = pose.leg_mut(idx);
                l.curl = clamp(l.curl, 0.0, 1.0);
                if zero_roll {
                    l.y = l.y.max(0.0);
                }
            }
            if tr.t < tr.dur * 1.6 {
                self.trans = Some(tr);
            }
        }
        self.ch_prev = self.ch_cur;
        self.ch_cur = self.ch_next;
        self.last_dt = dt;

        if matches!(self.clip.name, ClipId::Sleep | ClipId::SpinFall | ClipId::Purr360) {
            self.fx_phase = pose.fx.phase;
        } else {
            self.fx_phase = frac(self.fx_phase + dt * 0.35);
            pose.fx.phase = self.fx_phase;
        }
        if self.clip.name == ClipId::SpinFall {
            self.eye_phase = pose.eyes.phase;
        } else {
            pose.eyes.phase = self.eye_phase;
        }

        // Spinner overlay
        self.spin_alpha += ((if loading_now { 1.0 } else { 0.0 }) - self.spin_alpha) * (1.0 - (-dt / 0.06).exp());
        if self.spin_alpha < 0.004 {
            self.spin_alpha = 0.0;
            self.spin_phase = 0.0;
        } else {
            self.spin_phase += dt * 1.25;
        }
        pose.spinner_alpha = (self.spin_alpha * 1.02).min(1.0);
        pose.spinner_phase = frac(0.75 + self.spin_phase);

        // Secondary inertia & eye gaze
        let gaze_x = if self.retreat.is_some() { ax } else { nx };
        let gaze_z = if self.retreat.is_some() { az } else { nz };
        self.apply_secondary(&mut pose, dt, hvx, hvz, gaze_x, gaze_z);

        self.wake_hop = (self.wake_hop - dt / 0.3).max(0.0);
        let turn_hop = if self.reduced_motion {
            0.0
        } else {
            4.5 * smoothstep(9.0, 15.0, self.yaw_vel.abs()) * if self.clip.name == ClipId::Idle { 1.0 } else { 0.0 }
        };
        let root_lift = if self.reduced_motion {
            0.0
        } else {
            self.air_hop + 11.0 * (PI * self.wake_hop).sin() + turn_hop
        };
        if root_lift > 0.0 {
            pose.root.y += root_lift;
            pose.shadow_scale *= 1.0 - 0.012 * root_lift;
            pose.shadow_alpha *= 1.0 - 0.015 * root_lift;
        }

        // Foot IK ground stepping & swat/stretch pinning
        self.apply_feet(&mut pose, dt, root_lift, run_over);
        pose.root.yaw += self.yaw;

        let state_clip = if self.clip.name == ClipId::SpinFall {
            ClipId::SpinFall
        } else if let Some(ref sw) = self.swat {
            sw.side.clip()
        } else if self.stretch.as_ref().is_some_and(|s| s.on) {
            ClipId::Stretch
        } else if self.meow.is_some() {
            ClipId::Meow
        } else if matches!(self.clip.name, ClipId::Purr360 | ClipId::Roll) {
            self.clip.name
        } else if loading_now {
            ClipId::Loading
        } else if self.clip.name == ClipId::Idle {
            if self.turn_to.is_some() { ClipId::Walk } else { self.gait }
        } else {
            self.clip.name
        };
        let state = PetState::from_clip(state_clip);
        let state_change = if state != self.last_state {
            let prev = self.last_state;
            self.last_state = state;
            Some((prev, state))
        } else {
            None
        };

        let mut hit = None;
        if let Some(ref mut sw) = self.swat {
            if sw.now {
                sw.now = false;
                hit = Some(HitEvent { side: sw.side, x: self.ptr_x, y: self.ptr_y });
            }
        }

        let grip = self.stretch.as_ref().filter(|s| s.g > 0.02).map(|s| GripInfo {
            x: self.px(s.x),
            y: self.py(s.z),
            g: s.g,
        });

        let out = ControllerOutput {
            pose,
            x: self.px(self.tx),
            y: self.py(self.tz),
            scale: self.scale,
            state,
            hotspot_x: self.ptr_x,
            hotspot_y: self.ptr_y,
            grip,
            away: (self.px(self.tx + self.reach * self.yaw.sin()) - self.ptr_x)
                .hypot(self.py(self.tz + self.reach * self.yaw.cos()) - self.ptr_y),
            state_change,
            hit,
            meow_event: self.pending_meow_ev.take(),
            offscreen: self.retreat.is_some_and(|r| r.offscreen),
        };
        self.last_output = Some(out.clone());
        out
    }

    fn apply_swat(&mut self, pose: &mut Pose, dt: f32) {
        let Some(mut sw) = self.swat.take() else {
            return;
        };
        let speed_mul = if self.swat_queue.is_empty() { 1.0 } else { 1.7 };
        sw.t += dt / sw.side.clip().meta().duration * if sw.t < HIT_T { speed_mul } else { speed_mul * 1.25 };
        if sw.t >= HIT_T && !sw.hit {
            sw.hit = true;
            sw.now = true;
            sw.hx = self.cx;
            sw.hz = self.cz;
        }
        if !self.swat_queue.is_empty() && sw.hit && !sw.now && sw.t > HIT_T + 0.08 {
            let next_side = self.swat_queue.pop_front().unwrap();
            self.swat = Some(SwatState {
                side: next_side,
                t: 0.1,
                hit: false,
                now: false,
                chained: true,
                hx: self.cx,
                hz: self.cz,
                mv: None,
            });
            self.start_trans(0.07);
            return;
        }
        if sw.t >= 1.0 {
            self.still_time = 0.0;
            return;
        }
        let sp = eval_clip(self.kind, sw.side.clip(), sw.t, self.yaw);
        let sp0 = eval_clip(self.kind, sw.side.clip(), 0.0, self.yaw);
        let k_mv = if self.gait == ClipId::Idle { 0.0 } else { 1.0 };
        let mv = sw.mv.map_or(k_mv, |m| m + (k_mv - m) * (1.0 - (-dt / 0.05).exp()));
        sw.mv = Some(mv);

        let f = (if sw.chained { 1.0 } else { smoothstep(0.0, 0.1, sw.t) }) * (1.0 - smoothstep(0.76, 1.0, sw.t));
        let sc = sp.channels();
        let s0 = sp0.channels();
        let mut dc = pose.channels();

        let leg_indices: &[usize] = match sw.side {
            SwatSide::Left => &[0],
            SwatSide::Right => &[1],
            SwatSide::Both => &[0, 1],
        };
        for i in 0..N_CHANNELS {
            // Skip shadow & spinner
            if i == 55 || i == 56 {
                continue;
            }
            let is_active_leg = (i >= 26 && i < 30 && leg_indices.contains(&0))
                || (i >= 30 && i < 34 && leg_indices.contains(&1));
            if is_active_leg {
                dc[i] = mix(dc[i], sc[i], f);
                continue;
            }
            let u = if i >= 57 {
                1.0
            } else if i >= 26 && i < 42 {
                1.0 - mv
            } else if i >= 8 && i < 12 {
                1.0 - 0.55 * mv
            } else if i < 8 {
                1.0 - 0.6 * mv
            } else if i >= 12 && i < 16 {
                1.0 - 0.3 * mv
            } else {
                1.0 - 0.15 * mv
            };
            dc[i] += (sc[i] - s0[i]) * u;
        }
        pose.set_channels(&dc);
        self.swat = Some(sw);
    }

    fn apply_secondary(&mut self, pose: &mut Pose, dt: f32, hvx: f32, hvz: f32, nx: f32, nz: f32) {
        let active = self.clip.name == ClipId::Idle && !self.reduced_motion;
        let target_w = if active {
            1.0
        } else if matches!(self.clip.name, ClipId::Sit | ClipId::Loading) {
            0.25
        } else {
            0.0
        };
        self.sec_w += (target_w - self.sec_w) * (1.0 - (-dt / 0.09).exp());

        let sub = dt / 4.0;
        for _ in 0..4 {
            let k = 1.0 - (-sub / 0.03).exp();
            self.lag_vx += (self.lx - self.lag_vx) * k;
            self.lag_vz += (self.lz - self.lag_vz) * k;
            self.lag_ax += ((self.lag_vx - self.lag_tx) * 300.0 - self.lag_ax * 17.0) * sub;
            self.lag_az += ((self.lag_vz - self.lag_tz) * 300.0 - self.lag_az * 17.0) * sub;
            self.lag_tx += self.lag_ax * sub;
            self.lag_tz += self.lag_az * sub;
            self.lag_yaw_v += ((clamp(self.yaw_vel, -9.0, 9.0) * 0.075 - self.lag_yaw_x) * 210.0 - self.lag_yaw_v * 13.0) * sub;
            self.lag_yaw_x += self.lag_yaw_v * sub;
        }
        if self.reduced_motion {
            return;
        }
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        let uax = self.lag_tx - self.lag_vx;
        let uaz = self.lag_tz - self.lag_vz;
        let w = self.sec_w;
        let o = soft_cap((uax * sy + uaz * cy) * 0.02, 6.0) * w;
        let h = soft_cap((uax * cy - uaz * sy) * 0.016, 4.0) * w;

        pose.pelvis.z += o * 0.4;
        pose.chest.z += o * 0.8;
        pose.head.z += o * 1.35;
        pose.head.y -= o.abs() * 0.3;
        pose.chest.y -= o.abs() * 0.15;
        pose.head.pitch += o * 0.022;
        pose.pelvis.x += h * 0.3;
        pose.chest.x += h * 0.6;
        pose.head.x += h * 1.1;
        pose.head.roll -= h * 0.02;
        pose.ear_l.pitch += (-o).max(0.0) * 0.02;
        pose.ear_r.pitch += (-o).max(0.0) * 0.02;

        let aa = soft_cap(self.lag_yaw_x, 0.75) * w;
        pose.tail.side -= aa * 0.6;
        pose.tail.curl_side -= aa * 1.5;
        pose.tail.curl_up += soft_cap(o * 0.05, 0.3);

        let ma = nx + hvx * LOOK_AHEAD - self.tx;
        let mz = nz + hvz * LOOK_AHEAD - self.tz;
        let dist = ma.hypot(mz);
        let (mut gy, mut ex, mut ey) = (0.0f32, 0.0f32, 0.0f32);
        if active && dist > 0.5 * self.reach {
            let sa = wrap_angle(ma.atan2(mz) - self.yaw);
            gy = clamp(sa, -0.85, 0.85) * if sa.abs() > 2.6 { 0.3 } else { 1.0 };
            ex = clamp(sa * 1.4, -1.0, 1.0);
            ey = -clamp((self.reach - dist) / self.reach, 0.0, 0.6) + if self.swat.is_some() { -0.35 } else { 0.0 };
        }
        let k_eye = 1.0 - (-dt / 0.055).exp();
        self.sec_yaw += (gy * 0.8 - self.sec_yaw) * k_eye;
        self.sec_ex += (ex - self.sec_ex) * k_eye;
        self.sec_ey += (ey - self.sec_ey) * k_eye;
        pose.head.yaw += self.sec_yaw * w;
        pose.head.roll -= self.sec_yaw * 0.12 * w;
        pose.eyes.look_x = clamp(pose.eyes.look_x + self.sec_ex * w, -1.0, 1.0);
        pose.eyes.look_y = clamp(pose.eyes.look_y + self.sec_ey * w, -1.0, 1.0);
    }

    fn apply_feet(&mut self, pose: &mut Pose, dt: f32, root_lift: f32, run_over: f32) {
        let m = self.yaw + pose.root.yaw;
        let ca = m.cos();
        let sa = m.sin();
        let kx = self.tx + pose.root.x;
        let kz = self.tz + pose.root.z;
        let grounded_clip = matches!(self.clip.name, ClipId::Idle | ClipId::Sit | ClipId::Loading);
        let ba = root_lift > 1.2 || !grounded_clip;
        let aa = self.smooth_speed < 14.0 && self.yaw_vel.abs() < 0.6;
        let spd = self.lx.hypot(self.lz * F_Q) + self.yaw_vel.abs() * 20.0;
        let step_dur = clamp(0.17 - spd * 0.0002, 0.09, 0.17);

        let pin_mask: u8 = if let Some(ref sw) = self.swat {
            match sw.side {
                SwatSide::Left => 1,
                SwatSide::Right => 2,
                SwatSide::Both => 3,
            }
        } else if self.stretch.as_ref().is_some_and(|s| s.g > 0.02) {
            3
        } else {
            0
        };
        let is_pin = |idx: usize| -> bool { (pin_mask & (1 << idx)) != 0 };

        let active_steps: usize = self.feet.iter().filter(|f| f.step.is_some()).count();
        let mut candidates = [(0.0f32, 0usize); 4];
        let mut cand_n = 0usize;

        for idx in 0..4 {
            let l = *pose.leg(idx);
            let bx = kx + l.x * ca + l.z * sa;
            let bz = kz - l.x * sa + l.z * ca;
            let pin = is_pin(idx);
            let f = &mut self.feet[idx];
            if !f.init {
                *f = FootState {
                    x: bx,
                    z: bz,
                    y: l.y,
                    bx,
                    bz,
                    rx: 0.0,
                    rz: 0.0,
                    h: 0.0,
                    curl: l.curl,
                    step: None,
                    down: true,
                    init: true,
                };
            }
            f.bx = bx;
            f.bz = bz;
            f.curl = l.curl;
            if ba || l.y > 0.9 || pin {
                f.step = None;
                f.down = false;
                let decay = (-dt / if pin { 0.03 } else if ba { 0.05 } else { 0.04 }).exp();
                f.rx *= decay;
                f.rz *= decay;
                f.h *= decay;
            } else if let Some(mut s) = f.step {
                s.u = (s.u + dt / s.dur).min(1.0);
                let ka = smoothstep(0.0, 1.0, s.u);
                let dq = if s.tx.is_none() { 1.0 } else { 1.0 - smoothstep(0.35, 0.7, s.u) };
                let bq = bx + clamp(self.lx * s.dur * 0.6, -14.0, 14.0);
                let qv = bz + clamp(self.lz * s.dur * 0.6, -14.0, 14.0);
                let ntx = if dq == 1.0 { bq } else { mix(s.tx.unwrap(), bq, dq) };
                let ntz = if dq == 1.0 { qv } else { mix(s.tz.unwrap(), qv, dq) };
                s.tx = Some(ntx);
                s.tz = Some(ntz);
                f.rx = mix(s.x, ntx, ka) - bx;
                f.rz = mix(s.z, ntz, ka) - bz;
                f.h = s.h * (PI * s.u).sin();
                f.curl = f.curl.max(0.5 * (PI * s.u).sin());
                if s.u >= 1.0 {
                    f.step = None;
                    f.down = true;
                    f.h = 0.0;
                } else {
                    f.step = Some(s);
                }
            } else {
                if f.down {
                    f.rx = f.x - bx;
                    f.rz = f.z - bz;
                } else {
                    f.down = true;
                }
                f.h *= (-dt / 0.03).exp();
                if run_over > 0.0 && self.gait != ClipId::Idle {
                    let decay = (-dt / 0.05 * run_over).exp();
                    f.rx *= decay;
                    f.rz *= decay;
                }
                candidates[cand_n] = (f.rx.hypot(f.rz * F_Q), idx);
                cand_n += 1;
            }
        }

        candidates[..cand_n].sort_by(|a, b| b.0.total_cmp(&a.0));
        let opp = [1usize, 0, 3, 2];
        let ma = if aa && self.gait == ClipId::Idle { SETTLE_AT } else { STEP_AT };
        let step_mx = STEP_MAX * if self.gait == ClipId::Run { 1.4 } else { 1.0 };
        let mut cur_steps = active_steps;
        for &(dist, idx) in &candidates[..cand_n] {
            if dist > step_mx || (dist > ma && cur_steps < 2 && self.feet[opp[idx]].step.is_none()) {
                let f = &mut self.feet[idx];
                f.step = Some(StepAnim {
                    u: 0.0,
                    dur: if dist > step_mx { step_dur * 0.75 } else { step_dur },
                    x: f.x,
                    z: f.z,
                    tx: None,
                    tz: None,
                    h: clamp(3.0 + dist * 0.35, 3.0, 9.0),
                });
                cur_steps += 1;
            }
        }

        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        for idx in 0..4 {
            let mut px = self.feet[idx].bx + self.feet[idx].rx;
            let mut pz = self.feet[idx].bz + self.feet[idx].rz;
            let pin = is_pin(idx);
            if pin {
                if let Some(ref mut st) = self.stretch {
                    if self.swat.is_none() {
                        let g = st.g;
                        let mut hvx = self.cx - (self.tx + self.reach * sy);
                        let mut hvz = self.cz - (self.tz + self.reach * cy);
                        let len = hvx.hypot(hvz);
                        if len > 26.0 {
                            hvx *= 26.0 / len;
                            hvz *= 26.0 / len;
                        }
                        st.x = self.tx + self.reach * sy + hvx;
                        st.z = self.tz + self.reach * cy + hvz;
                        px += hvx * g;
                        pz += hvz * g;
                        pose.chest.x += (hvx * cy - hvz * sy) * 0.15 * g;
                        pose.chest.z += (hvx * sy + hvz * cy) * 0.15 * g;
                    }
                } else if let Some(ref sw) = self.swat {
                    let hit_pose = eval_clip(self.kind, sw.side.clip(), HIT_T, self.yaw);
                    let ref_leg = hit_pose.leg(idx);
                    let qv_x = if sw.side == SwatSide::Both { 0.0 } else { ref_leg.x };
                    let qv_z = ref_leg.z + 1.8;
                    let w_cnt = if sw.side == SwatSide::Both { 0.125 } else { 0.25 };
                    let yq = smoothstep(0.12, HIT_T, sw.t) * (1.0 - smoothstep(0.56, 0.86, sw.t));
                    let tx = if sw.hit { sw.hx } else { self.cx };
                    let tz = if sw.hit { sw.hz } else { self.cz };
                    let mut dx = tx - (self.tx + qv_x * cy + qv_z * sy);
                    let mut dz = tz - (self.tz - qv_x * sy + qv_z * cy);
                    let len = dx.hypot(dz);
                    if len > 26.0 {
                        dx *= 26.0 / len;
                        dz *= 26.0 / len;
                    }
                    px += dx * yq;
                    pz += dz * yq;
                    pose.chest.x += (dx * yq * cy - dz * yq * sy) * w_cnt;
                    pose.chest.z += (dx * yq * sy + dz * yq * cy) * w_cnt;
                }
            }
            let f = &mut self.feet[idx];
            f.x = px;
            f.z = pz;
            f.y = pose.leg(idx).y + f.h;
            let dx = px - kx;
            let dz = pz - kz;
            let leg = pose.leg_mut(idx);
            leg.x = dx * ca - dz * sa;
            leg.z = dx * sa + dz * ca;
            leg.y = f.y;
            leg.curl = f.curl;
        }
    }

}
