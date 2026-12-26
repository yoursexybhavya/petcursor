use crate::math::{mix, wrap_angle, DEG};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AnimalKind {
    Cat,
    Dog,
    Pug,
    Dachshund,
    Hamster,
    Rabbit,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CoatId {
    BlackCat = 0,
    OrangeCat = 1,
    BrownDog = 2,
    Pug = 3,
    Dachshund = 4,
    GoldenHamster = 5,
    GreyRabbit = 6,
}

impl CoatId {
    pub const ALL: [CoatId; 7] = [
        CoatId::BlackCat,
        CoatId::OrangeCat,
        CoatId::BrownDog,
        CoatId::Pug,
        CoatId::Dachshund,
        CoatId::GoldenHamster,
        CoatId::GreyRabbit,
    ];

    pub fn animal(self) -> AnimalKind {
        match self {
            CoatId::BlackCat | CoatId::OrangeCat => AnimalKind::Cat,
            CoatId::BrownDog => AnimalKind::Dog,
            CoatId::Pug => AnimalKind::Pug,
            CoatId::Dachshund => AnimalKind::Dachshund,
            CoatId::GoldenHamster => AnimalKind::Hamster,
            CoatId::GreyRabbit => AnimalKind::Rabbit,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoatId::BlackCat => "Black cat",
            CoatId::OrangeCat => "Orange striped cat",
            CoatId::BrownDog => "Brown dog",
            CoatId::Pug => "Pug",
            CoatId::Dachshund => "Dachshund",
            CoatId::GoldenHamster => "Golden hamster",
            CoatId::GreyRabbit => "Grey rabbit",
        }
    }

    pub fn word(self) -> &'static str {
        match self.animal() {
            AnimalKind::Cat => "MEOW",
            AnimalKind::Dog | AnimalKind::Dachshund => "WOOF",
            AnimalKind::Pug => "ARF",
            AnimalKind::Hamster => "SQUEAK",
            AnimalKind::Rabbit => "THUMP",
        }
    }

    pub fn pitch_rate(self) -> f32 {
        match self {
            CoatId::BlackCat => 1.06,
            CoatId::OrangeCat => 0.88,
            _ => 1.0,
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct RootPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub pivot_y: f32,
    pub squash: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct SpineJoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub roll: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct HeadPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct EarPose {
    pub pitch: f32,
    pub splay: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct LegPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub curl: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct TailPose {
    pub lift: f32,
    pub side: f32,
    pub curl_up: f32,
    pub curl_side: f32,
    pub wave: f32,
    pub phase: f32,
    pub ground: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct EyePose {
    pub open: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub happy: f32,
    pub dizzy: f32,
    pub phase: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct FxPose {
    pub zzz: f32,
    pub hearts: f32,
    pub stars: f32,
    pub impact_l: f32,
    pub impact_r: f32,
    pub purr: f32,
    pub meow: f32,
    pub loud: f32,
    pub boil: f32,
    pub phase: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct Pose {
    pub root: RootPose,
    pub pelvis: SpineJoint,
    pub chest: SpineJoint,
    pub head: HeadPose,
    pub ear_l: EarPose,
    pub ear_r: EarPose,
    pub leg_fl: LegPose,
    pub leg_fr: LegPose,
    pub leg_bl: LegPose,
    pub leg_br: LegPose,
    pub tail: TailPose,
    pub eyes: EyePose,
    pub mouth_open: f32,
    pub spinner_alpha: f32,
    pub spinner_phase: f32,
    pub shadow_alpha: f32,
    pub shadow_scale: f32,
    pub fx: FxPose,
    /// Optional animal-specific extensions (hamster cheeks/nose, rabbit ear tip fold).
    pub cheek: f32,
    pub nose_wiggle: f32,
    pub ear_tip: f32,
}

impl Default for Pose {
    fn default() -> Self {
        Self::rest()
    }
}

impl Pose {
    pub const fn rest() -> Self {
        Self {
            root: RootPose {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
                pivot_y: 0.0,
                squash: 1.0,
            },
            pelvis: SpineJoint {
                x: 0.0,
                y: 25.0,
                z: -15.0,
                roll: 0.0,
            },
            chest: SpineJoint {
                x: 0.0,
                y: 27.0,
                z: 13.0,
                roll: 0.0,
            },
            head: HeadPose {
                x: 0.0,
                y: 50.0,
                z: 22.0,
                yaw: 0.0,
                pitch: 0.0,
                roll: 0.0,
            },
            ear_l: EarPose {
                pitch: 0.0,
                splay: 0.0,
            },
            ear_r: EarPose {
                pitch: 0.0,
                splay: 0.0,
            },
            leg_fl: LegPose {
                x: 10.0,
                y: 0.0,
                z: 17.0,
                curl: 0.0,
            },
            leg_fr: LegPose {
                x: -10.0,
                y: 0.0,
                z: 17.0,
                curl: 0.0,
            },
            leg_bl: LegPose {
                x: 10.0,
                y: 0.0,
                z: -17.0,
                curl: 0.0,
            },
            leg_br: LegPose {
                x: -10.0,
                y: 0.0,
                z: -17.0,
                curl: 0.0,
            },
            tail: TailPose {
                lift: 35.0 * DEG,
                side: 0.0,
                curl_up: 40.0 * DEG,
                curl_side: 0.0,
                wave: 0.0,
                phase: 0.0,
                ground: 1.0,
            },
            eyes: EyePose {
                open: 1.0,
                look_x: 0.0,
                look_y: 0.0,
                happy: 0.0,
                dizzy: 0.0,
                phase: 0.0,
            },
            mouth_open: 0.0,
            spinner_alpha: 0.0,
            spinner_phase: 0.0,
            shadow_alpha: 1.0,
            shadow_scale: 1.0,
            fx: FxPose {
                zzz: 0.0,
                hearts: 0.0,
                stars: 0.0,
                impact_l: 0.0,
                impact_r: 0.0,
                purr: 0.0,
                meow: 0.0,
                loud: 1.0,
                boil: 0.0,
                phase: 0.0,
            },
            cheek: 0.0,
            nose_wiggle: 0.0,
            ear_tip: 0.0,
        }
    }

    pub fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        let mut out = *a;
        let sa = a.channels();
        let sb = b.channels();
        let mut dst = [0.0f32; N_CHANNELS];
        for i in 0..N_CHANNELS {
            if IS_ANGLE_CH[i] {
                dst[i] = sa[i] + wrap_angle(sb[i] - sa[i]) * t;
            } else {
                dst[i] = mix(sa[i], sb[i], t);
            }
        }
        out.set_channels(&dst);
        out
    }

    pub fn mirror_lr(mut self) -> Self {
        core::mem::swap(&mut self.ear_l, &mut self.ear_r);
        core::mem::swap(&mut self.leg_fl, &mut self.leg_fr);
        core::mem::swap(&mut self.leg_bl, &mut self.leg_br);
        core::mem::swap(&mut self.fx.impact_l, &mut self.fx.impact_r);

        self.root.x = -self.root.x;
        self.root.yaw = -self.root.yaw;
        self.root.roll = -self.root.roll;
        self.pelvis.x = -self.pelvis.x;
        self.pelvis.roll = -self.pelvis.roll;
        self.chest.x = -self.chest.x;
        self.chest.roll = -self.chest.roll;
        self.head.x = -self.head.x;
        self.head.yaw = -self.head.yaw;
        self.head.roll = -self.head.roll;
        self.leg_fl.x = -self.leg_fl.x;
        self.leg_fr.x = -self.leg_fr.x;
        self.leg_bl.x = -self.leg_bl.x;
        self.leg_br.x = -self.leg_br.x;
        self.tail.side = -self.tail.side;
        self.tail.curl_side = -self.tail.curl_side;
        self.eyes.look_x = -self.eyes.look_x;
        self
    }

    #[inline]
    pub fn leg(&self, idx: usize) -> &LegPose {
        match idx {
            0 => &self.leg_fl,
            1 => &self.leg_fr,
            2 => &self.leg_bl,
            _ => &self.leg_br,
        }
    }

    #[inline]
    pub fn leg_mut(&mut self, idx: usize) -> &mut LegPose {
        match idx {
            0 => &mut self.leg_fl,
            1 => &mut self.leg_fr,
            2 => &mut self.leg_bl,
            _ => &mut self.leg_br,
        }
    }

    pub fn channels(&self) -> [f32; N_CHANNELS] {
        [
            self.root.x,
            self.root.y,
            self.root.z,
            self.root.yaw,
            self.root.pitch,
            self.root.roll,
            self.root.pivot_y,
            self.root.squash,
            self.pelvis.x,
            self.pelvis.y,
            self.pelvis.z,
            self.pelvis.roll,
            self.chest.x,
            self.chest.y,
            self.chest.z,
            self.chest.roll,
            self.head.x,
            self.head.y,
            self.head.z,
            self.head.yaw,
            self.head.pitch,
            self.head.roll,
            self.ear_l.pitch,
            self.ear_l.splay,
            self.ear_r.pitch,
            self.ear_r.splay,
            self.leg_fl.x,
            self.leg_fl.y,
            self.leg_fl.z,
            self.leg_fl.curl,
            self.leg_fr.x,
            self.leg_fr.y,
            self.leg_fr.z,
            self.leg_fr.curl,
            self.leg_bl.x,
            self.leg_bl.y,
            self.leg_bl.z,
            self.leg_bl.curl,
            self.leg_br.x,
            self.leg_br.y,
            self.leg_br.z,
            self.leg_br.curl,
            self.tail.lift,
            self.tail.side,
            self.tail.curl_up,
            self.tail.curl_side,
            self.tail.wave,
            self.tail.phase,
            self.tail.ground,
            self.eyes.open,
            self.eyes.look_x,
            self.eyes.look_y,
            self.eyes.happy,
            self.eyes.dizzy,
            self.mouth_open,
            self.shadow_alpha,
            self.shadow_scale,
            self.fx.zzz,
            self.fx.hearts,
            self.fx.stars,
            self.fx.impact_l,
            self.fx.impact_r,
            self.fx.purr,
            self.fx.meow,
            self.fx.loud,
            self.fx.boil,
            self.cheek,
            self.nose_wiggle,
            self.ear_tip,
        ]
    }

    pub fn set_channels(&mut self, c: &[f32; N_CHANNELS]) {
        self.root.x = c[0];
        self.root.y = c[1];
        self.root.z = c[2];
        self.root.yaw = c[3];
        self.root.pitch = c[4];
        self.root.roll = c[5];
        self.root.pivot_y = c[6];
        self.root.squash = c[7];
        self.pelvis.x = c[8];
        self.pelvis.y = c[9];
        self.pelvis.z = c[10];
        self.pelvis.roll = c[11];
        self.chest.x = c[12];
        self.chest.y = c[13];
        self.chest.z = c[14];
        self.chest.roll = c[15];
        self.head.x = c[16];
        self.head.y = c[17];
        self.head.z = c[18];
        self.head.yaw = c[19];
        self.head.pitch = c[20];
        self.head.roll = c[21];
        self.ear_l.pitch = c[22];
        self.ear_l.splay = c[23];
        self.ear_r.pitch = c[24];
        self.ear_r.splay = c[25];
        self.leg_fl.x = c[26];
        self.leg_fl.y = c[27];
        self.leg_fl.z = c[28];
        self.leg_fl.curl = c[29];
        self.leg_fr.x = c[30];
        self.leg_fr.y = c[31];
        self.leg_fr.z = c[32];
        self.leg_fr.curl = c[33];
        self.leg_bl.x = c[34];
        self.leg_bl.y = c[35];
        self.leg_bl.z = c[36];
        self.leg_bl.curl = c[37];
        self.leg_br.x = c[38];
        self.leg_br.y = c[39];
        self.leg_br.z = c[40];
        self.leg_br.curl = c[41];
        self.tail.lift = c[42];
        self.tail.side = c[43];
        self.tail.curl_up = c[44];
        self.tail.curl_side = c[45];
        self.tail.wave = c[46];
        self.tail.phase = c[47];
        self.tail.ground = c[48];
        self.eyes.open = c[49];
        self.eyes.look_x = c[50];
        self.eyes.look_y = c[51];
        self.eyes.happy = c[52];
        self.eyes.dizzy = c[53];
        self.mouth_open = c[54];
        self.shadow_alpha = c[55];
        self.shadow_scale = c[56];
        self.fx.zzz = c[57];
        self.fx.hearts = c[58];
        self.fx.stars = c[59];
        self.fx.impact_l = c[60];
        self.fx.impact_r = c[61];
        self.fx.purr = c[62];
        self.fx.meow = c[63];
        self.fx.loud = c[64];
        self.fx.boil = c[65];
        self.cheek = c[66];
        self.nose_wiggle = c[67];
        self.ear_tip = c[68];
    }
}

pub const N_CHANNELS: usize = 69;
pub const CH_ROOT_YAW: usize = 3;
pub const CH_TAIL_START: usize = 42;
pub const CH_TAIL_END: usize = 49;

/// Angle channels that wrap around [-PI, PI] during transition blending.
pub const IS_ANGLE_CH: [bool; N_CHANNELS] = {
    let mut a = [false; N_CHANNELS];
    a[3] = true; // root.yaw
    a[4] = true; // root.pitch
    a[5] = true; // root.roll
    a[19] = true; // head.yaw
    a[47] = true; // tail.phase
    a
};
