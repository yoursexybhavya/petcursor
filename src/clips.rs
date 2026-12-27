use crate::math::{bump, clamp, frac, mix, smoothstep, win, DEG, TAU};
use crate::pose::{
    AnimalKind, Pose, CH_TAIL_END, CH_TAIL_START, N_CHANNELS,
};
use std::f32::consts::PI;
use std::sync::OnceLock;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ClipId {
    Idle = 0,
    Walk = 1,
    Run = 2,
    Sit = 3,
    Loading = 4,
    LieDown = 5,
    Sleep = 6,
    Wake = 7,
    PawLeft = 8,
    PawRight = 9,
    PawBoth = 10,
    SpinFall = 11,
    Purr360 = 12,
    Stretch = 13,
    Meow = 14,
    Roll = 15,
}

#[derive(Copy, Clone, Debug)]
pub struct ClipMeta {
    pub duration: f32,
    pub frames: usize,
    pub is_loop: bool,
    pub stride_length: f32,
}

pub const HIT_T: f32 = 0.4;
pub const REACH_Z: f32 = 40.0;
pub const WALK_STRIDE: f32 = 40.0;
pub const RUN_STRIDE: f32 = 100.0;
pub const MEOW_UP: f32 = 0.17;
pub const MEOW_DOWN: f32 = 0.72;
pub const MEOW_END: f32 = 0.95;

impl ClipId {
    pub const ALL: [ClipId; 16] = [
        ClipId::Idle,
        ClipId::Walk,
        ClipId::Run,
        ClipId::Sit,
        ClipId::Loading,
        ClipId::LieDown,
        ClipId::Sleep,
        ClipId::Wake,
        ClipId::PawLeft,
        ClipId::PawRight,
        ClipId::PawBoth,
        ClipId::SpinFall,
        ClipId::Purr360,
        ClipId::Stretch,
        ClipId::Meow,
        ClipId::Roll,
    ];

    pub const fn meta(self) -> ClipMeta {
        match self {
            ClipId::Idle => ClipMeta { duration: 4.0, frames: 32, is_loop: true, stride_length: 0.0 },
            ClipId::Walk => ClipMeta { duration: 0.72, frames: 16, is_loop: true, stride_length: WALK_STRIDE },
            ClipId::Run => ClipMeta { duration: 0.44, frames: 12, is_loop: true, stride_length: RUN_STRIDE },
            ClipId::Sit => ClipMeta { duration: 4.0, frames: 32, is_loop: true, stride_length: 0.0 },
            ClipId::Loading => ClipMeta { duration: 3.2, frames: 32, is_loop: true, stride_length: 0.0 },
            ClipId::LieDown => ClipMeta { duration: 2.1, frames: 32, is_loop: false, stride_length: 0.0 },
            ClipId::Sleep => ClipMeta { duration: 3.6, frames: 32, is_loop: true, stride_length: 0.0 },
            ClipId::Wake => ClipMeta { duration: 2.8, frames: 42, is_loop: false, stride_length: 0.0 },
            ClipId::PawLeft => ClipMeta { duration: 0.42, frames: 16, is_loop: false, stride_length: 0.0 },
            ClipId::PawRight => ClipMeta { duration: 0.42, frames: 16, is_loop: false, stride_length: 0.0 },
            ClipId::PawBoth => ClipMeta { duration: 0.52, frames: 20, is_loop: false, stride_length: 0.0 },
            ClipId::SpinFall => ClipMeta { duration: 3.6, frames: 48, is_loop: false, stride_length: 0.0 },
            ClipId::Purr360 => ClipMeta { duration: 2.6, frames: 40, is_loop: false, stride_length: 0.0 },
            ClipId::Stretch => ClipMeta { duration: 2.8, frames: 24, is_loop: true, stride_length: 0.0 },
            ClipId::Meow => ClipMeta { duration: 1.1, frames: 28, is_loop: false, stride_length: 0.0 },
            ClipId::Roll => ClipMeta { duration: 0.64, frames: 24, is_loop: true, stride_length: 0.0 },
        }
    }

    pub const fn sheet_label(self, animal: AnimalKind) -> &'static str {
        match (self, animal) {
            (ClipId::Meow, AnimalKind::Dog | AnimalKind::Dachshund) => "Bark",
            (ClipId::Meow, AnimalKind::Pug) => "Arf",
            (ClipId::Meow, AnimalKind::Tiger | AnimalKind::Lion) => "Roar",
            (ClipId::Meow, AnimalKind::Wolf) => "Howl",
            (ClipId::Meow, AnimalKind::Fox) => "Yip",
            (ClipId::Meow, AnimalKind::RedPanda) => "Huff",
            (ClipId::Meow, AnimalKind::Panda) => "Bleat",
            (ClipId::Meow, AnimalKind::Capybara) => "Chirp",
            (ClipId::Meow, AnimalKind::Penguin) => "Call",
            (ClipId::Meow, AnimalKind::Duck) => "Quack",
            (ClipId::Meow, AnimalKind::Frog) => "Ribbit",
            (ClipId::Meow, AnimalKind::Axolotl) => "Bloop",
            (ClipId::Meow, AnimalKind::Crab | AnimalKind::HermitCrab) => "Snap claws",
            (ClipId::Meow, AnimalKind::Spider) => "Chirp",
            (ClipId::Meow, AnimalKind::Hamster | AnimalKind::Mouse) => "Squeak",
            (ClipId::Meow, AnimalKind::Rabbit) => "Thump",
            (ClipId::Purr360, AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund | AnimalKind::Wolf | AnimalKind::Fox) => "Wag and turn",
            (ClipId::Purr360, AnimalKind::Hamster | AnimalKind::Mouse) => "Wash the face",
            (ClipId::Purr360, AnimalKind::Rabbit | AnimalKind::Frog) => "Jump for joy",
            (ClipId::Purr360, AnimalKind::Duck | AnimalKind::Penguin) => "Happy flap",
            (ClipId::Purr360, AnimalKind::Axolotl) => "Swim spin",
            (ClipId::Purr360, AnimalKind::Crab | AnimalKind::HermitCrab | AnimalKind::Spider) => "Happy scuttle",
            (ClipId::Idle, _) => "Idle",
            (ClipId::Walk, _) => "Walk",
            (ClipId::Run, _) => "Run",
            (ClipId::Sit, _) => "Sit",
            (ClipId::Loading, _) => "Loading",
            (ClipId::LieDown, _) => "Lie down",
            (ClipId::Sleep, _) => "Sleep",
            (ClipId::Wake, _) => "Wake up",
            (ClipId::PawLeft, _) => "Left paw",
            (ClipId::PawRight, _) => "Right paw",
            (ClipId::PawBoth, _) => "Both paws",
            (ClipId::SpinFall, _) => "Spin and fall",
            (ClipId::Purr360, _) => "Purr and turn",
            (ClipId::Stretch, _) => "Stretch",
            (ClipId::Meow, _) => "Meow",
            (ClipId::Roll, _) => "Roll",
        }
    }
}

#[inline]
fn sin_turn(turns: f32) -> f32 {
    (turns * TAU).sin()
}

#[inline]
fn cos_turn(turns: f32) -> f32 {
    (turns * TAU).cos()
}

struct HermiteKey {
    t: f32,
    ch: [f32; N_CHANNELS],
    is_hit: bool,
}

struct HermiteTrack {
    keys: Vec<HermiteKey>,
    mi: Vec<[f32; N_CHANNELS]>,
    mo: Vec<[f32; N_CHANNELS]>,
    lag: [f32; N_CHANNELS],
}

impl HermiteTrack {
    fn new(keys: Vec<(f32, Pose, bool)>, tail_lag: f32, ear_lag: f32, head_lag: f32) -> Self {
        let n = keys.len();
        let mut hkeys = Vec::with_capacity(n);
        for (t, p, is_hit) in keys {
            hkeys.push(HermiteKey { t, ch: p.channels(), is_hit });
        }
        let mut mi = vec![[0.0f32; N_CHANNELS]; n];
        let mut mo = vec![[0.0f32; N_CHANNELS]; n];

        for c in 0..N_CHANNELS {
            let mut slopes = vec![0.0f32; n - 1];
            for k in 0..(n - 1) {
                slopes[k] = (hkeys[k + 1].ch[c] - hkeys[k].ch[c]) / (hkeys[k + 1].t - hkeys[k].t);
            }
            for k in 1..(n - 1) {
                if hkeys[k].is_hit {
                    mi[k][c] = 2.0 * slopes[k - 1];
                    mo[k][c] = 0.0;
                } else if slopes[k - 1] * slopes[k] > 0.0 {
                    let dt0 = hkeys[k].t - hkeys[k - 1].t;
                    let dt1 = hkeys[k + 1].t - hkeys[k].t;
                    let w1 = 2.0 * dt1 + dt0;
                    let w2 = dt1 + 2.0 * dt0;
                    let m = (w1 + w2) / (w1 / slopes[k - 1] + w2 / slopes[k]);
                    mi[k][c] = m;
                    mo[k][c] = m;
                }
            }
        }

        let mut lag = [0.0f32; N_CHANNELS];
        for i in CH_TAIL_START..CH_TAIL_END {
            lag[i] = tail_lag;
        }
        for i in 22..26 {
            lag[i] = ear_lag;
        }
        for i in 16..22 {
            lag[i] = head_lag;
        }

        Self { keys: hkeys, mi, mo, lag }
    }

    fn eval(&self, t_in: f32) -> Pose {
        let n = self.keys.len();
        let mut out_ch = [0.0f32; N_CHANNELS];
        let t_base = clamp(t_in, 0.0, 1.0);

        for c in 0..N_CHANNELS {
            let l = self.lag[c];
            let p = if l > 0.0 {
                clamp(
                    t_base - l * smoothstep(0.0, 3.0 * l, t_base) * (1.0 - smoothstep(1.0 - 3.0 * l, 1.0, t_base)),
                    0.0,
                    1.0,
                )
            } else {
                t_base
            };

            let mut k = 0;
            while k < n - 2 && p >= self.keys[k + 1].t {
                k += 1;
            }
            let h = self.keys[k + 1].t - self.keys[k].t;
            let s = clamp((p - self.keys[k].t) / h, 0.0, 1.0);
            let s2 = s * s;
            let s3 = s2 * s;
            out_ch[c] = (2.0 * s3 - 3.0 * s2 + 1.0) * self.keys[k].ch[c]
                + (s3 - 2.0 * s2 + s) * h * self.mo[k][c]
                + (3.0 * s2 - 2.0 * s3) * self.keys[k + 1].ch[c]
                + (s3 - s2) * h * self.mi[k + 1][c];
        }

        let mut p = Pose::rest();
        p.set_channels(&out_ch);
        p
    }
}

fn cat_base_pose() -> Pose {
    let mut p = Pose::rest();
    p.pelvis.y = 28.0;
    p.pelvis.z = -16.5;
    p.chest.y = 29.5;
    p.chest.z = 14.0;
    p.head.y = 53.0;
    p.head.z = 23.0;
    p
}

fn cat_idle_base() -> Pose {
    let mut p = cat_base_pose();
    p.tail.lift = 50.0 * DEG;
    p.tail.curl_up = 55.0 * DEG;
    p
}

fn cat_sit_base() -> Pose {
    let mut p = Pose::rest();
    p.pelvis.y = 14.0;
    p.pelvis.z = -6.0;
    p.chest.y = 33.0;
    p.chest.z = 3.5;
    p.head.y = 62.5;
    p.head.z = 12.0;
    p.head.yaw = 0.47;
    p.head.roll = 0.15;
    p.head.pitch = -0.04;
    p.leg_fl.x = 7.5;
    p.leg_fl.z = 18.0;
    p.leg_fr.x = -7.5;
    p.leg_fr.z = 18.0;
    p.leg_bl.x = 16.0;
    p.leg_bl.z = 8.0;
    p.leg_br.x = -16.0;
    p.leg_br.z = 8.0;
    p.tail.lift = 0.0;
    p.tail.side = 2.35;
    p.tail.curl_up = 0.0;
    p.tail.curl_side = -2.1;
    p
}

fn cat_sleep_base() -> Pose {
    let mut p = Pose::rest();
    p.pelvis.x = 6.0;
    p.pelvis.y = 12.0;
    p.pelvis.z = -15.0;
    p.chest.x = -2.0;
    p.chest.y = 12.0;
    p.chest.z = 5.0;
    p.head.x = 4.0;
    p.head.y = 14.0;
    p.head.z = 22.0;
    p.head.yaw = 52.0 * DEG;
    p.head.pitch = 10.0 * DEG;
    p.head.roll = 14.0 * DEG;
    p.ear_l.pitch = 8.0 * DEG;
    p.ear_l.splay = 6.0 * DEG;
    p.ear_r.pitch = 8.0 * DEG;
    p.ear_r.splay = 4.0 * DEG;
    p.leg_fl.x = 13.0;
    p.leg_fl.z = 9.0;
    p.leg_fl.curl = 1.0;
    p.leg_fr.x = -4.0;
    p.leg_fr.z = 16.0;
    p.leg_fr.curl = 1.0;
    p.leg_bl.x = 17.0;
    p.leg_bl.z = 1.0;
    p.leg_bl.curl = 0.6;
    p.leg_br.x = -9.0;
    p.leg_br.z = -10.0;
    p.leg_br.curl = 0.6;
    p.tail.lift = -10.0 * DEG;
    p.tail.side = 84.0 * DEG;
    p.tail.curl_up = 0.0;
    p.tail.curl_side = 140.0 * DEG;
    p.eyes.open = 0.0;
    p.shadow_scale = 1.05;
    p
}

#[inline]
fn foot_cycle(t_raw: f32, stride: f32, duty: f32, lift: f32) -> (f32, f32, f32, f32) {
    let t = frac(t_raw);
    let half = stride * duty * 0.5;
    if t < duty {
        return (half - stride * t, 0.0, 0.0, 0.0);
    }
    let w = (t - duty) / (1.0 - duty);
    let slope = -stride * (1.0 - duty);
    let w2 = w * w;
    let w3 = w2 * w;
    let z = (2.0 * w3 - 3.0 * w2 + 1.0) * (-half)
        + (w3 - 2.0 * w2 + w) * slope
        + (3.0 * w2 - 2.0 * w3) * half
        + (w3 - w2) * slope;
    let y = lift * (PI * w.powf(0.85)).sin().powf(1.25);
    let curl = (PI * w.powf(0.7)).sin().powi(2);
    let swing = (PI * w).sin();
    (z, y, curl, swing)
}

fn cat_idle(t: f32) -> Pose {
    let mut p = cat_idle_base();
    let r = 0.5 - 0.5 * cos_turn(2.0 * t);
    p.chest.y += 0.9 * r;
    p.pelvis.y += 0.5 * r;
    p.head.y += 1.4 * (0.5 - 0.5 * cos_turn(2.0 * t - 0.08));
    p.head.x += 0.9 * sin_turn(t);
    p.head.yaw += 6.0 * DEG * bump(t, 0.62, 0.2);
    p.head.roll += 4.0 * DEG * bump(t, 0.62, 0.22);
    p.pelvis.x += 0.7 * sin_turn(t);
    p.chest.x += 0.7 * sin_turn(t);
    p.tail.side += 14.0 * DEG * sin_turn(t);
    p.tail.curl_side += 30.0 * DEG * sin_turn(t - 0.14);
    p.tail.curl_up += 8.0 * DEG * sin_turn(2.0 * t - 0.2);
    p.eyes.open = 1.0 - bump(t, 0.3, 0.035);
    let twitch = bump(t, 0.545, 0.022) + 0.7 * bump(t, 0.6, 0.022);
    p.ear_l.splay += 24.0 * DEG * twitch;
    p.ear_l.pitch += 14.0 * DEG * twitch;
    p
}

fn cat_walk(t: f32) -> Pose {
    let mut p = cat_base_pose();
    const PHASES: [(usize, f32, bool, f32); 4] = [
        (2, 0.0, false, 1.0),  // legBL
        (0, 0.25, true, 1.0),  // legFL
        (3, 0.5, false, -1.0), // legBR
        (1, 0.75, true, -1.0), // legFR
    ];
    for (idx, ph, front, side) in PHASES {
        let (z, y, curl, swing) = foot_cycle(t - ph, WALK_STRIDE, 0.62, if front { 10.5 } else { 9.0 });
        let leg = p.leg_mut(idx);
        leg.z += z;
        leg.y = y;
        leg.curl = 0.8 * curl;
        leg.x = side * (8.6 - 1.4 * swing);
    }
    p.pelvis.y = 27.4 + 1.3 * cos_turn(2.0 * t - 0.62);
    p.chest.y = 29.0 + 1.3 * cos_turn(2.0 * t - 1.12);
    p.pelvis.x = 1.6 * cos_turn(t - 0.31);
    p.chest.x = 1.4 * cos_turn(t - 0.56);
    p.pelvis.roll = 6.0 * DEG * cos_turn(t - 0.31);
    p.chest.roll = 5.0 * DEG * cos_turn(t - 0.56);
    p.head.y = 52.0 + 1.2 * cos_turn(2.0 * t - 1.28);
    p.head.z = 24.5 + 0.8 * cos_turn(2.0 * t - 0.3);
    p.head.x = 1.0 * cos_turn(t - 0.62);
    p.head.pitch = 3.0 * DEG + 2.2 * DEG * cos_turn(2.0 * t - 0.2);
    p.head.roll = -2.0 * DEG * cos_turn(t - 0.6);
    p.ear_l.pitch = 5.0 * DEG + 3.0 * DEG * cos_turn(2.0 * t - 0.45);
    p.ear_r.pitch = p.ear_l.pitch;
    p.tail.lift = 48.0 * DEG + 4.0 * DEG * cos_turn(2.0 * t - 0.8);
    p.tail.curl_up = 62.0 * DEG + 9.0 * DEG * cos_turn(2.0 * t - 1.05);
    p.tail.side = 12.0 * DEG * cos_turn(t - 0.45);
    p.tail.curl_side = 30.0 * DEG * cos_turn(t - 0.68);
    p
}

fn cat_run(t: f32) -> Pose {
    let mut p = cat_base_pose();
    let r = cos_turn(t - 0.36);
    let g = 0.5 + 0.5 * cos_turn(2.0 * t - 0.74);
    const PHASES: [(usize, f32, bool, f32); 4] = [
        (2, 0.0, false, 1.0),  // legBL
        (3, 0.07, false, -1.0), // legBR
        (1, 0.43, true, -1.0), // legFR
        (0, 0.51, true, 1.0),  // legFL
    ];
    for (idx, ph, front, side) in PHASES {
        let (z, y, curl, _) = foot_cycle(t - ph, RUN_STRIDE, 0.27, if front { 13.0 } else { 12.0 });
        let leg = p.leg_mut(idx);
        leg.z = (if front { 22.0 } else { -16.0 }) + z;
        leg.y = y;
        leg.curl = 0.9 * curl;
        leg.x = side * (if front { 7.5 } else { 9.0 });
    }
    p.pelvis.y = 26.0 + 4.0 * g + 4.5 * cos_turn(t - 0.86);
    p.chest.y = 27.0 + 4.0 * g + 4.0 * cos_turn(t - 0.3);
    p.pelvis.z = -16.0 - 4.5 * r;
    p.chest.z = 14.0 + 5.0 * r;
    p.head.y = 47.0 + 4.0 * g + 2.6 * cos_turn(t - 0.36);
    p.head.z = 27.0 + 5.0 * r;
    p.head.pitch = 7.0 * DEG - 6.0 * DEG * cos_turn(t - 0.42);
    p.ear_l.pitch = 18.0 * DEG + 7.0 * DEG * cos_turn(t - 0.62);
    p.ear_r.pitch = p.ear_l.pitch;
    p.ear_l.splay = 6.0 * DEG;
    p.ear_r.splay = 6.0 * DEG;
    p.tail.lift = 20.0 * DEG + 13.0 * DEG * cos_turn(t - 0.16);
    p.tail.curl_up = 12.0 * DEG + 28.0 * DEG * cos_turn(t - 0.42);
    p.tail.side = 5.0 * DEG * sin_turn(t);
    p.tail.curl_side = 10.0 * DEG * sin_turn(t - 0.15);
    p.tail.wave = 0.1;
    p.tail.phase = -TAU * t;
    p.shadow_scale = 1.0 - 0.1 * g;
    p.shadow_alpha = 1.0 - 0.15 * g;
    p
}

fn cat_sit(t: f32) -> Pose {
    let mut p = cat_sit_base();
    let r = 0.5 - 0.5 * cos_turn(2.0 * t);
    p.chest.y += 0.9 * r;
    p.head.y += 1.3 * (0.5 - 0.5 * cos_turn(2.0 * t - 0.08));
    p.head.x += 0.5 * sin_turn(t);
    p.head.roll += 3.0 * DEG * sin_turn(t);
    p.tail.curl_side += 16.0 * DEG * sin_turn(t - 0.1);
    p.tail.side += 4.0 * DEG * sin_turn(t);
    p.tail.curl_up += 14.0 * DEG * bump(t, 0.55, 0.13);
    p.eyes.open = 1.0 - bump(t, 0.4, 0.035);
    let twitch = bump(t, 0.7, 0.025);
    p.ear_r.splay += 22.0 * DEG * twitch;
    p.ear_r.pitch += 12.0 * DEG * twitch;
    p
}

fn cat_loading(t: f32) -> Pose {
    let mut p = cat_sit_base();
    let r = 0.5 - 0.5 * cos_turn(2.0 * t);
    p.chest.y += 0.8 * r;
    p.head.y += 1.3 * (0.5 - 0.5 * cos_turn(2.0 * t - 0.08));
    let g = win(t, 0.12, 0.46, 0.09);
    let c = win(t, 0.58, 0.92, 0.09);
    p.head.roll += 9.0 * DEG * g - 8.0 * DEG * c;
    p.head.x += 1.6 * g - 1.4 * c;
    p.ear_l.splay += 5.0 * DEG * g;
    p.ear_r.splay += 5.0 * DEG * c;
    p.eyes.look_x = 0.0;
    p.eyes.open = 1.0 - bump(t, 0.53, 0.03);
    p.tail.curl_side += 16.0 * DEG * sin_turn(t - 0.1);
    p.tail.side += 4.0 * DEG * sin_turn(t);
    p.spinner_alpha = 1.0;
    p.spinner_phase = frac(0.75 + 4.0 * t);
    p
}

fn cat_sleep(t: f32) -> Pose {
    let mut p = cat_sleep_base();
    let r = 0.5 - 0.5 * cos_turn(t);
    p.root.squash = 1.0 + 0.035 * r;
    p.chest.y += 1.3 * r;
    p.pelvis.y += 1.0 * r;
    p.head.y += 0.7 * (0.5 - 0.5 * cos_turn(t - 0.08));
    p.tail.curl_side += 5.0 * DEG * r;
    let g = bump(t, 0.72, 0.03) + 0.6 * bump(t, 0.79, 0.03);
    p.ear_l.splay += 14.0 * DEG * g;
    p.fx.zzz = 1.0;
    p.fx.phase = t;
    p
}

fn cat_lie_down(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let fq = cat_idle(0.0);
        let tv = cat_sleep(0.0);
        let mut q = cat_sit_base();
        q.eyes.open = 1.0;
        q.head.pitch = 3.0 * DEG;
        let mut q2 = q;
        q2.head.y = 61.0;

        let mut v = cat_sit_base();
        v.pelvis.y = 11.0;
        v.pelvis.z = -12.0;
        v.chest.y = 12.0;
        v.chest.z = 6.0;
        v.head.y = 32.0;
        v.head.z = 16.0;
        v.head.pitch = 6.0 * DEG;
        v.head.yaw = 8.0 * DEG;
        v.leg_fl.x = 8.0;
        v.leg_fl.z = 24.0;
        v.leg_fr.x = -8.0;
        v.leg_fr.z = 24.0;
        v.leg_bl.x = 13.0;
        v.leg_bl.z = -5.0;
        v.leg_br.x = -12.0;
        v.leg_br.z = -6.0;
        v.tail.side = 112.0 * DEG;
        v.tail.curl_side = 0.0;
        v.eyes.open = 0.78;

        let mut r = cat_sleep_base();
        r.pelvis.y = 13.0;
        r.head.y = 22.0;
        r.head.x = 5.0;
        r.head.z = 21.0;
        r.head.yaw = 36.0 * DEG;
        r.head.roll = 5.0 * DEG;
        r.head.pitch = 2.0 * DEG;
        r.chest.y = 13.0;
        r.leg_fl.z = 19.0;
        r.leg_fl.curl = 0.6;
        r.leg_fr.z = 19.0;
        r.leg_fr.curl = 0.6;
        r.tail.curl_side = 100.0 * DEG;
        r.eyes.open = 0.08;

        let mut g = tv;
        g.root.squash = 0.95;
        g.head.y = 13.2;
        g.fx.zzz = 0.0;

        HermiteTrack::new(
            vec![
                (0.0, fq, false),
                (0.26, q, false),
                (0.36, q2, false),
                (0.58, v, false),
                (0.78, r, false),
                (0.9, g, false),
                (1.0, tv, false),
            ],
            0.05,
            0.03,
            0.02,
        )
    });
    let mut p = track.eval(t);
    p.eyes.open *= 1.0 - bump(t, 0.33, 0.045);
    p.leg_bl.y += 3.5 * bump(t, 0.12, 0.07);
    p.leg_br.y += 3.5 * bump(t, 0.19, 0.07);
    p.leg_fl.y += 3.0 * bump(t, 0.43, 0.05);
    p.leg_fr.y += 3.0 * bump(t, 0.5, 0.05);
    p.fx.zzz = smoothstep(0.92, 1.0, t);
    p.fx.phase = 0.0;
    p
}

fn head_shake(p: &mut Pose, t: f32, t0: f32, t1: f32, cycles: f32) {
    if t <= t0 || t >= t1 {
        return;
    }
    let w = (t - t0) / (t1 - t0);
    let env = (PI * w).sin().powf(1.2);
    let s = sin_turn(cycles * w);
    let es = sin_turn(cycles * w - 0.16);
    p.head.roll += 15.0 * DEG * env * s;
    p.head.yaw += 13.0 * DEG * env * s;
    p.ear_l.splay += 20.0 * DEG * env * (0.6 - es);
    p.ear_r.splay += 20.0 * DEG * env * (0.6 + es);
    p.chest.roll += 4.0 * DEG * env * sin_turn(cycles * w - 0.1);
    p.tail.curl_side -= 14.0 * DEG * env * sin_turn(cycles * w - 0.3);
    p.eyes.open *= 1.0 - 0.95 * smoothstep(0.0, 0.2, w) * (1.0 - smoothstep(0.8, 1.0, w));
}

fn cat_wake(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let tv = cat_sleep(0.0);
        let fq = cat_idle(0.0);

        let mut q = cat_sleep_base();
        q.head.y = 24.0;
        q.head.x = 8.0;
        q.head.yaw = 26.0 * DEG;
        q.head.roll = 4.0 * DEG;
        q.head.pitch = 0.0;
        q.eyes.open = 0.55;
        q.fx.zzz = 0.0;
        let mut q2 = q;
        q2.head.y = 24.6;

        let mut v = fq;
        v.pelvis.y = 21.0;
        v.pelvis.z = -14.0;
        v.chest.y = 19.0;
        v.chest.z = 7.0;
        v.head.y = 40.0;
        v.head.z = 18.0;
        v.head.pitch = 4.0 * DEG;
        v.leg_fl.z = 20.0;
        v.leg_fr.z = 20.0;
        v.tail.lift = 30.0 * DEG;
        v.tail.side = 20.0 * DEG;
        v.tail.curl_side = 30.0 * DEG;
        v.eyes.open = 0.6;

        let mut r = fq;
        r.pelvis.y = 32.0;
        r.pelvis.z = -18.0;
        r.chest.y = 13.0;
        r.chest.z = 7.0;
        r.head.y = 27.0;
        r.head.z = 21.0;
        r.head.pitch = -8.0 * DEG;
        r.leg_fl.x = 11.0;
        r.leg_fl.z = 38.0;
        r.leg_fr.x = -11.0;
        r.leg_fr.z = 38.0;
        r.leg_bl.x = 11.0;
        r.leg_bl.z = -18.0;
        r.leg_br.x = -11.0;
        r.leg_br.z = -18.0;
        r.ear_l.pitch = 13.0 * DEG;
        r.ear_l.splay = 10.0 * DEG;
        r.ear_r.pitch = 13.0 * DEG;
        r.ear_r.splay = 10.0 * DEG;
        r.tail.lift = 88.0 * DEG;
        r.tail.curl_up = 55.0 * DEG;
        r.eyes.open = 0.0;

        let mut g = r;
        g.pelvis.y = 33.5;
        g.pelvis.z = -19.0;
        g.chest.y = 11.5;
        g.head.y = 25.0;
        g.head.pitch = -14.0 * DEG;
        g.leg_fl.z = 40.0;
        g.leg_fr.z = 40.0;
        g.tail.lift = 96.0 * DEG;
        g.tail.curl_up = 40.0 * DEG;

        let mut c = fq;
        c.pelvis.y = 27.0;
        c.chest.y = 31.0;
        c.chest.z = 15.0;
        c.head.y = 55.0;
        c.head.z = 24.0;
        c.head.pitch = -3.0 * DEG;
        c.eyes.open = 0.35;

        HermiteTrack::new(
            vec![
                (0.0, tv, false),
                (0.13, q, false),
                (0.2, q2, false),
                (0.34, v, false),
                (0.46, r, false),
                (0.6, g, false),
                (0.74, c, false),
                (0.9, fq, false),
                (1.0, fq, false),
            ],
            0.035,
            0.025,
            0.0,
        )
    });
    let mut p = track.eval(t);
    p.fx.zzz = 1.0 - smoothstep(0.0, 0.09, t);
    p.fx.phase = 0.0;
    p.leg_fl.y += 4.0 * bump(t, 0.27, 0.05) + 3.0 * bump(t, 0.4, 0.05) + 5.0 * bump(t, 0.66, 0.05);
    p.leg_fr.y += 4.0 * bump(t, 0.31, 0.05) + 3.0 * bump(t, 0.43, 0.05) + 5.0 * bump(t, 0.7, 0.05);
    let wag = win(t, 0.44, 0.62, 0.05) * (t * 230.0).sin();
    p.tail.curl_side += 8.0 * DEG * wag;
    head_shake(&mut p, t, 0.76, 0.93, 3.5);
    p.eyes.open *= 1.0 - bump(t, 0.17, 0.03);
    p
}

fn build_paw_track(base: Pose, rotated: bool) -> HermiteTrack {
    let mut r = base;
    r.root.yaw = if rotated { 24.0 * DEG } else { 0.0 };
    r.pelvis.x = 0.0;
    r.pelvis.y = 21.0;
    r.pelvis.z = if rotated { -13.0 } else { -15.0 };
    r.chest.x = -4.0;
    r.chest.y = 36.0;
    r.chest.z = if rotated { 7.0 } else { 2.0 };
    r.chest.roll = 10.0 * DEG;
    r.head.x = -9.0;
    r.head.y = 57.0;
    r.head.z = if rotated { 14.0 } else { 6.0 };
    r.head.yaw = if rotated { 2.0 } else { 4.0 } * DEG;
    r.head.pitch = 2.0 * DEG;
    r.head.roll = if rotated { -16.0 } else { -14.0 } * DEG;
    r.leg_fl.x = if rotated { 38.0 } else { 27.0 };
    r.leg_fl.y = if rotated { 55.0 } else { 47.0 };
    r.leg_fl.z = if rotated { 10.0 } else { 26.0 };
    r.leg_fl.curl = if rotated { 0.1 } else { 0.15 };
    r.leg_fr.z = 16.0;
    r.ear_l.pitch = 10.0 * DEG;
    r.ear_r.pitch = 10.0 * DEG;
    r.tail.side = -10.0 * DEG;
    r.tail.curl_side = -24.0 * DEG;

    let mut g = base;
    g.pelvis.x = 0.0;
    g.pelvis.y = 26.5;
    g.pelvis.z = -12.0;
    g.chest.x = 2.0;
    g.chest.y = 20.5;
    g.chest.z = 18.0;
    g.chest.roll = 7.0 * DEG;
    g.head.x = 0.0;
    g.head.y = 39.0;
    g.head.z = 25.0;
    g.head.yaw = 6.0 * DEG;
    g.head.pitch = 14.0 * DEG;
    g.head.roll = 5.0 * DEG;
    g.leg_fl.x = 5.0;
    g.leg_fl.y = 0.0;
    g.leg_fl.z = REACH_Z;
    g.leg_fl.curl = 0.0;
    g.leg_fr.z = 16.0;
    g.ear_l.pitch = 24.0 * DEG;
    g.ear_l.splay = 6.0 * DEG;
    g.ear_r.pitch = 24.0 * DEG;
    g.ear_r.splay = 6.0 * DEG;
    g.tail.lift = 60.0 * DEG;
    g.tail.side = 4.0 * DEG;
    g.tail.curl_side = 4.0 * DEG;

    let mut c = g;
    c.chest.y = 19.8;
    c.head.y = 38.0;
    c.leg_fl.z = REACH_Z + 0.6;

    let mut w = base;
    w.chest.y = 28.0;
    w.chest.z = 14.5;
    w.head.y = 50.0;
    w.head.z = 23.5;
    w.head.pitch = 4.0 * DEG;
    w.leg_fl.x = 9.0;
    w.leg_fl.y = 7.0;
    w.leg_fl.z = 25.0;
    w.leg_fl.curl = 0.5;

    HermiteTrack::new(
        vec![
            (0.0, base, false),
            (0.24, r, false),
            (HIT_T, g, true),
            (0.55, c, false),
            (0.76, w, false),
            (1.0, base, false),
        ],
        0.07,
        0.03,
        0.0,
    )
}

fn cat_paw_side(t: f32, yaw: f32, side: i8) -> Pose {
    static LEFT_0: OnceLock<HermiteTrack> = OnceLock::new();
    static LEFT_1: OnceLock<HermiteTrack> = OnceLock::new();
    static RIGHT_0: OnceLock<HermiteTrack> = OnceLock::new();
    static RIGHT_1: OnceLock<HermiteTrack> = OnceLock::new();

    let blend = smoothstep(-0.6, 0.6, -(side as f32) * yaw.sin())
        .max(smoothstep(-0.1, 0.6, -yaw.cos()));
    let mut g = if side > 0 {
        let t0 = LEFT_0.get_or_init(|| build_paw_track(cat_idle(0.0), false));
        let t1 = LEFT_1.get_or_init(|| build_paw_track(cat_idle(0.0), true));
        Pose::lerp(&t0.eval(t), &t1.eval(t), blend)
    } else {
        let t0 = RIGHT_0.get_or_init(|| build_paw_track(cat_idle(0.0).mirror_lr(), false));
        let t1 = RIGHT_1.get_or_init(|| build_paw_track(cat_idle(0.0).mirror_lr(), true));
        Pose::lerp(&t0.eval(t), &t1.eval(t), blend)
    };
    let c = g.root.yaw.cos();
    let s = g.root.yaw.sin();
    for idx in [1, 2, 3] {
        let l = g.leg_mut(idx);
        let lx = l.x;
        let lz = l.z;
        l.x = lx * c - lz * s;
        l.z = lz * c + lx * s;
    }
    g.fx.impact_l = if t < HIT_T {
        0.0
    } else {
        clamp(1.0 - (t - HIT_T) / 0.36, 0.0, 1.0).powf(1.4)
    };
    if t >= HIT_T {
        g.fx.phase = if t < 1.0 { clamp((t - HIT_T) / 0.36, 0.0, 1.0) } else { 0.0 };
    }
    if side < 0 {
        g = g.mirror_lr();
    }
    g
}

fn cat_paw_both(t: f32, yaw: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let fq = cat_idle(0.0);
        let mut v = fq;
        v.pelvis.y = 22.0;
        v.pelvis.z = -15.0;
        v.chest.y = 25.0;
        v.chest.z = 9.0;
        v.head.x = 0.0;
        v.head.y = 46.0;
        v.head.z = 19.0;
        v.head.pitch = 6.0 * DEG;
        v.ear_l.pitch = 8.0 * DEG;
        v.ear_r.pitch = 8.0 * DEG;
        v.leg_fl = crate::pose::LegPose { x: 11.0, y: 4.0, z: 19.0, curl: 0.5 };
        v.leg_fr = crate::pose::LegPose { x: -11.0, y: 4.0, z: 19.0, curl: 0.5 };

        let mut r = fq;
        r.pelvis.x = 0.0;
        r.pelvis.y = 21.0;
        r.pelvis.z = -13.0;
        r.chest.x = 0.0;
        r.chest.y = 43.0;
        r.chest.z = 0.0;
        r.head = crate::pose::HeadPose { x: 0.0, y: 65.0, z: 6.0, yaw: 0.0, pitch: -4.0 * DEG, roll: 0.0 };
        r.ear_l = crate::pose::EarPose { pitch: 10.0 * DEG, splay: 8.0 * DEG };
        r.ear_r = r.ear_l;
        r.tail.lift = 25.0 * DEG;
        r.tail.curl_up = 50.0 * DEG;
        r.tail.side = 0.0;
        r.tail.curl_side = 0.0;
        r.eyes.open = 1.12;
        r.leg_fl = crate::pose::LegPose { x: 39.0, y: 58.0, z: 9.0, curl: 0.1 };
        r.leg_fr = crate::pose::LegPose { x: -39.0, y: 58.0, z: 9.0, curl: 0.1 };

        let mut g = fq;
        g.pelvis.x = 0.0;
        g.pelvis.y = 28.0;
        g.pelvis.z = -11.0;
        g.chest.x = 0.0;
        g.chest.y = 19.5;
        g.chest.z = 18.0;
        g.head = crate::pose::HeadPose { x: 0.0, y: 37.0, z: 26.0, yaw: 0.0, pitch: 16.0 * DEG, roll: 0.0 };
        g.ear_l = crate::pose::EarPose { pitch: 28.0 * DEG, splay: 10.0 * DEG };
        g.ear_r = g.ear_l;
        g.tail.lift = 72.0 * DEG;
        g.tail.side = 0.0;
        g.tail.curl_side = 0.0;
        g.leg_fl = crate::pose::LegPose { x: 7.5, y: 0.0, z: REACH_Z, curl: 0.0 };
        g.leg_fr = crate::pose::LegPose { x: -7.5, y: 0.0, z: REACH_Z, curl: 0.0 };

        let mut c = g;
        c.chest.y = 18.6;
        c.head.y = 35.5;

        let mut w = fq;
        w.chest.y = 28.0;
        w.chest.z = 14.5;
        w.head = crate::pose::HeadPose { x: 0.0, y: 50.0, z: 23.5, yaw: 0.0, pitch: 4.0 * DEG, roll: 0.0 };
        w.leg_fl = crate::pose::LegPose { x: 9.5, y: 6.0, z: 25.0, curl: 0.5 };
        w.leg_fr = crate::pose::LegPose { x: -9.5, y: 6.0, z: 25.0, curl: 0.5 };

        HermiteTrack::new(
            vec![
                (0.0, fq, false),
                (0.07, v, false),
                (0.27, r, false),
                (HIT_T, g, true),
                (0.56, c, false),
                (0.78, w, false),
                (1.0, fq, false),
            ],
            0.07,
            0.03,
            0.0,
        )
    });
    let mut r = track.eval(t);
    let g = -38.0 * DEG * yaw.sin() * smoothstep(0.04, 0.24, t) * (1.0 - smoothstep(0.28, HIT_T, t));
    r.root.yaw += g;
    let cg = g.cos();
    let sg = g.sin();
    for idx in [2, 3] {
        let l = r.leg_mut(idx);
        let lx = l.x;
        let lz = l.z;
        l.x = lx * cg - lz * sg;
        l.z = lz * cg + lx * sg;
    }
    let imp = if t < HIT_T {
        0.0
    } else {
        clamp(1.0 - (t - HIT_T) / 0.36, 0.0, 1.0).powf(1.4)
    };
    r.fx.impact_l = imp;
    r.fx.impact_r = imp;
    if t >= HIT_T {
        r.fx.phase = if t < 1.0 { clamp((t - HIT_T) / 0.36, 0.0, 1.0) } else { 0.0 };
    }
    r
}

fn trot_legs(p: &mut Pose, phase: f32, period: f32, duty: f32, lift: f32, amp: f32) {
    const OFF: [(usize, f32); 4] = [(0, 0.0), (3, 0.04), (1, 0.5), (2, 0.54)];
    for (idx, ph) in OFF {
        let u = frac(phase / period - ph);
        let (ang, y, curl) = if u < duty {
            (period * (duty * 0.5 - u), 0.0, 0.0)
        } else {
            let w = (u - duty) / (1.0 - duty);
            let s = (PI * w).sin();
            (period * duty * (smoothstep(0.0, 1.0, w) - 0.5), lift * amp * s, 0.9 * amp * s * s)
        };
        let ang = ang * amp;
        let ca = ang.cos();
        let sa = ang.sin();
        let leg = p.leg_mut(idx);
        let lx = leg.x;
        let lz = leg.z;
        leg.x = lx * ca + lz * sa;
        leg.z = lz * ca - lx * sa;
        leg.y += y;
        leg.curl = leg.curl.max(curl);
    }
}

fn cat_purr360(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let fq = cat_idle(0.0);
        let mut q = fq;
        q.chest.y = 27.0;
        q.head.y = 49.0;
        q.head.pitch = 6.0 * DEG;
        q.pelvis.y = 26.0;
        q.tail.lift = 60.0 * DEG;

        let mut v = fq;
        v.chest.y = 32.0;
        v.chest.z = 14.0;
        v.pelvis.y = 29.5;
        v.head.y = 57.0;
        v.head.z = 22.0;
        v.head.pitch = -7.0 * DEG;
        v.tail.lift = 90.0 * DEG;
        v.tail.curl_up = 6.0 * DEG;

        let mut r = fq;
        r.chest.y = 28.5;
        r.head.y = 51.0;

        HermiteTrack::new(
            vec![
                (0.0, fq, false),
                (0.07, q, false),
                (0.17, v, false),
                (0.84, v, false),
                (0.93, r, false),
                (1.0, fq, false),
            ],
            0.03,
            0.02,
            0.0,
        )
    });
    let mut v = track.eval(t);
    let r = win(t, 0.07, 0.95, 0.1);
    let g = clamp((t - 0.09) / 0.8, 0.0, 1.0);
    let c = 0.16;
    let w = TAU
        * (if g < c {
            g * g / (2.0 * c)
        } else if g > 1.0 - c {
            1.0 - c - (1.0 - g) * (1.0 - g) / (2.0 * c)
        } else {
            g - c * 0.5
        })
        / (1.0 - c);
    v.root.yaw = if t >= 0.89 { TAU } else { w };
    let turns = 6.0;
    let p = v.root.yaw / TAU * turns;
    let yaw = v.root.yaw;
    trot_legs(&mut v, yaw, TAU / turns, 0.56, 12.0, win(t, 0.08, 0.92, 0.07));
    let ea = 0.5 - 0.5 * cos_turn(2.0 * p - 0.05);
    v.chest.y += 1.9 * r * ea;
    v.pelvis.y += 1.6 * r * (0.5 - 0.5 * cos_turn(2.0 * p - 0.12));
    v.head.y += 2.0 * r * (0.5 - 0.5 * cos_turn(2.0 * p - 0.16));
    v.head.roll += 7.0 * DEG * r * sin_turn(p - 0.1);
    v.head.yaw += 14.0 * DEG * r;
    v.chest.roll += 4.0 * DEG * r * sin_turn(p);
    v.pelvis.roll -= 4.0 * DEG * r * sin_turn(p);
    v.tail.wave += 0.1 * r;
    v.tail.phase = -TAU * 9.0 * t;
    v.tail.curl_side += 9.0 * DEG * r * (TAU * 17.0 * t).sin() - 10.0 * DEG * r * win(t, 0.1, 0.9, 0.15);
    v.eyes.happy = smoothstep(0.09, 0.14, t) * (1.0 - smoothstep(0.9, 0.95, t));
    v.fx.purr = r;
    v.fx.hearts = win(t, 0.16, 0.97, 0.1);
    v.fx.phase = if t < 1.0 { frac(t * 2.0) } else { 0.0 };
    v
}

fn spin_yaw(t: f32) -> f32 {
    static LUT: OnceLock<[f32; 201]> = OnceLock::new();
    let lut = LUT.get_or_init(|| {
        let mut arr = [0.0f32; 201];
        for i in 0..200 {
            let x = (i as f32 + 0.5) / 200.0;
            let vel = (x / 0.14).min(1.0) * (1.0 - x).powf(0.75);
            arr[i + 1] = arr[i] + vel;
        }
        arr
    });
    let c = clamp((t - 0.05) / 0.35, 0.0, 1.0) * 200.0;
    let i = (c.floor() as usize).min(199);
    3.0 * TAU * mix(lut[i], lut[i + 1], c - i as f32) / lut[200]
}

fn cat_spin_fall(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let fq = cat_idle(0.0);
        let spread = |mut p: Pose| {
            p.leg_fl.x = 14.0;
            p.leg_fl.z = 19.0;
            p.leg_fr.x = -14.0;
            p.leg_fr.z = 19.0;
            p.leg_bl.x = 14.0;
            p.leg_bl.z = -19.0;
            p.leg_br.x = -14.0;
            p.leg_br.z = -19.0;
            p
        };

        let mut v = fq;
        v.root.yaw = -26.0 * DEG;
        v.chest.y = 22.0;
        v.pelvis.y = 21.0;
        v.head.y = 42.0;
        v.head.yaw = -14.0 * DEG;
        v.tail.side = 20.0 * DEG;
        v.tail.curl_side = 40.0 * DEG;
        v.ear_l.pitch = 8.0 * DEG;
        v.ear_r.pitch = 8.0 * DEG;

        let mut r = spread(fq);
        r.chest.y = 26.0;
        r.pelvis.y = 24.0;
        r.head.y = 48.0;
        r.head.pitch = -2.0 * DEG;
        r.ear_l = crate::pose::EarPose { pitch: 8.0 * DEG, splay: 14.0 * DEG };
        r.ear_r = r.ear_l;
        r.tail.lift = 30.0 * DEG;
        r.tail.curl_up = 10.0 * DEG;
        r.tail.side = -25.0 * DEG;
        r.tail.curl_side = -95.0 * DEG;
        r.eyes.dizzy = 0.7;

        let mut g = spread(fq);
        g.root.roll = -10.0 * DEG;
        g.chest.x = 6.0;
        g.chest.y = 24.0;
        g.pelvis.x = 3.0;
        g.pelvis.y = 22.0;
        g.head.x = 12.0;
        g.head.y = 44.0;
        g.head.roll = -18.0 * DEG;
        g.head.pitch = 4.0 * DEG;
        g.tail.lift = 45.0 * DEG;
        g.tail.side = 25.0 * DEG;
        g.tail.curl_side = 60.0 * DEG;
        g.eyes.dizzy = 1.0;
        g.leg_fr.y = 9.0;
        g.leg_fr.x = -14.0;
        g.leg_fr.z = 21.0;
        g.leg_fr.curl = 0.3;
        g.leg_br.y = 4.0;

        let mut c = spread(fq);
        c.root.roll = 13.0 * DEG;
        c.root.yaw = -10.0 * DEG;
        c.chest.x = -6.0;
        c.chest.y = 25.0;
        c.pelvis.x = -4.0;
        c.pelvis.y = 22.0;
        c.head.x = -14.0;
        c.head.y = 45.0;
        c.head.roll = 20.0 * DEG;
        c.head.pitch = -6.0 * DEG;
        c.tail.lift = 60.0 * DEG;
        c.tail.side = -20.0 * DEG;
        c.tail.curl_side = -50.0 * DEG;
        c.eyes.dizzy = 1.0;
        c.leg_fl.y = 17.0;
        c.leg_fl.x = 18.0;
        c.leg_fl.z = 22.0;
        c.leg_fl.curl = 0.2;
        c.leg_bl.y = 9.0;
        c.leg_bl.x = 17.0;

        let mut w = fq;
        w.root.roll = 90.0 * DEG;
        w.root.yaw = -30.0 * DEG;
        w.root.x = 24.0;
        w.root.z = 6.0;
        w.root.y = 7.0;
        w.chest.y = 25.0;
        w.chest.z = 11.0;
        w.pelvis.y = 25.0;
        w.head.x = -2.0;
        w.head.y = 38.0;
        w.head.z = 27.0;
        w.head.yaw = 8.0 * DEG;
        w.head.pitch = 40.0 * DEG;
        w.leg_fl = crate::pose::LegPose { x: 12.0, y: -6.0, z: 18.0, curl: 0.0 };
        w.leg_fr = crate::pose::LegPose { x: -6.0, y: -8.0, z: 23.0, curl: 0.0 };
        w.leg_bl = crate::pose::LegPose { x: 12.0, y: -6.0, z: -18.0, curl: 0.0 };
        w.leg_br = crate::pose::LegPose { x: -6.0, y: -8.0, z: -23.0, curl: 0.0 };
        w.tail.lift = 25.0 * DEG;
        w.tail.side = -10.0 * DEG;
        w.tail.curl_up = 25.0 * DEG;
        w.tail.curl_side = 0.0;
        w.eyes.dizzy = 1.0;

        let mut l = w;
        l.root.roll = 150.0 * DEG;
        l.root.yaw = -35.0 * DEG;
        l.root.x = 12.0;
        l.root.z = 9.0;
        l.root.y = 9.0;
        l.head.y = 34.0;
        l.head.yaw = -25.0 * DEG;
        l.head.pitch = 62.0 * DEG;
        l.leg_fl = crate::pose::LegPose { x: 24.0, y: -13.0, z: 13.0, curl: 0.0 };
        l.leg_fr = crate::pose::LegPose { x: -24.0, y: -9.0, z: 12.0, curl: 0.0 };
        l.leg_bl = crate::pose::LegPose { x: 26.0, y: -8.0, z: -22.0, curl: 0.0 };
        l.leg_br = crate::pose::LegPose { x: -18.0, y: -13.0, z: -22.0, curl: 0.0 };
        l.tail.side = 0.0;
        l.tail.curl_up = -20.0 * DEG;
        l.tail.curl_side = -55.0 * DEG;

        let mut p = l;
        p.root.roll = 162.0 * DEG;
        p.root.y = 13.0;
        p.head.pitch = 50.0 * DEG;
        p.leg_fl = crate::pose::LegPose { x: 28.0, y: -14.0, z: 18.0, curl: 0.0 };
        p.leg_bl = crate::pose::LegPose { x: 30.0, y: -8.0, z: -28.0, curl: 0.0 };
        p.leg_fr.x = -23.0;
        p.leg_fr.y = -10.0;
        p.leg_br.x = -21.0;
        p.leg_br.y = -14.0;
        p.tail.curl_up = 20.0 * DEG;

        let mut ea = fq;
        ea.root.roll = 34.0 * DEG;
        ea.root.yaw = -14.0 * DEG;
        ea.root.x = 8.0;
        ea.root.y = 3.0;
        ea.chest.y = 18.0;
        ea.pelvis.y = 17.0;
        ea.head.x = 5.0;
        ea.head.y = 37.0;
        ea.head.z = 21.0;
        ea.head.pitch = 14.0 * DEG;
        ea.head.roll = -16.0 * DEG;
        ea.eyes.dizzy = 0.5;
        ea.leg_fl.x = 15.0;
        ea.leg_fl.z = 20.0;
        ea.leg_fr.x = -6.0;
        ea.leg_fr.z = 17.0;
        ea.leg_bl.x = 14.0;
        ea.leg_br.x = -7.0;

        let mut z = spread(fq);
        z.chest.y = 25.0;
        z.pelvis.y = 23.5;
        z.head.y = 46.0;
        z.head.pitch = 5.0 * DEG;

        HermiteTrack::new(
            vec![
                (0.0, fq, false),
                (0.05, v, false),
                (0.13, r, false),
                (0.34, r, false),
                (0.43, g, false),
                (0.51, c, false),
                (0.57, w, true),
                (0.61, p, false),
                (0.65, l, false),
                (0.82, l, false),
                (0.885, ea, false),
                (0.925, z, false),
                (1.0, fq, false),
            ],
            0.02,
            0.012,
            0.0,
        )
    });

    let mut v = track.eval(t);
    let rx = v.root.x;
    let rz = v.root.z;
    let cr = v.root.roll.cos();
    let sr = v.root.roll.sin();
    v.root.x = 0.0;
    v.root.z = 0.0;
    for pt in [
        (&mut v.pelvis.x, &mut v.pelvis.y, &mut v.pelvis.z),
        (&mut v.chest.x, &mut v.chest.y, &mut v.chest.z),
        (&mut v.head.x, &mut v.head.y, &mut v.head.z),
        (&mut v.leg_fl.x, &mut v.leg_fl.y, &mut v.leg_fl.z),
        (&mut v.leg_fr.x, &mut v.leg_fr.y, &mut v.leg_fr.z),
        (&mut v.leg_bl.x, &mut v.leg_bl.y, &mut v.leg_bl.z),
        (&mut v.leg_br.x, &mut v.leg_br.y, &mut v.leg_br.z),
    ] {
        *pt.0 += rx * cr;
        *pt.1 -= rx * sr;
        *pt.2 += rz;
    }

    let r = clamp((t - 0.05) / 0.35, 0.0, 1.0);
    let g = spin_yaw(t);
    let c = win(t, 0.07, 0.43, 0.05);
    v.root.yaw += g;
    trot_legs(&mut v, g, TAU * 0.42, 0.5, 12.0, c);
    v.root.x += 3.5 * c * sin_turn(g / TAU);
    v.root.z += 3.5 * c * cos_turn(g / TAU);
    v.root.roll += 6.0 * DEG * c * sin_turn(r * 3.0);
    v.head.roll += 9.0 * DEG * c * sin_turn(r * 3.0 - 0.12);

    let w = win(t, 0.64, 0.85, 0.05);
    let l = (t - 0.64) / 0.115;
    v.leg_fl.z += 3.5 * w * sin_turn(l);
    v.leg_bl.z += 3.0 * w * sin_turn(l - 0.3);
    v.leg_fr.z += 2.0 * w * sin_turn(l - 0.5);
    v.leg_br.y += 2.0 * w * sin_turn(l - 0.2);
    v.head.roll += 7.0 * DEG * w * sin_turn(l * 0.5);
    v.tail.curl_up += 40.0 * DEG * bump(t, 0.745, 0.05);
    v.eyes.dizzy = smoothstep(0.12, 0.2, t) * (1.0 - smoothstep(0.885, 0.9, t));
    head_shake(&mut v, t, 0.885, 0.985, 3.0);
    v.eyes.phase = if t < 0.92 { 3.0 * t * TAU } else { 0.0 };
    v.fx.stars = smoothstep(0.52, 0.6, t) * (1.0 - smoothstep(0.85, 0.9, t));
    v.fx.phase = if t < 0.95 { frac(t * 3.0) } else { 0.0 };
    v
}

pub fn cat_stretch_at(t: f32, height: f32) -> Pose {
    let r = clamp(height / 34.0, 0.0, 1.0);
    let g = 0.5 - 0.5 * cos_turn(2.0 * t);
    let c = 0.5 - 0.5 * cos_turn(t);
    let mut w = cat_idle(0.0);
    w.pelvis = crate::pose::SpineJoint { x: 0.0, y: 32.0 - 2.0 * r, z: -20.0 - 1.5 * c, roll: 0.0 };
    w.chest = crate::pose::SpineJoint { x: 0.0, y: 15.5 + 8.0 * r + 0.6 * g, z: 11.0 - c, roll: 0.0 };
    w.head = crate::pose::HeadPose {
        x: 0.0,
        y: 32.0 + 27.0 * r + 0.8 * g,
        z: 21.0 - 9.0 * r - c,
        yaw: 0.0,
        roll: 3.0 * DEG * sin_turn(t),
        pitch: (4.0 - 2.0 * r) * DEG,
    };
    w.ear_l = crate::pose::EarPose { pitch: 14.0 * DEG, splay: 8.0 * DEG };
    w.ear_r = w.ear_l;
    w.tail.lift = 74.0 * DEG;
    w.tail.curl_up = 34.0 * DEG;
    w.tail.side = 12.0 * DEG * sin_turn(t);
    w.tail.curl_side = 34.0 * DEG * sin_turn(t - 0.14);
    for side in [1.0f32, -1.0] {
        let front = if side > 0.0 { &mut w.leg_fl } else { &mut w.leg_fr };
        front.x = side * (6.5 - r);
        front.y = height;
        front.z = REACH_Z;
        front.curl = 0.0;
        let back = if side > 0.0 { &mut w.leg_bl } else { &mut w.leg_br };
        back.z = -22.0;
    }
    w.eyes.open = 1.0 - bump(t, 0.5, 0.05);
    w
}

#[inline]
pub fn meow_at(t: f32) -> f32 {
    smoothstep(0.03, MEOW_UP, t) * (1.0 - smoothstep(MEOW_DOWN, MEOW_END, t)) - 0.16 * bump(t, 0.03, 0.05)
}

fn cat_scream(q: &mut Pose, env: f32, loud: f32, clock: f32) {
    let c = env * (0.6 + 0.4 * loud);
    let w = clamp(env, 0.0, 1.0);
    let l = env.max(0.0) * loud;
    q.pelvis.y += -1.5 * c;
    q.chest.y += 3.0 * c;
    q.chest.z += 1.5 * c;
    q.head.y += 6.0 * c;
    q.head.z += 3.0 * c;
    q.head.pitch += -19.0 * DEG * c;
    q.ear_l.pitch += 20.0 * DEG * c;
    q.ear_l.splay += 16.0 * DEG * c;
    q.ear_r.pitch += 20.0 * DEG * c;
    q.ear_r.splay += 16.0 * DEG * c;
    q.tail.lift += 16.0 * DEG * c;
    q.tail.curl_up += -22.0 * DEG * c;

    q.mouth_open = q.mouth_open.max(w * (0.62 + 0.38 * loud) * (1.0 + 0.07 * (clock * 41.0).sin()));
    q.head.x += 0.5 * l * (clock * 67.0).sin();
    q.head.roll += 1.6 * DEG * l * (clock * 53.0).sin();
    q.eyes.happy = q.eyes.happy.max(smoothstep(0.3, 0.7, env));
    q.fx.meow = q.fx.meow.max(w);
    q.fx.loud = loud;
    q.fx.boil = ((clock * 7.0).floor() % 3.0).max(0.0);
}

fn cat_roll(t: f32) -> Pose {
    let mut v = Pose::rest();
    v.root.pivot_y = 22.0;
    v.pelvis.y = 18.0;
    v.pelvis.z = -10.0;
    v.chest.y = 26.0;
    v.chest.z = 0.0;
    v.head.y = 21.0;
    v.head.z = 14.0;
    v.head.pitch = 32.0 * DEG;
    v.leg_fl = crate::pose::LegPose { x: 7.0, y: 3.0, z: 6.0, curl: 1.0 };
    v.leg_fr = crate::pose::LegPose { x: -7.0, y: 3.0, z: 6.0, curl: 1.0 };
    v.leg_bl = crate::pose::LegPose { x: 9.0, y: 2.0, z: -2.0, curl: 1.0 };
    v.leg_br = crate::pose::LegPose { x: -9.0, y: 2.0, z: -2.0, curl: 1.0 };
    v.tail.lift = -115.0 * DEG;
    v.tail.curl_up = -120.0 * DEG;
    v.tail.ground = 0.0;

    let r = TAU * t;
    v.root.pitch = r;
    let g = (0.5 + 0.5 * (r - 130.0 * DEG).cos()).powf(1.5);
    v.ear_l.pitch = (10.0 + 85.0 * g) * DEG;
    v.ear_r.pitch = v.ear_l.pitch;
    v.root.y = 2.0 * g;
    v.shadow_scale = 1.0 - 0.06 * g;
    v
}

// ---------- DOG / PUG / DACHSHUND ----------

fn dog_wag(p: &mut Pose, t: f32, freq: f32, amp: f32) {
    p.tail.side += amp * sin_turn(freq * t);
    p.tail.curl_side += amp * 1.1 * (sin_turn(freq * t - 0.16) + sin_turn(0.16));
}

fn dog_pant(p: &mut Pose, w: f32, t: f32, freq: f32) {
    p.mouth_open = p.mouth_open.max(w * (0.5 + 0.1 * sin_turn(freq * t)));
}

fn dog_ears(p: &mut Pose, sl: f32, sr: f32, pitch: f32) {
    p.ear_l.splay += sl;
    p.ear_r.splay += sr;
    p.ear_l.pitch += pitch;
    p.ear_r.pitch += pitch;
}

fn dog_sleep_base() -> Pose {
    let mut p = cat_idle(0.0);
    p.pelvis = crate::pose::SpineJoint { x: 0.0, y: 11.5, z: -15.0, roll: 0.0 };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 12.0, z: 6.0, roll: 0.0 };
    p.head = crate::pose::HeadPose { x: 3.0, y: 21.8, z: 21.0, yaw: 20.0 * DEG, pitch: 9.0 * DEG, roll: 7.0 * DEG };
    p.ear_l = crate::pose::EarPose { pitch: 0.0, splay: 0.0 };
    p.ear_r = p.ear_l;
    p.leg_fl = crate::pose::LegPose { x: 13.0, y: 0.0, z: 45.0, curl: 0.0 };
    p.leg_fr = crate::pose::LegPose { x: -9.0, y: 0.0, z: 43.0, curl: 0.0 };
    p.leg_bl = crate::pose::LegPose { x: 21.0, y: 0.0, z: -9.0, curl: 0.0 };
    p.leg_br = crate::pose::LegPose { x: -20.0, y: 0.0, z: -10.0, curl: 0.0 };
    p.tail.lift = -8.0 * DEG;
    p.tail.side = 66.0 * DEG;
    p.tail.curl_up = 0.0;
    p.tail.curl_side = 62.0 * DEG;
    p.eyes.open = 0.0;
    p.shadow_scale = 1.05;
    p
}

fn dog_sleep(t: f32) -> Pose {
    let mut p = dog_sleep_base();
    let l = 0.5 - 0.5 * cos_turn(t);
    p.root.squash = 1.0 + 0.035 * l;
    p.chest.y += 1.4 * l;
    p.pelvis.y += l;
    p.head.y += 0.6 * (0.5 - 0.5 * cos_turn(t - 0.08));
    let q = bump(t, 0.7, 0.03) + 0.7 * bump(t, 0.77, 0.03);
    p.ear_l.splay += 0.25 * q;
    p.tail.curl_side += 16.0 * DEG * q;
    p.fx.zzz = 1.0;
    p.fx.phase = t;
    p
}

fn dog_lie_down(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let za = cat_idle(0.0);
        let oa = cat_sit(0.0);
        let bq = dog_sleep(0.0);
        let mut s = oa;
        s.head.pitch = 3.0 * DEG;
        let mut tp = za;
        tp.pelvis.y = 21.0;
        tp.pelvis.z = -14.0;
        tp.chest.y = 21.0;
        tp.chest.z = 11.0;
        tp.head.y = 38.0;
        tp.head.z = 21.0;
        tp.head.yaw = 16.0 * DEG;
        tp.head.pitch = 17.0 * DEG;
        tp.tail.lift = 34.0 * DEG;
        tp.tail.curl_up = 40.0 * DEG;

        let mut l = bq;
        l.pelvis.y = 13.0;
        l.chest.y = 13.5;
        l.chest.z = 6.0;
        l.head.x = 1.0;
        l.head.y = 33.0;
        l.head.z = 23.0;
        l.head.yaw = 12.0 * DEG;
        l.head.pitch = 4.0 * DEG;
        l.head.roll = 2.0 * DEG;
        l.eyes.open = 0.6;
        l.fx.zzz = 0.0;
        let mut l2 = l;
        l2.head.y = 32.0;

        let mut q = bq;
        q.root.squash = 0.95;
        q.head.y = 20.5;
        q.fx.zzz = 0.0;

        HermiteTrack::new(
            vec![
                (0.0, za, false),
                (0.15, s, false),
                (0.19, s, false),
                (0.29, tp, false),
                (0.6, tp, false),
                (0.75, l, false),
                (0.81, l2, false),
                (0.92, q, false),
                (1.0, bq, false),
            ],
            0.03,
            0.02,
            0.015,
        )
    });
    let mut p = track.eval(t);
    let l = smoothstep(0.22, 0.68, t) * 0.45 + clamp((t - 0.22) / 0.46, 0.0, 1.0) * 0.55;
    let q = TAU * l;
    let v = win(t, 0.21, 0.69, 0.08);
    p.root.yaw = q;
    trot_legs(&mut p, q, TAU * 0.25, 0.56, 8.0, v);
    let r = q / TAU * 4.0;
    p.chest.y += 1.2 * v * cos_turn(2.0 * r);
    p.pelvis.y += 1.1 * v * cos_turn(2.0 * r - 0.2);
    p.head.y += 1.5 * v * cos_turn(2.0 * r - 0.15);
    p.pelvis.roll += 4.0 * DEG * v * sin_turn(r);
    dog_ears(&mut p, 0.12 * v * (1.0 + cos_turn(2.0 * r - 0.3)), 0.12 * v * (1.0 + cos_turn(2.0 * r - 0.3)), 0.0);
    let flap = 0.35 * bump(t, 0.91, 0.06);
    dog_ears(&mut p, flap, flap, 0.0);
    p.tail.side += 0.3 * win(t, 0.02, 0.26, 0.06) * sin_turn(t * 14.0);
    p.fx.zzz = smoothstep(0.93, 1.0, t);
    p.fx.phase = 0.0;
    p
}

fn dog_wake(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let za = cat_idle(0.0);
        let bq = dog_sleep(0.0);

        let mut s = bq;
        s.head.y = 30.0;
        s.head.z = 25.0;
        s.head.yaw = 10.0 * DEG;
        s.head.pitch = 2.0 * DEG;
        s.head.roll = 8.0 * DEG;
        s.eyes.open = 0.6;
        s.fx.zzz = 0.0;
        let mut s2 = s;
        s2.head.y = 31.0;
        s2.head.roll = -4.0 * DEG;

        let mut tp = za;
        tp.pelvis.y = 22.0;
        tp.pelvis.z = -15.0;
        tp.chest.y = 17.0;
        tp.chest.z = 7.0;
        tp.head.y = 37.0;
        tp.head.z = 20.0;
        tp.head.pitch = 4.0 * DEG;
        tp.leg_fl.z = 24.0;
        tp.leg_fr.z = 24.0;
        tp.eyes.open = 0.7;

        let mut l = za;
        l.pelvis.y = 32.0;
        l.pelvis.z = -18.0;
        l.chest.y = 13.0;
        l.chest.z = 7.0;
        l.head.y = 30.0;
        l.head.z = 20.0;
        l.head.pitch = -8.0 * DEG;
        l.leg_fl = crate::pose::LegPose { x: 11.0, y: 0.0, z: 38.0, curl: 0.0 };
        l.leg_fr = crate::pose::LegPose { x: -11.0, y: 0.0, z: 38.0, curl: 0.0 };
        l.leg_bl = crate::pose::LegPose { x: 11.0, y: 0.0, z: -18.0, curl: 0.0 };
        l.leg_br = crate::pose::LegPose { x: -11.0, y: 0.0, z: -18.0, curl: 0.0 };
        l.tail.lift = 70.0 * DEG;
        l.eyes.open = 0.0;

        let mut q = l;
        q.pelvis.y = 33.5;
        q.pelvis.z = -19.0;
        q.chest.y = 11.5;
        q.head.y = 28.5;
        q.head.pitch = -15.0 * DEG;
        q.leg_fl.z = 40.0;
        q.leg_fr.z = 40.0;
        q.mouth_open = 0.75;

        let mut v = za;
        v.chest.y = 30.5;
        v.chest.z = 15.0;
        v.head.y = 54.0;
        v.head.z = 24.0;
        v.eyes.open = 0.8;

        HermiteTrack::new(
            vec![
                (0.0, bq, false),
                (0.13, s, false),
                (0.2, s2, false),
                (0.34, tp, false),
                (0.46, l, false),
                (0.59, q, false),
                (0.72, v, false),
                (0.92, za, false),
                (1.0, za, false),
            ],
            0.03,
            0.02,
            0.0,
        )
    });
    let mut p = track.eval(t);
    p.fx.zzz = 1.0 - smoothstep(0.0, 0.09, t);
    p.fx.phase = 0.0;
    p.leg_fl.y += 4.0 * bump(t, 0.27, 0.05) + 3.0 * bump(t, 0.4, 0.05) + 5.0 * bump(t, 0.66, 0.05);
    p.leg_fr.y += 4.0 * bump(t, 0.31, 0.05) + 3.0 * bump(t, 0.43, 0.05) + 5.0 * bump(t, 0.7, 0.05);
    p.eyes.open *= 1.0 - bump(t, 0.17, 0.03);
    if t > 0.71 && t < 0.9 {
        let r = (t - 0.71) / 0.19;
        let g = (PI * r).sin().powf(1.2);
        let c = sin_turn(4.0 * r);
        let w = sin_turn(4.0 * r - 0.17);
        p.head.roll += 17.0 * DEG * g * c;
        p.head.yaw += 14.0 * DEG * g * c;
        p.chest.roll += 6.0 * DEG * g * sin_turn(4.0 * r - 0.1);
        p.pelvis.roll += 5.0 * DEG * g * sin_turn(4.0 * r - 0.22);
        dog_ears(&mut p, g * (0.55 - 0.5 * w), g * (0.55 + 0.5 * w), 0.0);
        p.tail.side -= 0.3 * g * sin_turn(4.0 * r - 0.3);
        p.eyes.open *= 1.0 - 0.95 * smoothstep(0.0, 0.2, r) * (1.0 - smoothstep(0.8, 1.0, r));
    }
    p.tail.side += 0.45 * win(t, 0.46, 0.7, 0.06) * sin_turn(t * 20.0) + 0.4 * win(t, 0.88, 1.0, 0.05) * sin_turn(t * 20.0);
    p
}

fn dog_clip(clip: ClipId, t: f32, yaw: f32, base: Pose) -> Pose {
    let p = match clip {
        ClipId::Idle => {
            let mut q = base;
            dog_wag(&mut q, t, 9.0, 24.0 * DEG);
            let tilt = win(t, 0.4, 0.8, 0.09);
            q.head.roll += 12.0 * DEG * tilt;
            q.head.y -= tilt;
            q.pelvis.x += 0.8 * sin_turn(9.0 * t);
            q
        }
        ClipId::Walk => {
            let mut q = base;
            dog_wag(&mut q, t, 2.0, 26.0 * DEG);
            let v = 0.5 + 0.5 * cos_turn(2.0 * t - 0.55);
            q.ear_l.pitch = 0.05;
            q.ear_r.pitch = 0.05;
            dog_ears(&mut q, 0.05 + 0.2 * v, 0.05 + 0.2 * v, 0.0);
            q.pelvis.roll += 2.0 * DEG * sin_turn(2.0 * t);
            q
        }
        ClipId::Run => {
            let mut q = base;
            let v = 0.5 + 0.5 * cos_turn(t - 0.72);
            q.ear_l.pitch = 0.75 - 0.35 * v;
            q.ear_r.pitch = q.ear_l.pitch;
            q.ear_l.splay = 0.15 + 0.75 * v;
            q.ear_r.splay = q.ear_l.splay;
            q.tail.lift += 12.0 * DEG;
            q.tail.curl_up += 10.0 * DEG;
            dog_pant(&mut q, 1.0, t, 1.0);
            q
        }
        ClipId::Sit => {
            let mut q = base;
            let v = win(t, 0.05, 0.93, 0.05);
            q.ear_r.splay = 0.0;
            q.ear_r.pitch = 0.0;
            q.tail.curl_side = -100.0 * DEG;
            q.tail.side = 128.0 * DEG;
            q.tail.curl_up = 0.0;
            dog_wag(&mut q, t, 10.0, 17.0 * DEG);
            q.chest.y += 0.5 * v * (0.5 - 0.5 * cos_turn(16.0 * t));
            dog_pant(&mut q, v, t, 16.0);
            q.head.pitch -= 4.0 * DEG * v;
            q
        }
        ClipId::Loading => {
            let mut q = base;
            let v = win(t, 0.1, 0.48, 0.08);
            let r = win(t, 0.56, 0.94, 0.08);
            q.head.roll += 3.0 * DEG * v - 17.0 * DEG * r;
            q.head.pitch += 7.0 * DEG;
            q.head.x += 1.5 * v - 2.0 * r;
            q.head.yaw -= 8.0 * DEG * r;
            q.ear_l.splay = 0.0;
            q.ear_r.splay = 0.0;
            let bounce = 0.14 * (bump(t, 0.19, 0.07) + bump(t, 0.65, 0.07));
            dog_ears(&mut q, bounce, bounce, 0.0);
            q.tail.curl_side = -100.0 * DEG;
            q.tail.side = 128.0 * DEG;
            dog_wag(&mut q, t, 5.0, 13.0 * DEG);
            q
        }
        ClipId::LieDown => dog_lie_down(t),
        ClipId::Sleep => dog_sleep(t),
        ClipId::Wake => dog_wake(t),
        ClipId::Purr360 => {
            let mut q = base;
            let v = win(t, 0.05, 0.97, 0.09);
            let r = 0.5 + 0.5 * cos_turn(12.0 * t - 0.2);
            q.fx.purr = 0.0;
            q.tail.wave = 0.0;
            q.tail.curl_side = 0.0;
            q.tail.lift = mix(q.tail.lift, 62.0 * DEG, v);
            q.tail.curl_up = mix(q.tail.curl_up, 45.0 * DEG, v);
            q.tail.side = 0.0;
            let g = v * sin_turn(12.0 * t);
            q.tail.side += 42.0 * DEG * g;
            q.tail.curl_side += 50.0 * DEG * v * sin_turn(12.0 * t - 0.15) + cat_idle(0.0).tail.curl_side * (1.0 - v);
            q.pelvis.x += 2.6 * g;
            q.pelvis.roll -= 6.0 * DEG * g;
            q.chest.x -= 1.2 * g;
            dog_ears(&mut q, 0.1 * v + 0.4 * v * r, 0.1 * v + 0.4 * v * r, 0.0);
            dog_pant(&mut q, win(t, 0.1, 0.92, 0.07), t, 9.0);
            q
        }
        ClipId::SpinFall => {
            let mut q = base;
            let v = win(t, 0.07, 0.46, 0.06);
            dog_ears(&mut q, 0.75 * v, 0.75 * v, 0.0);
            q.ear_l.pitch *= 1.0 - v;
            q.ear_r.pitch *= 1.0 - v;
            dog_pant(&mut q, win(t, 0.6, 0.87, 0.04), t, 14.0);
            q
        }
        ClipId::Stretch => return stretch_at(AnimalKind::Dog, t, 0.0),
        ClipId::Meow => {
            let mut q = cat_idle(0.0);
            apply_scream(AnimalKind::Dog, &mut q, meow_at(t), 1.0, t * 1.1);
            return q;
        }
        ClipId::Roll => {
            let mut q = base;
            let v = (0.5 + 0.5 * (TAU * t - 130.0 * DEG).sin()).powf(1.5);
            q.root.y = 2.0 * v;
            q.shadow_scale = 1.0 - 0.06 * v;
            q.ear_l.pitch = 2.0;
            q.ear_r.pitch = 2.0;
            q.ear_l.splay = -0.1;
            q.ear_r.splay = -0.1;
            q
        }
        _ => base,
    };
    let _ = yaw;
    p
}

fn pug_trait(p: &mut Pose, clip: ClipId, t: f32) {
    let params = match clip {
        ClipId::Idle => Some((9.0f32, 0.34f32, None)),
        ClipId::Walk => Some((2.0, 0.3, None)),
        ClipId::Run => Some((2.0, 0.2, None)),
        ClipId::Sit => Some((10.0, 0.36, None)),
        ClipId::Loading => Some((5.0, 0.26, None)),
        ClipId::Stretch => Some((8.0, 0.5, None)),
        ClipId::Purr360 => Some((12.0, 0.6, Some((0.05, 0.97)))),
        ClipId::Wake => Some((20.0, 0.4, Some((0.46, 1.0)))),
        ClipId::LieDown => Some((14.0, 0.3, Some((0.02, 0.26)))),
        _ => None,
    };
    let (r, g, c) = if let Some((freq, amp, w)) = params {
        let env = amp * w.map_or(1.0, |(a, b)| win(t, a, b, 0.06));
        let g = sin_turn(freq * t) * env;
        let c = (sin_turn(freq * t - 0.12) - if w.is_none() { sin_turn(-0.12) } else { 0.0 }) * env;
        (env, g, c)
    } else {
        (0.0, 0.0, 0.0)
    };
    let _ = r;
    p.tail.lift = 0.05;
    p.tail.curl_up = 5.5;
    p.tail.side = g;
    p.tail.curl_side = 0.12 + 0.5 * c;
    p.tail.wave = 0.0;
    p.tail.phase = 0.0;
    p.tail.ground = 0.0;
    if clip == ClipId::Sit || clip == ClipId::Loading {
        p.tail.lift = 0.0;
        p.tail.curl_up = 4.4;
    }
    if clip == ClipId::Roll {
        p.tail.lift = 1.4;
        p.tail.curl_up = 6.0;
    }
    if clip == ClipId::Sit {
        p.head.roll += 17.0 * DEG * win(t, 0.2, 0.44, 0.05) - 15.0 * DEG * win(t, 0.58, 0.8, 0.05);
    }
    if clip == ClipId::Walk || clip == ClipId::Run {
        let q = sin_turn(t - 0.1) * if clip == ClipId::Walk { 1.0 } else { 0.5 };
        p.pelvis.roll += 6.0 * DEG * q;
        p.pelvis.x += 1.6 * q;
        p.chest.roll += 4.0 * DEG * q;
    }
}

fn dachshund_trait(p: &mut Pose, clip: ClipId, t: f32) {
    if clip == ClipId::Walk || clip == ClipId::Run {
        // Short-legged Dachshund stride scale matches compact dachshund legs cleanly
        for idx in 0..4 {
            let l = p.leg_mut(idx);
            let base_z = if idx < 2 { 17.0 } else { -17.0 };
            l.z = base_z + (l.z - base_z) * 0.72;
            l.y *= 0.76;
        }
    }
    if clip == ClipId::Idle {
        let q = win(t, 0.28, 0.92, 0.25);
        p.head.roll -= 12.0 * DEG * q;
        p.head.y -= 7.0 * q;
        p.head.z += 2.0 * q;
        p.head.pitch += DEG * q * (17.0 + 4.0 * sin_turn(9.0 * t));
        p.head.yaw += 14.0 * DEG * q * sin_turn(4.0 * t);
    }
    if clip == ClipId::Roll {
        p.pelvis.y += 10.0;
        p.pelvis.z += 8.0;
        p.chest.y += 10.0;
        p.chest.z -= 8.0;
        p.head.y += 10.0;
        p.head.z -= 12.0;
        p.head.pitch += 0.25;
    }
}

// ---------- HAMSTER ----------

fn ham_twitch(p: &mut Pose, t: f32, a: f32, b: f32, freq: f32) {
    p.tail.phase = 1.5 * win(t, a, b, (b - a) * 0.25) * (freq * (t - a) / (b - a)).sin();
}

fn ham_sit_pose(mut p: Pose) -> Pose {
    p.pelvis.y += 2.0;
    p.chest.y += 6.0;
    p.head.y += 5.0;
    p.head.roll -= 0.05;
    p.leg_fl = crate::pose::LegPose { x: 5.4, y: 21.0, z: 20.5, curl: 0.4 };
    p.leg_fr = crate::pose::LegPose { x: -5.4, y: 21.0, z: 20.5, curl: 0.4 };
    p
}

fn ham_sleep_pose(mut p: Pose) -> Pose {
    p.pelvis = crate::pose::SpineJoint { x: 2.0, y: 22.0, z: -7.0, roll: p.pelvis.roll };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 19.0, z: 3.0, roll: p.chest.roll };
    p.head = crate::pose::HeadPose { x: 3.0, y: 8.0, z: 7.0, yaw: 38.0 * DEG, pitch: 20.0 * DEG, roll: 8.0 * DEG };
    p.leg_fl = crate::pose::LegPose { x: 12.0, y: p.leg_fl.y, z: 6.0, curl: 0.0 };
    p.leg_fr = crate::pose::LegPose { x: -5.0, y: p.leg_fr.y, z: 9.0, curl: 0.0 };
    p.tail.ground = 0.0;
    p.leg_bl.x = 11.0;
    p.leg_bl.z = 2.0;
    p.leg_br.x = -9.0;
    p.leg_br.z = -6.0;
    p
}

fn ham_purr_base(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let m = cat_idle(0.0);
        let mut s = cat_sit(0.0);
        s.head.x = 0.0;
        s.head.z = 13.0;
        s.head.yaw = 0.0;
        s.head.roll = 0.0;
        s.head.pitch = 6.0 * DEG;
        s.leg_bl.x = 13.0;
        s.leg_bl.z = 8.0;
        s.leg_br.x = -13.0;
        s.leg_br.z = 8.0;
        s.tail = m.tail;
        let sit = ham_sit_pose(s);
        let mut ha = m;
        ha.pelvis.y = 20.0;
        ha.chest.y = 24.0;
        ha.head.y = 44.0;
        HermiteTrack::new(
            vec![(0.0, m, false), (0.06, ha, false), (0.2, sit, false), (0.84, sit, false), (1.0, m, false)],
            0.0,
            0.0,
            0.0,
        )
    });
    track.eval(t)
}

fn hamster_clip(clip: ClipId, t: f32, yaw: f32, base: Pose) -> Pose {
    match clip {
        ClipId::Idle => {
            let mut d = base;
            ham_twitch(&mut d, t, 0.08, 0.26, 5.0);
            if t > 0.6 {
                ham_twitch(&mut d, t, 0.76, 0.96, 6.0);
            }
            d.tail.wave = 0.75 * win(t, 0.36, 0.72, 0.08) * (0.85 + 0.15 * cos_turn(8.0 * t));
            d
        }
        ClipId::Sit => {
            let mut d = ham_sit_pose(base);
            ham_twitch(&mut d, t, 0.06, 0.34, 9.0);
            if t > 0.5 {
                ham_twitch(&mut d, t, 0.62, 0.94, 10.0);
            }
            let da = win(t, 0.62, 0.94, 0.08) * sin_turn(5.0 * t);
            let n = win(t, 0.08, 0.36, 0.08);
            d.leg_fl.y += 1.5 * da;
            d.leg_fr.y -= 1.5 * da;
            d.head.y += 1.5 * n;
            d.head.pitch -= 7.0 * DEG * n;
            d
        }
        ClipId::Loading => {
            let mut d = ham_sit_pose(base);
            let da = sin_turn(4.0 * t);
            d.leg_fl.y += 0.8 * da;
            d.leg_fr.y += 0.8 * da;
            d.head.y += 0.5 * da;
            ham_twitch(&mut d, t, 0.0, 1.0, 16.0);
            d
        }
        ClipId::Sleep => {
            let mut d = ham_sleep_pose(base);
            let da = 0.5 - 0.5 * cos_turn(t);
            d.pelvis.y += 3.0 * da;
            d.chest.y += 3.0 * da;
            d.head.y += 1.2 * da;
            d
        }
        ClipId::LieDown => {
            let mut d = base;
            let sit_d = ham_sit_pose(cat_sit(0.0)).channels();
            let sit_b = cat_sit(0.0).channels();
            let slp_d = ham_sleep_pose(cat_sleep(0.0)).channels();
            let slp_b = cat_sleep(0.0).channels();
            let w1 = smoothstep(0.05, 0.24, t) * (1.0 - smoothstep(0.36, 0.56, t));
            let w2 = smoothstep(0.56, 0.9, t);
            let mut c = d.channels();
            for i in 0..N_CHANNELS {
                c[i] += (sit_d[i] - sit_b[i]) * w1 + (slp_d[i] - slp_b[i]) * w2;
            }
            d.set_channels(&c);
            d
        }
        ClipId::Wake => {
            let mut d = base;
            let slp_d = ham_sleep_pose(cat_sleep(0.0)).channels();
            let slp_b = cat_sleep(0.0).channels();
            let w = 1.0 - smoothstep(0.06, 0.32, t);
            let mut c = d.channels();
            for i in 0..N_CHANNELS {
                c[i] += (slp_d[i] - slp_b[i]) * w;
            }
            d.set_channels(&c);
            d
        }
        ClipId::Walk => {
            let mut d = base;
            d.pelvis.x += 1.2 * cos_turn(t - 0.31);
            d.pelvis.y += 1.6 * cos_turn(4.0 * t);
            d.chest.y += 1.6 * cos_turn(4.0 * t - 0.3);
            d.head.y -= 1.5;
            d
        }
        ClipId::Run => {
            let mut d = base;
            let da = 0.35;
            d.pelvis.y = mix(27.0, d.pelvis.y, da);
            d.pelvis.z = mix(-16.5, d.pelvis.z, da);
            d.chest.y = mix(26.0, d.chest.y, da);
            d.chest.z = mix(15.0, d.chest.z, da);
            d.head.y = mix(46.0, d.head.y, da);
            d.head.z = mix(29.0, d.head.z, da);
            let n = 1.6 * cos_turn(4.0 * t);
            d.pelvis.y += n;
            d.chest.y += n;
            d.head.y += 0.6 * n;
            d.ear_l.pitch += 0.2;
            d.ear_r.pitch += 0.2;
            d
        }
        ClipId::Purr360 => {
            let mut d = ham_purr_base(t);
            let n = -0.9 * yaw.sin().atan2(yaw.cos());
            let y = win(t, 0.2, 0.86, 0.08);
            let s = 6.0 * (t - 0.2) / 0.66;
            d.root.yaw = n * smoothstep(0.06, 0.2, t) * (1.0 - smoothstep(0.86, 0.98, t));
            let hop = (bump(t, 0.13, 0.07) + bump(t, 0.92, 0.06)) * (0.35 + n.abs()).min(1.0);
            d.root.y = 9.0 * hop;
            d.shadow_scale = 1.0 - 0.1 * hop;
            for side in [1.0f32, -1.0] {
                let v = (s + if side > 0.0 { 0.0 } else { 0.08 }).sin();
                let leg = if side > 0.0 { &mut d.leg_fl } else { &mut d.leg_fr };
                leg.x += side * (7.5 - 1.5 * v) * y;
                leg.y += (10.0 + 6.0 * v) * y;
                leg.z += (8.0 + 2.0 * v) * y;
                leg.curl = mix(leg.curl, 0.3, y);
            }
            d.head.pitch += (7.0 + 6.0 * (s - 0.1).sin()) * DEG * y;
            d.head.roll = 5.0 * DEG * y * (s * 0.5).sin();
            d.head.y -= 1.5 * y * s.sin();
            d.eyes.happy = base.eyes.happy;
            d.fx = base.fx;
            d
        }
        ClipId::Roll => {
            let mut p = cat_roll(t);
            let g = (0.5 + 0.5 * (TAU * t - 130.0 * DEG).cos()).powf(1.5);
            p.root.pivot_y = 20.5;
            p.root.y = 1.6 * g;
            p.pelvis.y = 20.5;
            p.pelvis.z = -9.0;
            p.chest.y = 25.5;
            p.chest.z = 1.0;
            p.head.y = 21.5;
            p.head.z = 11.5;
            p.head.pitch = 18.0 * DEG;
            p.ear_l = crate::pose::EarPose { pitch: (-12.0 + 24.0 * g) * DEG, splay: 0.24 };
            p.ear_r = p.ear_l;
            p.shadow_scale = 1.0 - 0.05 * g;
            p.leg_fl = crate::pose::LegPose { x: 7.5, y: 6.5, z: 11.0, curl: 0.52 };
            p.leg_fr = crate::pose::LegPose { x: -7.5, y: 6.5, z: 11.0, curl: 0.52 };
            p.leg_bl = crate::pose::LegPose { x: 10.0, y: 5.5, z: -5.0, curl: 0.52 };
            p.leg_br = crate::pose::LegPose { x: -10.0, y: 5.5, z: -5.0, curl: 0.52 };
            p.root.pitch = TAU * t;
            p
        }
        ClipId::SpinFall => {
            let mut d = base;
            let da = smoothstep(0.5, 0.57, t) * (1.0 - smoothstep(0.86, 0.91, t));
            d.root.pivot_y = 20.5 * smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.95, 1.0, t));
            d.root.y *= 1.0 - da;
            d.tail.ground = 1.0 - da;
            for i in 0..4 {
                let l = d.leg_mut(i);
                if l.y < 0.0 {
                    l.y *= 0.45;
                }
                l.x *= 1.0 - 0.35 * da;
                l.z *= 1.0 - 0.2 * da;
            }
            d
        }
        _ => base,
    }
}

// ---------- RABBIT ----------

fn rab_ears(p: &mut Pose, pitch: f32, splay: f32) {
    p.ear_l.pitch += pitch;
    p.ear_r.pitch += pitch;
    p.ear_l.splay += splay;
    p.ear_r.splay += splay;
}

fn rab_twitch(p: &mut Pose, t: f32, mult: f32) {
    p.tail.wave = 0.0;
    p.tail.phase = TAU * mult * t;
}

fn rab_sit(mut p: Pose) -> Pose {
    p.pelvis.y += 1.0;
    p.chest.y += 1.0;
    p.head.y += 1.0;
    p.head.roll -= 0.06;
    p
}

fn rab_sleep_pose(p: &mut Pose) {
    p.pelvis = crate::pose::SpineJoint { x: 1.0, y: 20.0, z: -11.0, roll: p.pelvis.roll };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 14.5, z: 7.0, roll: p.chest.roll };
    p.head = crate::pose::HeadPose { x: 1.0, y: 26.0, z: 17.0, yaw: 14.0 * DEG, pitch: 7.0 * DEG, roll: 4.0 * DEG };
    p.leg_fl = crate::pose::LegPose { x: 7.0, y: p.leg_fl.y, z: 14.0, curl: 0.4 };
    p.leg_fr = crate::pose::LegPose { x: -6.0, y: p.leg_fr.y, z: 15.0, curl: 0.4 };
    p.leg_bl = crate::pose::LegPose { x: 11.0, y: p.leg_bl.y, z: -1.0, curl: 0.0 };
    p.leg_br = crate::pose::LegPose { x: -11.0, y: p.leg_br.y, z: -1.0, curl: 0.0 };
    p.ear_l = crate::pose::EarPose { pitch: 1.42, splay: -0.1 };
    p.ear_r = p.ear_l;
    p.tail.wave = 0.45;
    p.tail.phase = 0.0;
}

fn rab_purr_track(t: f32) -> Pose {
    static TRACK: OnceLock<HermiteTrack> = OnceLock::new();
    let track = TRACK.get_or_init(|| {
        let n = cat_idle(0.0);
        let mut y = n;
        y.pelvis.y = 19.0;
        y.chest.y = 20.0;
        y.head.y = 41.0;
        y.head.pitch = 5.0 * DEG;

        let mut s = n;
        s.pelvis.y = 31.0;
        s.pelvis.z = -19.0;
        s.chest.y = 33.0;
        s.chest.z = 17.0;
        s.head.y = 58.0;
        s.head.z = 26.0;
        s.head.pitch = -10.0 * DEG;
        s.leg_fl = crate::pose::LegPose { x: s.leg_fl.x, y: 7.0, z: 24.0, curl: 0.5 };
        s.leg_fr = crate::pose::LegPose { x: s.leg_fr.x, y: 7.0, z: 24.0, curl: 0.5 };
        s.leg_bl = crate::pose::LegPose { x: s.leg_bl.x, y: 3.0, z: -27.0, curl: 0.0 };
        s.leg_br = crate::pose::LegPose { x: s.leg_br.x, y: 3.0, z: -27.0, curl: 0.0 };

        let mut tp = rab_sit(cat_sit(0.0));
        tp.head.x = 0.0;
        tp.head.yaw = 0.1;
        tp.head.roll = 0.0;
        tp.leg_bl = crate::pose::LegPose { x: 11.0, y: 0.0, z: -10.0, curl: 0.0 };
        tp.leg_br = crate::pose::LegPose { x: -11.0, y: 0.0, z: -10.0, curl: 0.0 };
        tp.leg_fl = crate::pose::LegPose { x: 8.6, y: 0.0, z: 17.0, curl: 0.0 };
        tp.leg_fr = crate::pose::LegPose { x: -8.6, y: 0.0, z: 17.0, curl: 0.0 };
        tp.pelvis.y = 17.0;
        tp.pelvis.z = -11.0;

        HermiteTrack::new(
            vec![
                (0.0, n, false),
                (0.09, y, false),
                (0.2, s, false),
                (0.36, y, false),
                (0.42, y, false),
                (0.53, s, false),
                (0.69, y, false),
                (0.77, tp, false),
                (0.88, tp, false),
                (1.0, n, false),
            ],
            0.0,
            0.0,
            0.0,
        )
    });
    track.eval(t)
}

fn rab_thump_impulse(clock: f32) -> (f32, f32) {
    let mut y = 0.0f32;
    let mut s = 0.0f32;
    let t = ((clock - 0.12) / 0.36).round() as i32;
    for l in (t - 1).max(0)..=(t + 1) {
        if l % 3 == 2 {
            continue;
        }
        let q = clock - 0.12 - 0.36 * l as f32;
        if q > -0.12 && q < 0.0 {
            y += if q < -0.05 {
                smoothstep(-0.12, -0.05, q)
            } else {
                1.0 - ((q + 0.05) / 0.05).powi(2)
            };
        }
        if q >= 0.0 && q < 0.24 {
            s += smoothstep(0.0, 0.03, q) * (1.0 - q / 0.24).powi(2) * (q * 26.0 * TAU).sin();
        }
    }
    (y, s)
}

fn rabbit_clip(clip: ClipId, t: f32, _yaw: f32, base: Pose) -> Pose {
    match clip {
        ClipId::Idle => {
            let mut p = base;
            rab_twitch(&mut p, t, 14.0);
            let l = win(t, 0.66, 0.92, 0.06);
            p.ear_r.splay += 0.3 * l;
            p.ear_r.pitch += 0.2 * l;
            rab_ears(&mut p, 0.04 * (1.0 - cos_turn(t)), 0.0);
            p
        }
        ClipId::Walk => {
            let mut p = base;
            rab_twitch(&mut p, t, 2.0);
            const B: [(usize, f32, f32, bool, f32); 4] = [
                (2, 0.0, 0.44, false, 1.0),
                (3, 0.02, 0.44, false, -1.0),
                (0, 0.52, 0.4, true, 1.0),
                (1, 0.6, 0.4, true, -1.0),
            ];
            for (idx, ph, duty, front, side) in B {
                let (z, y, curl, _) = foot_cycle(t - ph, WALK_STRIDE, duty, if front { 9.0 } else { 10.0 });
                let leg = p.leg_mut(idx);
                leg.x = side * 8.6;
                leg.z = (if front { 17.0 } else { -17.0 }) + z;
                leg.y = y;
                leg.curl = 0.6 * curl;
            }
            let q = cos_turn(t - 0.46);
            p.pelvis = crate::pose::SpineJoint { x: 0.0, y: 27.5 + 5.5 * cos_turn(t - 0.72), z: -15.5 - 3.0 * q, roll: 0.0 };
            p.chest = crate::pose::SpineJoint { x: 0.0, y: 28.5 + 5.0 * cos_turn(t - 0.28), z: 13.5 + 3.0 * q, roll: 0.0 };
            p.head = crate::pose::HeadPose {
                x: 0.0,
                y: 53.0 + 5.5 * cos_turn(t - 0.33),
                z: 24.0 + 3.0 * q,
                yaw: 0.0,
                roll: 0.0,
                pitch: 3.0 * DEG - 7.0 * DEG * cos_turn(t - 0.24),
            };
            let ep = 0.3 + 0.26 * cos_turn(t - 0.4) - p.ear_l.pitch;
            rab_ears(&mut p, ep, 0.0);
            p.ear_l.splay = -0.16;
            p.ear_r.splay = -0.16;
            p.tail.wave = 0.15 + 0.4 * cos_turn(t - 0.52);
            p.shadow_scale = 1.0 - 0.05 * (0.5 + 0.5 * q);
            p
        }
        ClipId::Run => {
            let mut p = base;
            rab_twitch(&mut p, t, 2.0);
            let l = cos_turn(t - 0.36);
            let q = 0.5 + 0.5 * cos_turn(2.0 * t - 0.74);
            p.pelvis.y = 25.0 + 5.0 * q + 6.0 * cos_turn(t - 0.74);
            p.chest.y = 26.0 + 5.0 * q + 6.0 * cos_turn(t - 0.22);
            p.pelvis.z = -16.0 - 5.0 * l;
            p.chest.z = 14.0 + 6.0 * l;
            p.head.y = 47.0 + 5.0 * q + 6.0 * cos_turn(t - 0.27);
            p.head.z = 27.0 + 5.0 * l;
            p.head.pitch = 5.0 * DEG - 9.0 * DEG * cos_turn(t - 0.2);
            p.ear_l.pitch = 0.95 + 0.25 * cos_turn(t - 0.36);
            p.ear_r.pitch = p.ear_l.pitch;
            p.ear_l.splay = 0.02;
            p.ear_r.splay = 0.02;
            p.tail.wave = 0.25 + 0.35 * cos_turn(t - 0.5);
            p
        }
        ClipId::Sit => {
            let mut p = rab_sit(base);
            rab_twitch(&mut p, t, 14.0);
            let l = win(t, 0.14, 0.36, 0.05);
            let q = win(t, 0.58, 0.86, 0.05);
            p.ear_l.splay += 0.45 * l;
            p.ear_l.pitch += 0.25 * l;
            p.ear_r.splay += 0.45 * q;
            p.ear_r.pitch += 0.3 * q;
            p.head.yaw += 5.0 * DEG * (l - q);
            p
        }
        ClipId::Loading => {
            let mut p = rab_sit(base);
            rab_twitch(&mut p, t, 12.0);
            for side in [1, -1] {
                let v = 2.0 * t + if side > 0 { 0.0 } else { 0.5 };
                let ear = if side > 0 { &mut p.ear_l } else { &mut p.ear_r };
                ear.pitch += 0.38 - 0.38 * cos_turn(v);
                ear.splay += 0.1 - 0.1 * cos_turn(v - 0.08);
            }
            p.tail.wave = 0.0;
            p
        }
        ClipId::Sleep => {
            let mut p = base;
            rab_sleep_pose(&mut p);
            let l = 0.5 - 0.5 * cos_turn(t);
            let q = bump(t, 0.72, 0.03) + 0.6 * bump(t, 0.79, 0.03);
            p.pelvis.y += 2.0 * l;
            p.chest.y += 2.0 * l;
            p.head.y += 1.6 * (0.5 - 0.5 * cos_turn(t - 0.08));
            p.ear_l.pitch -= 0.25 * q;
            p
        }
        ClipId::LieDown => {
            let mut p = base;
            let mut slp_b = cat_sleep(0.0);
            let slp_cat = slp_b;
            rab_sleep_pose(&mut slp_b);
            let sit_cat = cat_sit(0.0);
            let sit_r = rab_sit(sit_cat);
            let w1 = smoothstep(0.05, 0.24, t) * (1.0 - smoothstep(0.36, 0.56, t));
            let w2 = smoothstep(0.5, 0.88, t);
            let sb = sit_cat.channels();
            let sr = sit_r.channels();
            let lb = slp_cat.channels();
            let lr = slp_b.channels();
            let mut ch = p.channels();
            for i in 0..N_CHANNELS {
                ch[i] += (sr[i] - sb[i]) * w1 + (lr[i] - lb[i]) * w2;
            }
            p.set_channels(&ch);
            p.tail.phase = TAU * 6.0 * (t / 0.8).min(1.0);
            p.tail.wave = 0.45 * smoothstep(0.5, 0.88, t);
            p
        }
        ClipId::Wake => {
            let mut p = base;
            let slp_cat = cat_sleep(0.0);
            let mut slp_r = slp_cat;
            rab_sleep_pose(&mut slp_r);
            let w = 1.0 - smoothstep(0.04, 0.3, t);
            let lb = slp_cat.channels();
            let lr = slp_r.channels();
            let mut ch = p.channels();
            for i in 0..N_CHANNELS {
                ch[i] += (lr[i] - lb[i]) * w;
            }
            p.set_channels(&ch);
            p.tail.phase = TAU * 9.0 * t;
            p.tail.wave = 0.45 * w + 0.3 * win(t, 0.4, 0.68, 0.1);
            rab_ears(&mut p, 0.6 * win(t, 0.4, 0.68, 0.1), 0.0);
            p
        }
        ClipId::PawLeft | ClipId::PawRight | ClipId::PawBoth => {
            let mut p = base;
            p.tail.wave = 0.0;
            p.tail.phase = TAU * 2.0 * t;
            let l = 0.35 * bump(t, 0.3, 0.14) - 0.3 * bump(t, 0.47, 0.1);
            rab_ears(&mut p, l, 0.0);
            p.tail.wave = 0.9 * l;
            p
        }
        ClipId::Purr360 => {
            let mut p = rab_purr_track(t);
            let mut v = 0.0f32;
            let mut r = 0.0f32;
            let mut g = 0.0f32;
            for w in [0.12f32, 0.45] {
                let l = clamp((t - w) / 0.23, 0.0, 1.0);
                v += 4.0 * l * (1.0 - l);
                r += PI * smoothstep(0.0, 1.0, l);
                g += (if w < 0.3 { 1.0 } else { -1.0 })
                    * sin_turn(l)
                    * if l > 0.0 && l < 1.0 { 1.0 } else { 0.0 }
                    * (PI * l).sin();
            }
            p.root.yaw = r;
            p.root.y = 27.0 * v;
            p.shadow_scale = 1.0 - 0.3 * v;
            p.shadow_alpha = 1.0 - 0.45 * v;
            p.pelvis.roll = 0.5 * g;
            p.chest.roll = -0.3 * g;
            p.root.roll = 0.26 * g;
            p.head.roll += 0.35 * g;
            p.leg_bl.x += 7.0 * g;
            p.leg_br.x += 7.0 * g;
            let ear_fn = |x: f32| {
                0.55 * bump(x, 0.17, 0.07) - 0.35 * bump(x, 0.30, 0.07) + 0.45 * bump(x, 0.39, 0.05)
                    + 0.55 * bump(x, 0.50, 0.07) - 0.35 * bump(x, 0.63, 0.07) + 0.45 * bump(x, 0.72, 0.05)
            };
            rab_ears(&mut p, ear_fn(t) + 0.12 * win(t, 0.74, 0.95, 0.06), 0.25 * v);
            p.tail.wave = 1.2 * ear_fn(t - 0.02) * win(t, 0.02, 0.98, 0.04);
            p.tail.phase = TAU * 8.0 * t;
            p.eyes.happy = base.eyes.happy;
            p.fx = base.fx;
            p
        }
        ClipId::SpinFall => {
            let mut p = base;
            let l = smoothstep(0.5, 0.57, t) * (1.0 - smoothstep(0.86, 0.91, t));
            let q = win(t, 0.07, 0.46, 0.08);
            let v = 0.3 * ((t - 0.64) / 0.115 * TAU).sin() * win(t, 0.62, 0.86, 0.05);
            p.root.pivot_y = 20.0 * smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.95, 1.0, t));
            p.root.y *= 1.0 - l;
            for i in 0..4 {
                let leg = p.leg_mut(i);
                if leg.y < 0.0 {
                    leg.y *= 0.6;
                }
                leg.x *= 1.0 - 0.3 * l;
                leg.z *= 1.0 - 0.15 * l;
            }
            rab_ears(&mut p, 0.35 * q + 0.5 * l + v, 1.0 * q + 0.25 * l);
            p.tail.wave = 0.2 * q + v;
            p.tail.phase = 0.0;
            p.tail.ground = 1.0;
            p
        }
        ClipId::Roll => {
            let mut p = cat_roll(t);
            let g = (0.5 + 0.5 * (TAU * t - 130.0 * DEG).cos()).powf(1.5);
            p.root.pivot_y = 21.0;
            p.root.y = 2.0 * g;
            p.pelvis.y = 19.5;
            p.pelvis.z = -10.5;
            p.chest.y = 25.5;
            p.chest.z = 0.5;
            p.head.y = 22.0;
            p.head.z = 12.5;
            p.head.pitch = 20.0 * DEG;
            p.ear_l = crate::pose::EarPose { pitch: (-24.0 + 28.0 * g) * DEG, splay: 0.28 };
            p.ear_r = p.ear_l;
            p.shadow_scale = 1.0 - 0.06 * g;
            p.tail.wave = 0.65;
            p.tail.phase = 0.0;
            p.tail.ground = 0.0;
            p.leg_fl = crate::pose::LegPose { x: 7.0, y: 6.0, z: 11.5, curl: 0.55 };
            p.leg_fr = crate::pose::LegPose { x: -7.0, y: 6.0, z: 11.5, curl: 0.55 };
            p.leg_bl = crate::pose::LegPose { x: 9.0, y: 5.0, z: -4.5, curl: 0.45 };
            p.leg_br = crate::pose::LegPose { x: -9.0, y: 5.0, z: -4.5, curl: 0.45 };
            p.root.pitch = TAU * t;
            p
        }
        ClipId::Meow => {
            let mut p = cat_idle(0.0);
            apply_scream(AnimalKind::Rabbit, &mut p, meow_at(t), 1.0, t * 1.1);
            p.tail.phase = TAU * 3.0 * t;
            p
        }
        ClipId::Stretch => stretch_at(AnimalKind::Rabbit, t, 0.0),
    }
}

pub fn eval_clip(kind: AnimalKind, clip: ClipId, t: f32, yaw: f32) -> Pose {
    let base = match clip {
        ClipId::Idle => cat_idle(t),
        ClipId::Walk => cat_walk(t),
        ClipId::Run => cat_run(t),
        ClipId::Sit => cat_sit(t),
        ClipId::Loading => cat_loading(t),
        ClipId::LieDown => cat_lie_down(t),
        ClipId::Sleep => cat_sleep(t),
        ClipId::Wake => cat_wake(t),
        ClipId::PawLeft => cat_paw_side(t, yaw, 1),
        ClipId::PawRight => cat_paw_side(t, yaw, -1),
        ClipId::PawBoth => cat_paw_both(t, yaw),
        ClipId::SpinFall => cat_spin_fall(t),
        ClipId::Purr360 => cat_purr360(t),
        ClipId::Stretch => cat_stretch_at(t, 0.0),
        ClipId::Meow => {
            let mut q = cat_idle(0.0);
            cat_scream(&mut q, meow_at(t), 1.0, t * 1.1);
            q
        }
        ClipId::Roll => cat_roll(t),
    };

    match kind {
        AnimalKind::Cat => base,
        AnimalKind::Dog => dog_clip(clip, t, yaw, base),
        AnimalKind::Pug => {
            let mut p = dog_clip(clip, t, yaw, base);
            pug_trait(&mut p, clip, t);
            p
        }
        AnimalKind::Dachshund => {
            let mut p = dog_clip(clip, t, yaw, base);
            dachshund_trait(&mut p, clip, t);
            p
        }
        AnimalKind::Hamster => hamster_clip(clip, t, yaw, base),
        AnimalKind::Mouse => mouse_clip(clip, t, yaw, base),
        AnimalKind::Rabbit => rabbit_clip(clip, t, yaw, base),
        AnimalKind::Tiger | AnimalKind::Lion => bigcat_clip(clip, t, base),
        AnimalKind::Wolf | AnimalKind::Fox => wild_canid_clip(kind, clip, t, yaw, base),
        AnimalKind::Panda | AnimalKind::RedPanda | AnimalKind::Capybara => bear_cavy_clip(kind, clip, t, base),
        AnimalKind::Penguin | AnimalKind::Duck => bird_clip(kind, clip, t, base),
        AnimalKind::Frog => frog_clip(clip, t, base),
        AnimalKind::Axolotl => axolotl_clip(clip, t, base),
        AnimalKind::Spider => spider_clip(clip, t, base),
        AnimalKind::Crab | AnimalKind::HermitCrab => crab_clip(kind, clip, t, base),
    }
}

fn mouse_clip(clip: ClipId, t: f32, yaw: f32, base: Pose) -> Pose {
    let mut p = hamster_clip(clip, t, yaw, base);
    if clip == ClipId::Idle {
        p.tail.side = 22.0 * DEG * sin_turn(t);
        p.tail.curl_side = 36.0 * DEG * cos_turn(t - 0.15);
    } else if clip == ClipId::Walk || clip == ClipId::Run {
        p.tail.lift = 22.0 * DEG;
        p.tail.side = 26.0 * DEG * sin_turn(t * 2.0);
        p.tail.curl_side = 40.0 * DEG * sin_turn(t * 2.0 - 0.2);
    }
    p
}

fn bigcat_clip(clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = base;
    match clip {
        ClipId::Walk => {
            p.head.y -= 2.0;
            p.chest.roll *= 1.15;
            p.pelvis.roll *= 1.15;
            p.tail.lift = 18.0 * DEG + 5.0 * DEG * sin_turn(t * 2.0);
            p.tail.curl_up = 32.0 * DEG;
        }
        ClipId::Meow => {
            p = cat_idle(0.0);
            let env = meow_at(t).max(0.0);
            cat_scream(&mut p, env, 1.0, t);
            p.chest.y += 2.5 * env;
            p.head.pitch -= 8.0 * DEG * env;
            p.mouth_open = (env * 1.12).clamp(0.0, 1.12);
        }
        _ => {}
    }
    p
}

fn wild_canid_clip(kind: AnimalKind, clip: ClipId, t: f32, yaw: f32, base: Pose) -> Pose {
    let mut p = dog_clip(clip, t, yaw, base);
    if clip == ClipId::Idle {
        p.ear_l.pitch = 4.0 * DEG;
        p.ear_r.pitch = 4.0 * DEG;
        p.tail.lift = if kind == AnimalKind::Fox { 28.0 * DEG } else { 22.0 * DEG };
        p.tail.curl_up = if kind == AnimalKind::Fox { 32.0 * DEG } else { 18.0 * DEG };
        p.tail.side = 16.0 * DEG * sin_turn(2.0 * t);
    } else if clip == ClipId::Meow {
        let env = meow_at(t).max(0.0);
        if kind == AnimalKind::Wolf {
            p = cat_sit(0.0);
            p.head.pitch = -38.0 * DEG * smoothstep(0.08, 0.35, t) * (1.0 - smoothstep(0.75, 0.98, t));
            p.head.y += 5.0 * env;
            p.mouth_open = (env * 0.85).clamp(0.0, 0.95);
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
            p.eyes.open = 1.0 - 0.5 * env;
        }
    }
    p
}

fn bear_cavy_clip(kind: AnimalKind, clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = base;
    match clip {
        ClipId::Walk | ClipId::Run => {
            let amp = if clip == ClipId::Run { 5.2 } else { 3.4 };
            p.pelvis.roll += amp * DEG * sin_turn(t * 2.0);
            p.chest.roll -= amp * DEG * sin_turn(t * 2.0);
            p.head.y -= 2.0;
            for idx in 0..4 {
                let l = p.leg_mut(idx);
                let base_z = if idx < 2 { 15.5 } else { -15.5 };
                l.z = base_z + (l.z - base_z) * 0.80;
                l.y *= 0.82;
            }
            if kind == AnimalKind::Capybara {
                p.head.pitch += 4.0 * DEG;
                p.head.roll += 2.0 * DEG * sin_turn(t * 2.0);
            }
            if kind == AnimalKind::RedPanda {
                p.tail.lift = 24.0 * DEG;
                p.tail.curl_up = 16.0 * DEG;
                p.tail.side = 22.0 * DEG * sin_turn(t * 2.0);
            }
        }
        ClipId::Sit => {
            if kind == AnimalKind::Panda {
                p.chest.y -= 2.0;
                p.pelvis.y += 1.0;
                p.head.roll += 6.0 * DEG * sin_turn(t);
            }
        }
        ClipId::Meow => {
            p = cat_idle(0.0);
            let env = meow_at(t).max(0.0);
            cat_scream(&mut p, env * 0.75, 0.8, t);
            p.head.pitch -= 6.0 * DEG * env;
            if kind == AnimalKind::RedPanda {
                p.chest.y += 7.0 * env;
                p.head.y += 8.0 * env;
                p.leg_fl.y += 12.0 * env;
                p.leg_fr.y += 12.0 * env;
            }
        }
        _ => {}
    }
    p
}

fn bird_clip(kind: AnimalKind, clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = Pose::rest();
    p.fx = base.fx;
    p.eyes = base.eyes;
    let is_penguin = kind == AnimalKind::Penguin;
    // Upright posture for Penguin, horizontal compact waterbird posture for Duck
    p.pelvis.y = if is_penguin { 15.0 } else { 15.5 };
    p.pelvis.z = if is_penguin { -4.0 } else { -11.0 };
    p.chest.y = if is_penguin { 30.0 } else { 20.5 };
    p.chest.z = if is_penguin { 1.0 } else { 6.0 };
    p.head.y = if is_penguin { 48.0 } else { 36.0 };
    p.head.z = if is_penguin { 4.0 } else { 12.0 };
    p.leg_fl = crate::pose::LegPose { x: 9.0, y: 0.0, z: 4.0, curl: 0.0 };
    p.leg_fr = crate::pose::LegPose { x: -9.0, y: 0.0, z: 4.0, curl: 0.0 };
    p.leg_bl = crate::pose::LegPose { x: 8.5, y: 0.0, z: -2.0, curl: 0.0 };
    p.leg_br = crate::pose::LegPose { x: -8.5, y: 0.0, z: -2.0, curl: 0.0 };
    // ear_l.splay encodes wing flap angle [0..1+]; ear_r.splay encodes beak/bill open
    p.ear_l.splay = 0.08;
    p.ear_r.splay = 0.0;

    match clip {
        ClipId::Idle => {
            let b = 0.5 - 0.5 * cos_turn(2.0 * t);
            p.chest.y += 1.2 * b;
            p.head.y += 1.6 * b;
            p.head.yaw = 10.0 * DEG * bump(t, 0.55, 0.18);
            p.ear_l.splay = 0.12 + 0.18 * bump(t, 0.55, 0.15);
            p.eyes.open = 1.0 - bump(t, 0.35, 0.035);
        }
        ClipId::Walk | ClipId::Run => {
            let spd = if clip == ClipId::Run { 2.0 } else { 1.0 };
            let wad = sin_turn(t * spd * 2.0);
            let hop = (cos_turn(t * spd * 4.0) * 0.5 + 0.5) * 2.2;
            p.root.roll = 9.0 * DEG * wad;
            p.pelvis.y += hop;
            p.chest.y += hop;
            p.head.y += hop;
            p.head.roll = -4.0 * DEG * wad;
            p.leg_fl.y = (6.5 * sin_turn(t * spd * 2.0)).max(0.0);
            p.leg_fr.y = (6.5 * -sin_turn(t * spd * 2.0)).max(0.0);
            p.leg_fl.z += 5.0 * cos_turn(t * spd * 2.0);
            p.leg_fr.z -= 5.0 * cos_turn(t * spd * 2.0);
            p.ear_l.splay = if clip == ClipId::Run { 0.72 + 0.32 * sin_turn(t * 6.0) } else { 0.34 + 0.18 * wad.abs() };
        }
        ClipId::Sit => {
            let b = 0.5 - 0.5 * cos_turn(2.0 * t);
            p.pelvis.y -= 3.5;
            p.chest.y -= 2.5 - 0.8 * b;
            p.head.y -= 2.5 - 1.0 * b;
            p.head.yaw = 14.0 * DEG * sin_turn(t);
            p.ear_l.splay = 0.14 + 0.12 * b;
            p.eyes.open = 1.0 - bump(t, 0.42, 0.035);
        }
        ClipId::Loading => {
            p.pelvis.y -= 3.5;
            p.chest.y -= 3.0;
            p.head.y -= 3.0;
            p.head.roll = 10.0 * DEG * sin_turn(2.0 * t);
            p.spinner_alpha = 1.0;
            p.spinner_phase = frac(4.0 * t);
        }
        ClipId::Sleep => {
            p.pelvis.y = 11.0;
            p.chest.y = 15.0;
            p.head.y = 22.0;
            p.head.pitch = 18.0 * DEG;
            p.head.yaw = 26.0 * DEG;
            p.eyes.open = 0.0;
            p.fx.zzz = 1.0;
            p.fx.phase = t;
        }
        ClipId::LieDown => {
            let k = smoothstep(0.1, 0.85, t);
            p.pelvis.y = mix(p.pelvis.y, 11.0, k);
            p.chest.y = mix(p.chest.y, 15.0, k);
            p.head.y = mix(p.head.y, 22.0, k);
            p.head.pitch = 18.0 * DEG * smoothstep(0.2, 0.9, t);
            p.head.yaw = 26.0 * DEG * smoothstep(0.2, 0.9, t);
            p.eyes.open = 1.0 - smoothstep(0.6, 0.95, t);
            p.fx.zzz = smoothstep(0.85, 1.0, t);
        }
        ClipId::Wake => {
            let k = smoothstep(0.1, 0.75, t);
            p.pelvis.y = mix(11.0, p.pelvis.y, k);
            p.chest.y = mix(15.0, p.chest.y, k);
            p.head.y = mix(22.0, p.head.y, k);
            p.head.pitch = mix(18.0 * DEG, 0.0, k);
            p.head.yaw = mix(26.0 * DEG, 0.0, k);
            p.ear_l.splay = 0.65 * win(t, 0.4, 0.85, 0.12);
            p.eyes.open = k;
        }
        ClipId::PawLeft | ClipId::PawRight | ClipId::PawBoth => {
            let sw = bump(t, HIT_T, 0.22);
            let sgn = if clip == ClipId::PawLeft { 1.0 } else if clip == ClipId::PawRight { -1.0 } else { 0.0 };
            p.root.roll = 10.0 * DEG * sw * if sgn == 0.0 { 1.0 } else { sgn };
            p.head.pitch = 14.0 * DEG * sw;
            p.ear_l.splay = 0.95 * sw;
            p.ear_r.splay = 0.45 * sw;
            p.fx.impact_l = base.fx.impact_l;
            p.fx.impact_r = base.fx.impact_r;
        }
        ClipId::Purr360 => {
            p.root.yaw = TAU * t;
            p.root.y = 8.0 * (PI * t).sin();
            p.ear_l.splay = 0.75 + 0.35 * sin_turn(6.0 * t);
            p.eyes.happy = win(t, 0.1, 0.9, 0.1);
            p.fx.hearts = win(t, 0.15, 0.92, 0.12);
            p.fx.phase = frac(2.0 * t);
        }
        ClipId::Stretch => return stretch_at(kind, t, 12.0),
        ClipId::Meow => {
            let env = meow_at(t).max(0.0);
            p.head.pitch = -18.0 * DEG * env;
            p.head.y += 4.0 * env;
            p.ear_l.splay = 0.85 * env;
            p.ear_r.splay = 0.85 * env;
            p.mouth_open = env;
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
            p.eyes.happy = smoothstep(0.25, 0.7, env);
        }
        ClipId::Roll => {
            p.root.pivot_y = 20.0;
            p.root.pitch = TAU * t;
        }
        ClipId::SpinFall => {
            p.root.yaw = spin_yaw(t);
            p.ear_l.splay = 1.0 * win(t, 0.05, 0.85, 0.05);
            p.eyes.dizzy = win(t, 0.15, 0.88, 0.06);
            p.fx.stars = win(t, 0.5, 0.88, 0.08);
            p.fx.phase = frac(3.0 * t);
        }
    }
    p
}

fn frog_clip(clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = Pose::rest();
    p.pelvis = crate::pose::SpineJoint { x: 0.0, y: 12.0, z: -10.0, roll: 0.0 };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 15.0, z: 6.0, roll: 0.0 };
    p.head = crate::pose::HeadPose { x: 0.0, y: 20.0, z: 14.0, yaw: 0.0, pitch: -4.0 * DEG, roll: 0.0 };
    p.leg_fl = crate::pose::LegPose { x: 11.0, y: 0.0, z: 14.0, curl: 0.0 };
    p.leg_fr = crate::pose::LegPose { x: -11.0, y: 0.0, z: 14.0, curl: 0.0 };
    p.leg_bl = crate::pose::LegPose { x: 15.0, y: 0.0, z: -9.0, curl: 0.4 };
    p.leg_br = crate::pose::LegPose { x: -15.0, y: 0.0, z: -9.0, curl: 0.4 };
    p.eyes = base.eyes;
    p.fx = base.fx;
    match clip {
        ClipId::Idle => {
            p.cheek = 0.5 - 0.5 * cos_turn(3.0 * t);
            p.chest.y += 1.4 * p.cheek;
            p.eyes.open = 1.0 - bump(t, 0.4, 0.04);
        }
        ClipId::Walk | ClipId::Run => {
            // 4-phase genuine leap cycle (integer 1.0/cycle so Walk/Run loops seamlessly at t=1.0)
            let is_run = clip == ClipId::Run;
            let cyc = frac(t);
            if cyc < 0.22 {
                let u = smoothstep(0.0, 0.22, cyc);
                p.pelvis.y = mix(12.0, 8.8, u);
                p.chest.y = mix(15.0, 11.4, u);
                p.head.y = mix(20.0, 15.8, u);
                p.root.pitch = 6.0 * DEG * u;
                p.root.squash = 1.0 + 0.14 * u;
                p.leg_bl.z = mix(-9.0, -7.0, u);
                p.leg_br.z = p.leg_bl.z;
            } else if cyc < 0.68 {
                let u = (cyc - 0.22) / 0.46;
                let arc = (PI * u).sin().powf(0.80);
                let h = if is_run { 27.0 } else { 19.0 } * arc;
                let kick = smoothstep(0.0, 0.28, u) * (1.0 - smoothstep(0.55, 0.92, u));
                let reach = smoothstep(0.32, 0.85, u);
                // Hand the crouch compression into the launch instead of snapping the
                // spine, pitch and hind feet back to their standing values on this frame.
                let hand = smoothstep(0.0, 0.26, u);
                p.root.y = h;
                p.pelvis.y = mix(8.8, 12.0, hand);
                p.chest.y = mix(11.4, 15.0, hand);
                p.head.y = mix(15.8, 20.0, hand);
                p.root.pitch = mix(
                    6.0 * DEG,
                    mix(-24.0 * DEG, 15.0 * DEG, reach) * (1.0 - 0.15 * (1.0 - arc)),
                    hand,
                );
                p.root.squash = mix(1.14, mix(1.12, 0.90, arc), hand);
                p.pelvis.z = -10.0 - 3.5 * kick;
                p.chest.z = 6.0 + 2.5 * reach;
                p.leg_bl.z = mix(-7.0, -9.0 - 15.5 * kick, hand);
                p.leg_br.z = p.leg_bl.z;
                p.leg_bl.y = 5.5 * kick;
                p.leg_br.y = 5.5 * kick;
                p.leg_fl.z = 14.0 + 10.5 * reach;
                p.leg_fr.z = p.leg_fl.z;
                p.leg_fl.y = 7.0 * arc;
                p.leg_fr.y = 7.0 * arc;
                p.shadow_scale = 1.0 - 0.32 * arc;
                p.shadow_alpha = 1.0 - 0.42 * arc;
            } else {
                // Landing absorb eases every channel the flight left behind back to the
                // standing pose, so the cycle stays C0 continuous across cyc = 0.68 and 1.0.
                let u = (cyc - 0.68) / 0.32;
                let absorb = (PI * u).sin();
                p.pelvis.y = 12.0 - 2.6 * absorb;
                p.chest.y = 15.0 - 2.4 * absorb;
                p.head.y = 20.0 - 2.0 * absorb;
                p.chest.z = mix(8.5, 6.0, u);
                p.root.squash = mix(1.12, 1.0 + 0.16 * absorb, u);
                p.root.pitch = mix(15.0 * DEG * 0.85, 0.0, u);
                p.leg_fl.z = mix(24.5, 14.0, u);
                p.leg_fr.z = p.leg_fl.z;
            }
        }
        ClipId::Sit => {
            let b = 0.5 - 0.5 * cos_turn(2.0 * t);
            p.pelvis.y = 11.5;
            p.chest.y = 16.5 + 1.2 * b;
            p.head.y = 22.5 + 1.4 * b;
            p.head.pitch = -8.0 * DEG;
            p.head.yaw = 14.0 * DEG * bump(t, 0.55, 0.22);
            p.cheek = 0.45 * b;
            p.eyes.open = 1.0 - bump(t, 0.35, 0.04);
        }
        ClipId::Loading => {
            let b = 0.5 - 0.5 * cos_turn(4.0 * t);
            p.pelvis.y = 11.5;
            p.chest.y = 16.0;
            p.head.y = 21.5;
            p.head.roll = 11.0 * DEG * sin_turn(2.0 * t);
            p.cheek = 0.5 * b;
            p.spinner_alpha = 1.0;
            p.spinner_phase = frac(4.0 * t);
        }
        ClipId::Sleep => {
            p.pelvis.y = 8.0;
            p.chest.y = 8.8;
            p.head.y = 12.0;
            p.head.pitch = 10.0 * DEG;
            p.root.squash = 1.12;
            p.eyes.open = 0.0;
            p.fx.zzz = 1.0;
            p.fx.phase = t;
        }
        ClipId::LieDown => {
            let k = smoothstep(0.08, 0.88, t);
            p.pelvis.y = mix(12.0, 8.0, k);
            p.chest.y = mix(15.0, 8.8, k);
            p.head.y = mix(20.0, 12.0, k);
            p.head.pitch = mix(-4.0 * DEG, 10.0 * DEG, k);
            p.root.squash = mix(1.0, 1.12, k);
            p.eyes.open = 1.0 - smoothstep(0.55, 0.92, t);
            p.fx.zzz = smoothstep(0.84, 1.0, t);
        }
        ClipId::Wake => {
            let k = smoothstep(0.1, 0.8, t);
            let hop = bump(t, 0.65, 0.14);
            p.pelvis.y = mix(8.0, 12.0, k) + 3.0 * hop;
            p.chest.y = mix(8.8, 15.0, k) + 4.0 * hop;
            p.head.y = mix(12.0, 20.0, k) + 4.0 * hop;
            p.head.pitch = mix(10.0 * DEG, -4.0 * DEG, k);
            p.root.squash = mix(1.12, 1.0, k);
            p.eyes.open = k;
        }
        ClipId::Stretch => return stretch_at(AnimalKind::Frog, t, 14.0),
        ClipId::Meow => {
            let env = meow_at(t).max(0.0);
            p.cheek = 1.0 * env;
            p.root.y = 7.0 * env;
            p.head.pitch = -20.0 * DEG * env;
            p.mouth_open = env;
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
        }
        ClipId::Purr360 => {
            let hop = (PI * frac(2.0 * t)).sin().max(0.0);
            p.root.y = 22.0 * hop;
            p.root.yaw = TAU * t;
            p.leg_bl.z = -9.0 - 11.0 * hop;
            p.leg_br.z = p.leg_bl.z;
            p.eyes.happy = win(t, 0.1, 0.9, 0.1);
            p.fx.hearts = win(t, 0.15, 0.92, 0.1);
            p.fx.phase = frac(2.0 * t);
        }
        ClipId::PawLeft | ClipId::PawRight | ClipId::PawBoth => {
            let sw = bump(t, HIT_T, 0.22);
            p.root.y = 7.5 * sw;
            p.head.pitch = 10.0 * DEG * sw;
            if clip != ClipId::PawRight {
                p.leg_fl.y = 10.0 * sw;
                p.leg_fl.z = 22.0;
            }
            if clip != ClipId::PawLeft {
                p.leg_fr.y = 10.0 * sw;
                p.leg_fr.z = 22.0;
            }
            p.fx.impact_l = base.fx.impact_l;
            p.fx.impact_r = base.fx.impact_r;
        }
        ClipId::Roll => {
            p.root.pivot_y = 16.0;
            p.root.pitch = TAU * t;
        }
        ClipId::SpinFall => {
            p.root.yaw = spin_yaw(t);
            p.eyes.dizzy = win(t, 0.15, 0.88, 0.06);
            p.fx.stars = win(t, 0.5, 0.88, 0.08);
            p.fx.phase = frac(3.0 * t);
        }
    }
    p
}

fn axolotl_clip(clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = Pose::rest();
    p.pelvis = crate::pose::SpineJoint { x: 0.0, y: 10.0, z: -13.0, roll: 0.0 };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 10.5, z: 7.0, roll: 0.0 };
    p.head = crate::pose::HeadPose { x: 0.0, y: 14.0, z: 21.0, yaw: 0.0, pitch: 2.0 * DEG, roll: 0.0 };
    p.leg_fl = crate::pose::LegPose { x: 11.0, y: 0.0, z: 10.0, curl: 0.0 };
    p.leg_fr = crate::pose::LegPose { x: -11.0, y: 0.0, z: 10.0, curl: 0.0 };
    p.leg_bl = crate::pose::LegPose { x: 11.0, y: 0.0, z: -11.0, curl: 0.0 };
    p.leg_br = crate::pose::LegPose { x: -11.0, y: 0.0, z: -11.0, curl: 0.0 };
    p.tail.lift = -4.0 * DEG;
    p.tail.ground = 1.0;
    p.tail.wave = 0.35;
    p.tail.phase = TAU * t;
    p.eyes = base.eyes;
    p.fx = base.fx;
    match clip {
        ClipId::Idle => {
            p.ear_l.splay = 0.16 * sin_turn(2.0 * t);
            p.tail.wave = 0.28;
            p.tail.phase = TAU * 2.0 * t;
        }
        ClipId::Walk | ClipId::Run => {
            let cyc = if clip == ClipId::Run { 4.0 } else { 2.0 };
            let sway = sin_turn(t * cyc);
            p.pelvis.x = 2.6 * sway;
            p.chest.x = -1.8 * sway;
            p.head.yaw = 8.0 * DEG * sway;
            p.tail.wave = 0.65;
            p.tail.phase = TAU * t * cyc;
            p.ear_l.splay = 0.25 * sin_turn(t * cyc);
            let st = if clip == ClipId::Run { 8.0 } else { 5.5 };
            p.leg_fl.z += st * sway;
            p.leg_br.z += st * sway;
            p.leg_fr.z -= st * sway;
            p.leg_bl.z -= st * sway;
        }
        ClipId::Sit => {
            p.chest.y = 13.0;
            p.head.y = 17.0;
            p.head.yaw = 10.0 * DEG * sin_turn(t);
            p.ear_l.splay = 0.22 * sin_turn(2.0 * t);
            p.tail.wave = 0.42;
            p.tail.phase = TAU * 2.0 * t;
        }
        ClipId::Loading => {
            p.head.roll = 10.0 * DEG * sin_turn(2.0 * t);
            p.ear_l.splay = 0.3 * sin_turn(4.0 * t);
            p.spinner_alpha = 1.0;
            p.spinner_phase = frac(4.0 * t);
        }
        ClipId::Sleep => {
            p.pelvis.y = 8.0;
            p.chest.y = 8.2;
            p.head.y = 11.2;
            p.tail.wave = 0.05;
            p.eyes.open = 0.0;
            p.fx.zzz = 1.0;
            p.fx.phase = t;
        }
        ClipId::LieDown => {
            let k = smoothstep(0.1, 0.85, t);
            p.pelvis.y = mix(10.0, 8.0, k);
            p.chest.y = mix(10.5, 8.2, k);
            p.head.y = mix(14.0, 11.2, k);
            p.tail.wave = mix(0.28, 0.05, k);
            p.eyes.open = 1.0 - smoothstep(0.55, 0.92, t);
            p.fx.zzz = smoothstep(0.84, 1.0, t);
        }
        ClipId::Wake => {
            let k = smoothstep(0.1, 0.78, t);
            p.pelvis.y = mix(8.0, 10.0, k);
            p.chest.y = mix(8.2, 10.5, k);
            p.head.y = mix(11.2, 14.0, k);
            p.ear_l.splay = 0.35 * win(t, 0.35, 0.85, 0.12);
            p.eyes.open = k;
        }
        ClipId::Stretch => return stretch_at(AnimalKind::Axolotl, t, 12.0),
        ClipId::PawLeft | ClipId::PawRight | ClipId::PawBoth => {
            let sw = bump(t, HIT_T, 0.22);
            p.chest.y += 4.5 * sw;
            p.head.y += 5.5 * sw;
            p.head.pitch = -10.0 * DEG * sw;
            p.ear_l.splay = 0.45 * sw;
            p.tail.wave = 0.7;
            p.fx.impact_l = base.fx.impact_l;
            p.fx.impact_r = base.fx.impact_r;
        }
        ClipId::Meow => {
            let env = meow_at(t).max(0.0);
            p.head.y += 4.5 * env;
            p.head.pitch = -14.0 * DEG * env;
            p.ear_l.splay = 0.45 * env;
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
        }
        ClipId::Purr360 => {
            p.root.yaw = TAU * t;
            p.root.y = 7.0 * (PI * t).sin();
            p.tail.wave = 0.85;
            p.tail.phase = TAU * 4.0 * t;
            p.eyes.happy = win(t, 0.1, 0.9, 0.1);
            p.fx.hearts = win(t, 0.15, 0.92, 0.1);
            p.fx.phase = frac(2.0 * t);
        }
        ClipId::Roll => {
            p.root.pivot_y = 14.0;
            p.root.roll = TAU * t;
        }
        ClipId::SpinFall => {
            p.root.yaw = spin_yaw(t);
            p.eyes.dizzy = win(t, 0.15, 0.88, 0.06);
            p.fx.stars = win(t, 0.5, 0.88, 0.08);
            p.fx.phase = frac(3.0 * t);
        }
    }
    p
}

fn spider_clip(clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = Pose::rest();
    p.pelvis = crate::pose::SpineJoint { x: 0.0, y: 12.0, z: -11.0, roll: 0.0 };
    p.chest = crate::pose::SpineJoint { x: 0.0, y: 12.0, z: 5.0, roll: 0.0 };
    p.head = crate::pose::HeadPose { x: 0.0, y: 12.5, z: 10.0, yaw: 0.0, pitch: 4.0 * DEG, roll: 0.0 };
    p.eyes = base.eyes;
    p.fx = base.fx;
    match clip {
        ClipId::Idle => {
            p.chest.y += 1.0 * (0.5 - 0.5 * cos_turn(2.0 * t));
            p.ear_l.splay = 0.10 * sin_turn(2.0 * t);
            p.tail.phase = TAU * 2.0 * t;
            p.tail.wave = 0.16;
        }
        ClipId::Walk | ClipId::Run => {
            let cyc = if clip == ClipId::Run { 5.0 } else { 3.0 };
            p.tail.phase = TAU * t * cyc;
            p.tail.wave = 1.0;
            // sin^2 bobbing (instead of |sin|) keeps the carapace rise/fall C1 smooth,
            // so the scuttle no longer ticks at the bottom of every bounce.
            let bob = sin_turn(t * cyc * 2.0);
            p.chest.y += 1.6 * bob * bob;
            p.pelvis.y += 1.4 * (1.0 - bob * bob);
            p.root.roll = 4.5 * DEG * sin_turn(t * cyc);
        }
        ClipId::Sit => {
            p.chest.y = 14.5;
            p.head.y = 15.2;
            p.head.pitch = -8.0 * DEG;
            p.head.yaw = 12.0 * DEG * sin_turn(t);
            p.ear_l.splay = 0.25 + 0.12 * sin_turn(2.0 * t);
            p.tail.wave = 0.2;
            p.tail.phase = TAU * t;
        }
        ClipId::Loading => {
            p.chest.y = 13.5;
            p.head.roll = 9.0 * DEG * sin_turn(2.0 * t);
            p.ear_l.splay = 0.35 * sin_turn(4.0 * t);
            p.spinner_alpha = 1.0;
            p.spinner_phase = frac(4.0 * t);
        }
        ClipId::Sleep => {
            p.chest.y = 8.5;
            p.pelvis.y = 8.5;
            p.head.y = 9.0;
            p.ear_r.pitch = 1.0;
            p.eyes.open = 0.0;
            p.fx.zzz = 1.0;
            p.fx.phase = t;
        }
        ClipId::LieDown => {
            let k = smoothstep(0.08, 0.88, t);
            p.chest.y = mix(12.0, 8.5, k);
            p.pelvis.y = mix(12.0, 8.5, k);
            p.head.y = mix(12.5, 9.0, k);
            p.ear_r.pitch = k;
            p.eyes.open = 1.0 - smoothstep(0.55, 0.92, t);
            p.fx.zzz = smoothstep(0.84, 1.0, t);
        }
        ClipId::Wake => {
            let k = smoothstep(0.1, 0.78, t);
            p.chest.y = mix(8.5, 12.0, k);
            p.pelvis.y = mix(8.5, 12.0, k);
            p.head.y = mix(9.0, 12.5, k);
            p.ear_r.pitch = 1.0 - k;
            p.ear_l.splay = 0.4 * win(t, 0.4, 0.85, 0.1);
            p.eyes.open = k;
        }
        ClipId::Stretch => return stretch_at(AnimalKind::Spider, t, 12.0),
        ClipId::Meow => {
            let env = meow_at(t).max(0.0);
            p.root.y = 8.5 * bump(t, 0.35, 0.25);
            p.ear_l.splay = 0.85 * env;
            p.head.pitch = -18.0 * DEG * env;
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
        }
        ClipId::Purr360 => {
            p.root.yaw = TAU * t;
            p.tail.phase = TAU * 6.0 * t;
            p.tail.wave = 1.0;
            p.eyes.happy = win(t, 0.1, 0.9, 0.1);
            p.fx.hearts = win(t, 0.15, 0.92, 0.1);
            p.fx.phase = frac(2.0 * t);
        }
        ClipId::PawLeft | ClipId::PawRight | ClipId::PawBoth => {
            let sw = bump(t, HIT_T, 0.22);
            p.root.y = 6.5 * sw;
            p.chest.y += 3.5 * sw;
            p.head.pitch = -10.0 * DEG * sw;
            p.ear_l.splay = sw;
            p.tail.phase = TAU * 6.0 * t;
            p.tail.wave = sw;
            p.fx.impact_l = base.fx.impact_l;
            p.fx.impact_r = base.fx.impact_r;
        }
        ClipId::Roll => {
            p.root.pivot_y = 14.0;
            p.root.pitch = TAU * t;
        }
        ClipId::SpinFall => {
            p.root.yaw = spin_yaw(t);
            p.eyes.dizzy = win(t, 0.15, 0.88, 0.06);
            p.fx.stars = win(t, 0.5, 0.88, 0.08);
            p.fx.phase = frac(3.0 * t);
        }
    }
    p
}

fn crab_clip(kind: AnimalKind, clip: ClipId, t: f32, base: Pose) -> Pose {
    let mut p = spider_clip(clip, t, base);
    p.pelvis.y = if kind == AnimalKind::HermitCrab { 14.5 } else { 12.0 };
    p.chest.y = 13.5;
    p.head.y = 15.0;
    p.head.z = 11.0;
    match clip {
        ClipId::Idle => {
            p.ear_l.splay = 0.25 * bump(t, 0.45, 0.12) + 0.2 * bump(t, 0.72, 0.12);
        }
        ClipId::Walk | ClipId::Run => {
            let cyc = if clip == ClipId::Run { 5.0 } else { 3.0 };
            p.tail.phase = TAU * t * cyc;
            p.tail.wave = 1.0;
            p.root.roll = 7.0 * DEG * sin_turn(t * cyc * 2.0);
            p.ear_l.splay = 0.3 + 0.35 * sin_turn(t * cyc * 2.0).abs();
        }
        ClipId::Sit | ClipId::Loading => {
            p.ear_l.splay = 0.28 + 0.25 * sin_turn(4.0 * t).abs();
            if clip == ClipId::Loading {
                p.spinner_alpha = 1.0;
                p.spinner_phase = frac(4.0 * t);
            } else {
                p.head.yaw = 10.0 * DEG * sin_turn(t);
            }
        }
        ClipId::Sleep | ClipId::LieDown | ClipId::Wake => {
            let k = if clip == ClipId::Sleep { 1.0 } else if clip == ClipId::LieDown { smoothstep(0.08, 0.88, t) } else { 1.0 - smoothstep(0.1, 0.78, t) };
            p.pelvis.y -= 3.0 * k;
            p.chest.y -= 3.2 * k;
            p.head.y -= 3.5 * k;
            p.ear_r.pitch = k;
        }
        ClipId::Stretch => return stretch_at(kind, t, 12.0),
        ClipId::Meow => {
            let env = meow_at(t).max(0.0);
            p.ear_l.splay = 1.0 * (0.5 + 0.5 * (t * 28.0).sin().abs()) * env;
            p.root.y = 4.0 * env;
            p.fx.meow = env;
            p.fx.loud = 1.0;
            p.fx.boil = ((t * 7.0).floor() % 3.0).max(0.0);
        }
        _ => {}
    }
    p
}

pub fn stretch_at(kind: AnimalKind, t: f32, height: f32) -> Pose {
    let mut s = cat_stretch_at(t, height);
    match kind {
        AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund => {
            let v = clamp(height / 34.0, 0.0, 1.0);
            s.head.y += 3.5 - 2.0 * v;
            s.head.pitch -= 9.0 * DEG;
            s.head.roll += 5.0 * DEG * sin_turn(t);
            s.pelvis.y += 1.2 * (0.5 - 0.5 * cos_turn(4.0 * t));
            s.ear_l.pitch = 0.04;
            s.ear_r.pitch = 0.04;
            s.ear_l.splay = 0.08 + 0.06 * cos_turn(4.0 * t - 0.2);
            s.ear_r.splay = s.ear_l.splay;
            s.tail.side = 0.0;
            s.tail.curl_side = 0.0;
            dog_wag(&mut s, t, 8.0, 34.0 * DEG);
            s.pelvis.x += 1.5 * sin_turn(8.0 * t - 0.1);
            dog_pant(&mut s, 1.0, t, 8.0);
            if kind == AnimalKind::Pug {
                pug_trait(&mut s, ClipId::Stretch, t);
            } else if kind == AnimalKind::Dachshund {
                dachshund_trait(&mut s, ClipId::Stretch, t);
            }
        }
        AnimalKind::Rabbit => {
            s.pelvis.y -= 3.0 - 2.4 * clamp(height / 32.0, 0.0, 1.0);
            rab_ears(&mut s, 1.05 - 0.4 * clamp(height / 34.0, 0.0, 1.0) + 0.05 * sin_turn(t), 0.0);
            s.tail.wave = 0.15;
            s.tail.phase = TAU * 10.0 * t;
        }
        AnimalKind::Frog => {
            let v = clamp(height / 28.0, 0.0, 1.0);
            let k = 0.5 - 0.5 * cos_turn(2.0 * t);
            s.pelvis = crate::pose::SpineJoint { x: 0.0, y: 13.0 + 3.0 * v, z: -9.5, roll: 0.0 };
            s.chest = crate::pose::SpineJoint { x: 0.0, y: 19.5 + 4.5 * v + 1.5 * k, z: 6.5, roll: 0.0 };
            s.head = crate::pose::HeadPose { x: 0.0, y: 25.5 + 5.0 * v + 1.5 * k, z: 13.5, yaw: 0.0, pitch: -16.0 * DEG, roll: 4.0 * DEG * sin_turn(t) };
            s.leg_fl = crate::pose::LegPose { x: 10.0, y: 7.0 + 4.0 * k, z: 18.0, curl: 0.0 };
            s.leg_fr = crate::pose::LegPose { x: -10.0, y: 7.0 + 4.0 * k, z: 18.0, curl: 0.0 };
            s.leg_bl = crate::pose::LegPose { x: 15.0, y: 0.0, z: -13.0 - 4.0 * k, curl: 0.15 };
            s.leg_br = crate::pose::LegPose { x: -15.0, y: 0.0, z: -13.0 - 4.0 * k, curl: 0.15 };
            s.cheek = 0.65 * k;
        }
        AnimalKind::Spider | AnimalKind::Crab | AnimalKind::HermitCrab => {
            let k = 0.5 - 0.5 * cos_turn(2.0 * t);
            s.pelvis = crate::pose::SpineJoint { x: 0.0, y: if kind == AnimalKind::HermitCrab { 14.5 } else { 12.0 }, z: -11.0, roll: 0.0 };
            s.chest = crate::pose::SpineJoint { x: 0.0, y: 16.5 + 2.8 * k, z: 6.0, roll: 0.0 };
            s.head = crate::pose::HeadPose { x: 0.0, y: 18.5 + 3.2 * k, z: 11.0, yaw: 0.0, pitch: -14.0 * DEG, roll: 5.0 * DEG * sin_turn(t) };
            s.ear_l.splay = 0.65 + 0.30 * k;
            s.tail.phase = TAU * 2.0 * t;
            s.tail.wave = 0.45;
        }
        AnimalKind::Axolotl => {
            let k = sin_turn(2.0 * t);
            s.pelvis = crate::pose::SpineJoint { x: 1.8 * k, y: 10.5, z: -13.0, roll: 0.0 };
            s.chest = crate::pose::SpineJoint { x: -1.4 * k, y: 15.5, z: 7.0, roll: 0.0 };
            s.head = crate::pose::HeadPose { x: 0.0, y: 20.5, z: 20.0, yaw: 8.0 * DEG * k, pitch: -12.0 * DEG, roll: 0.0 };
            s.ear_l.splay = 0.45 * (0.5 + 0.5 * k);
            s.tail.wave = 0.55;
            s.tail.phase = TAU * 2.0 * t;
        }
        AnimalKind::Penguin | AnimalKind::Duck => {
            let is_pen = kind == AnimalKind::Penguin;
            let k = 0.5 - 0.5 * cos_turn(3.0 * t);
            s.pelvis = crate::pose::SpineJoint { x: 0.0, y: if is_pen { 15.5 } else { 16.0 }, z: if is_pen { -4.0 } else { -11.0 }, roll: 0.0 };
            s.chest = crate::pose::SpineJoint { x: 0.0, y: if is_pen { 32.5 } else { 23.0 }, z: if is_pen { 1.0 } else { 6.0 }, roll: 0.0 };
            s.head = crate::pose::HeadPose { x: 0.0, y: if is_pen { 51.0 } else { 39.0 }, z: if is_pen { 4.0 } else { 12.0 }, yaw: 0.0, pitch: -12.0 * DEG, roll: 6.0 * DEG * sin_turn(t) };
            s.ear_l.splay = 0.72 + 0.28 * k;
        }
        _ => {}
    }
    s
}

pub fn apply_scream(kind: AnimalKind, p: &mut Pose, env: f32, loud: f32, clock: f32) {
    match kind {
        AnimalKind::Frog
        | AnimalKind::Axolotl
        | AnimalKind::Spider
        | AnimalKind::Crab
        | AnimalKind::HermitCrab
        | AnimalKind::Penguin
        | AnimalKind::Duck => {
            let q = clamp(env, 0.0, 1.0);
            p.head.pitch -= 14.0 * DEG * q;
            p.head.y += 3.0 * q;
            p.mouth_open = (q * 0.9).clamp(0.0, 1.0);
            p.fx.meow = p.fx.meow.max(q);
            p.fx.loud = loud;
            p.fx.boil = ((clock * 7.0).floor() % 3.0).max(0.0);
            match kind {
                AnimalKind::Frog => {
                    p.cheek = p.cheek.max(q);
                }
                AnimalKind::Spider | AnimalKind::Crab | AnimalKind::HermitCrab | AnimalKind::Axolotl | AnimalKind::Penguin | AnimalKind::Duck => {
                    p.ear_l.splay = p.ear_l.splay.max(0.8 * q);
                }
                _ => {}
            }
        }
        AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund => {
            let r = clock / 0.36;
            let g = (0.5 - 0.5 * cos_turn(r - 0.02)).powf(0.7);
            let c = clamp(env, 0.0, 1.0);
            let w = p.mouth_open;
            let l = p.eyes.happy;
            p.mouth_open = 0.0;
            cat_scream(p, env * (0.3 + 0.7 * g), loud, clock);
            p.mouth_open = mix(w, c * (0.3 + 0.75 * g) * (0.7 + 0.3 * loud), smoothstep(0.0, 0.3, c));
            p.fx.meow = p.fx.meow.max(c);
            p.eyes.happy = l.max(smoothstep(0.3, 0.7, c));
            let pa = c * (0.55 + 0.45 * loud);
            p.head.pitch -= 5.0 * DEG * pa * g;
            p.head.z += 2.5 * pa * g;
            p.chest.y += 1.5 * pa * g;
            p.pelvis.y -= pa * g;
            let avg_p = 0.5 * (p.ear_l.pitch + p.ear_r.pitch);
            p.ear_l.pitch = mix(avg_p, 0.15, c);
            p.ear_r.pitch = p.ear_l.pitch;
            let avg_s = 0.5 * (p.ear_l.splay + p.ear_r.splay);
            let sp = 0.1 + 0.6 * (0.5 - 0.5 * cos_turn(r - 0.2)).powf(0.7);
            p.ear_l.splay = mix(avg_s, sp, c);
            p.ear_r.splay = p.ear_l.splay;
        }
        AnimalKind::Rabbit => {
            let l = clamp(env, 0.0, 1.0);
            let q = smoothstep(0.0, 0.1, env) * (0.6 + 0.4 * loud);
            let (v, r) = rab_thump_impulse(clock);
            p.pelvis.y += (-2.5 * l + 7.0 * v - 3.5 * r) * q;
            p.pelvis.roll += 0.14 * v * q;
            p.chest.y += (2.5 * l - 1.6 * r) * q;
            p.head.y += (3.5 * l - 2.4 * r) * q;
            p.head.pitch -= 5.0 * DEG * l * q;
            p.leg_bl.y += 22.0 * v * q;
            p.leg_bl.z -= 5.0 * v * q;
            p.leg_bl.x += 3.0 * v * q;
            p.ear_l.pitch = mix(p.ear_l.pitch, 0.02 + 0.16 * r * loud, l);
            p.ear_r.pitch = mix(p.ear_r.pitch, 0.02 + 0.16 * r * loud, l);
            p.ear_l.splay = mix(p.ear_l.splay, -0.06 + 0.05 * r, l);
            p.ear_r.splay = mix(p.ear_r.splay, -0.06 + 0.05 * r, l);
            p.tail.wave = mix(p.tail.wave, 0.35 * r * loud, l);
            p.eyes.open = p.eyes.open.max(mix(p.eyes.open, 1.12, l));
            p.fx.meow = p.fx.meow.max(l);
            p.fx.loud = loud;
            p.fx.boil = ((clock * 7.0).floor() % 3.0).max(0.0);
        }
        _ => cat_scream(p, env, loud, clock),
    }
}

pub fn sit_at_lie_down(kind: AnimalKind) -> f32 {
    let sit0 = eval_clip(kind, ClipId::Sit, 0.0, 0.0);
    let mut best_t = 0.0f32;
    let mut best_err = 1e9f32;
    for i in 0..=80 {
        let b = (i as f32 / 80.0) * 0.6;
        let p = eval_clip(kind, ClipId::LieDown, b, 0.0);
        let err = (p.pelvis.x - sit0.pelvis.x).powi(2)
            + (p.pelvis.y - sit0.pelvis.y).powi(2)
            + (p.pelvis.z - sit0.pelvis.z).powi(2)
            + (p.chest.x - sit0.chest.x).powi(2)
            + (p.chest.y - sit0.chest.y).powi(2)
            + (p.chest.z - sit0.chest.z).powi(2)
            + (p.head.x - sit0.head.x).powi(2)
            + (p.head.y - sit0.head.y).powi(2)
            + (p.head.z - sit0.head.z).powi(2);
        if err < best_err {
            best_err = err;
            best_t = b;
        }
    }
    best_t
}

pub fn rise_at_wake(kind: AnimalKind) -> f32 {
    let idle0 = eval_clip(kind, ClipId::Idle, 0.0, 0.0);
    for i in 0..=100 {
        let u = i as f32 / 100.0;
        if eval_clip(kind, ClipId::Wake, u, 0.0).pelvis.y > 0.8 * idle0.pelvis.y {
            return u;
        }
    }
    0.35
}
