use crate::math::{
    clamp, mix, project, qbez, rot_axis, smoothstep, wrap_angle, Vec3, COS_E, DEG, SIN_E,
};
use crate::pose::{srgb_rgba, AnimalKind, CoatId, EarPose, PetAppearance, Pose, RootPose, SpeciesId};

pub const MAX_ELLIPSOIDS: usize = 224;
pub const MAX_DECALS: usize = 320;

pub const PART_BODY: u32 = 0;
pub const PART_LEG_FL: u32 = 1;
pub const PART_LEG_BL: u32 = 3;
pub const PART_LEG_FR: u32 = 2;
pub const PART_LEG_BR: u32 = 4;
pub const PART_TAIL: u32 = 5;
pub const PART_SKULL: u32 = 6;
pub const PART_EAR_L: u32 = 7;
pub const PART_EAR_R: u32 = 8;
pub const PART_PROP_A: u32 = 9;
pub const PART_PROP_B: u32 = 10;
pub const PART_EXTRA: u32 = 11;
pub const FLAG_ACCENT_MASK: u32 = 1 << 8;  // Snout tan/mask, belly, or accent prop
pub const FLAG_TAN_SOCK: u32 = 1 << 9;     // Dachshund/Fox sock with separation collar
pub const FLAG_NOSE_PART: u32 = 1 << 10;   // 3D nose volume
pub const FLAG_MARK_COLOR: u32 = 1 << 11;  // Secondary coat/mane/patch/band color
pub const FLAG_EAR_COLOR: u32 = 1 << 12;   // Inner/dark ear color override
pub const FLAG_TONGUE_COLOR: u32 = 1 << 13; // Leaf / tongue prop override

#[inline]
pub(crate) fn pack_rim(rim_type: u32, next_idx: Option<usize>) -> u32 {
    let nxt = next_idx.map_or(0u32, |i| ((i + 1) as u32).min(255));
    (rim_type & 0xF) | (nxt << 8)
}

#[derive(Copy, Clone, Debug)]
pub struct LegSolved {
    pub hip: Vec3,
    pub knee: Vec3,
    pub paw: Vec3,
    pub foot: Vec3,
    pub toe: Vec3,
    pub dir: Vec3,
    pub front: bool,
}

#[derive(Copy, Clone, Debug)]
pub struct SolvedRig {
    pub pelvis: Vec3,
    pub chest: Vec3,
    pub head: Vec3,
    pub mid: Vec3,
    pub neck_ctl: Vec3,
    pub up: f32,
    pub sl: f32,
    pub back_dir: Vec3,
    pub ear_l_base: Vec3,
    pub ear_r_base: Vec3,
    pub ear_l_tip: Vec3,
    pub ear_r_tip: Vec3,
    pub head_axes: [Vec3; 3],
    pub legs: [LegSolved; 4],
    pub tail: [Vec3; 13],
    pub tail_n: usize,
    pub tail_r0: f32,
    pub tail_r1: f32,
}

pub(crate) struct RootFrame {
    x: f32,
    y: f32,
    z: f32,
    sq: f32,
    kx: f32,
    pivot_y: f32,
    lift: f32,
    cy: f32,
    sy: f32,
    cp: f32,
    sp: f32,
    cr: f32,
    sr: f32,
}

impl RootFrame {
    fn new(r: &RootPose) -> Self {
        let sq = clamp(r.squash, 0.4, 2.0);
        Self {
            x: r.x,
            y: r.y,
            z: r.z,
            sq,
            kx: 1.0 / sq.sqrt(),
            pivot_y: r.pivot_y,
            lift: 0.0,
            cy: r.yaw.cos(),
            sy: r.yaw.sin(),
            cp: r.pitch.cos(),
            sp: r.pitch.sin(),
            cr: r.roll.cos(),
            sr: r.roll.sin(),
        }
    }

    #[inline]
    fn rot(&self, p: Vec3) -> Vec3 {
        let x1 = p.x * self.cr - p.y * self.sr;
        let y1 = p.x * self.sr + p.y * self.cr;
        let y2 = y1 * self.cp - p.z * self.sp;
        let z2 = y1 * self.sp + p.z * self.cp;
        Vec3::new(
            x1 * self.cy + z2 * self.sy,
            y2,
            -x1 * self.sy + z2 * self.cy,
        )
    }

    #[inline]
    pub(crate) fn dir(&self, p: Vec3) -> Vec3 {
        self.rot(p)
    }

    #[inline]
    pub(crate) fn vec(&self, p: Vec3) -> Vec3 {
        self.rot(Vec3::new(p.x * self.kx, p.y * self.sq, p.z * self.kx))
    }

    #[inline]
    pub(crate) fn pt(&self, p: Vec3) -> Vec3 {
        let t = self.rot(Vec3::new(
            p.x * self.kx,
            p.y * self.sq - self.pivot_y,
            p.z * self.kx,
        ));
        Vec3::new(
            t.x + self.x,
            t.y + self.pivot_y + self.y + self.lift,
            t.z + self.z,
        )
    }
}

#[derive(Copy, Clone, Debug)]
pub struct AnimalDims {
    pub head_scale: f32,
    pub head_pull: f32,
    pub skull: [f32; 3],
    pub thigh: f32,
    pub shin: f32,
    pub upper: f32,
    pub fore: f32,
    pub tail_n: usize,
    pub tail_len: f32,
    pub tail_r0: f32,
    pub tail_r1: f32,
    pub outline: f32,
    pub eye_az: f32,
    pub eye_el: f32,
    pub eye_r: f32,
    pub eye_w: f32,
    pub spin_el: f32,
    pub spin_r: f32,
    pub ear_melt: f32,
    pub body_pelvis: [f32; 2],
    pub body_mid: [f32; 2],
    pub body_chest: [f32; 2],
    pub body_neck: [f32; 2],
    pub body_front: [f32; 2],
    pub body_back0: [f32; 2],
    pub body_back1: [f32; 2],
    pub paw_r: f32,
    pub foot_r: [f32; 3],
}

pub fn animal_dims(kind: AnimalKind) -> AnimalDims {
    let base = AnimalDims {
        head_scale: 0.8,
        head_pull: 0.85,
        skull: [26.0, 20.0, 21.5],
        thigh: 11.5,
        shin: 11.0,
        upper: 10.5,
        fore: 10.5,
        tail_n: 12,
        tail_len: 52.0,
        tail_r0: 4.5,
        tail_r1: 1.7,
        outline: 3.1,
        eye_az: 0.485,
        eye_el: 0.12,
        eye_r: 5.6,
        eye_w: 1.5,
        spin_el: 0.99,
        spin_r: 7.4,
        ear_melt: 2.0,
        body_pelvis: [14.8, 19.0],
        body_mid: [14.4, 19.0],
        body_chest: [14.6, 16.4],
        body_neck: [10.6, 12.6],
        body_front: [7.4, 6.4],
        body_back0: [8.6, 12.0],
        body_back1: [7.2, 9.5],
        paw_r: 5.1,
        foot_r: [4.5, 7.0, 5.2],
    };
    match kind {
        AnimalKind::Cat => base,
        AnimalKind::Dog => AnimalDims {
            head_scale: 0.88,
            skull: [25.2, 21.3, 21.0],
            body_pelvis: [14.2, 18.4],
            body_mid: [13.6, 18.4],
            body_chest: [15.6, 17.4],
            body_neck: [11.6, 13.4],
            tail_len: 36.0,
            tail_r0: 5.3,
            tail_r1: 3.3,
            eye_az: 0.44,
            eye_el: 0.24,
            eye_r: 5.3,
            spin_el: 1.14,
            spin_r: 7.0,
            ear_melt: 3.0,
            ..base
        },
        AnimalKind::Pug => AnimalDims {
            head_scale: 0.95,
            skull: [27.0, 20.8, 19.6],
            body_pelvis: [14.0, 19.0],
            body_mid: [14.8, 19.4],
            body_chest: [17.0, 18.8],
            body_neck: [13.6, 15.4],
            tail_len: 45.0,
            tail_r0: 5.5,
            tail_r1: 5.0,
            eye_az: 0.56,
            eye_el: 0.19,
            eye_r: 6.2,
            spin_el: 1.12,
            spin_r: 7.0,
            ear_melt: 3.0,
            ..base
        },
        AnimalKind::Dachshund => AnimalDims {
            head_scale: 0.8,
            skull: [22.2, 19.4, 21.6],
            body_pelvis: [12.0, 16.4],
            body_mid: [11.6, 16.4],
            body_chest: [13.4, 15.6],
            body_neck: [10.0, 12.0],
            tail_len: 40.0,
            tail_r0: 4.2,
            tail_r1: 1.9,
            eye_az: 0.44,
            eye_el: 0.26,
            eye_r: 4.9,
            spin_el: 1.14,
            spin_r: 6.6,
            ear_melt: 3.0,
            ..base
        },
        AnimalKind::Hamster => AnimalDims {
            head_scale: 0.92,
            head_pull: 1.0,
            skull: [24.5, 20.5, 21.0],
            thigh: 9.0,
            shin: 8.5,
            upper: 10.0,
            fore: 10.0,
            tail_n: 12,
            tail_len: 11.5,
            tail_r0: 3.0,
            tail_r1: 2.6,
            eye_az: 0.45,
            eye_el: 0.16,
            eye_r: 5.7,
            spin_el: 0.92,
            spin_r: 6.6,
            ear_melt: 3.0,
            body_pelvis: [20.0, 20.5],
            body_mid: [19.0, 19.0],
            body_chest: [16.5, 17.0],
            body_neck: [16.0, 17.5],
            body_front: [6.4, 5.4],
            body_back0: [8.0, 10.0],
            body_back1: [6.6, 8.0],
            paw_r: 4.5,
            foot_r: [4.2, 6.4, 4.8],
            ..base
        },
        AnimalKind::Rabbit => AnimalDims {
            head_scale: 0.84,
            head_pull: 1.0,
            skull: [22.5, 20.5, 21.5],
            thigh: 11.0,
            shin: 10.0,
            upper: 10.5,
            fore: 10.5,
            tail_n: 12,
            tail_len: 13.0,
            tail_r0: 5.6,
            tail_r1: 6.0,
            eye_az: 0.52,
            eye_el: 0.12,
            eye_r: 5.5,
            spin_el: 0.86,
            spin_r: 6.4,
            ear_melt: 3.0,
            body_pelvis: [18.5, 19.5],
            body_mid: [19.5, 18.0],
            body_chest: [13.8, 14.5],
            body_neck: [11.5, 13.0],
            body_front: [6.6, 5.4],
            body_back0: [10.5, 13.0],
            body_back1: [8.5, 10.5],
            paw_r: 4.6,
            foot_r: [4.3, 6.8, 4.9],
            ..base
        },
        _ => base,
    }
}

pub fn adjust_pose(kind: AnimalKind, mut p: Pose) -> Pose {
    match kind {
        AnimalKind::Dachshund => {
            let s = smoothstep(0.0, 1.0, clamp((p.pelvis.y - 12.0) / 10.0, 0.0, 1.0));
            p.pelvis.y -= 10.0 * s;
            p.pelvis.z -= 8.0 * s;
            p.chest.y -= 10.0 * s;
            p.chest.z += 8.0 * s;
            p.head.y -= 10.0 * s;
            p.head.z += 8.0 * s;
        }
        AnimalKind::Cat | AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Tiger | AnimalKind::Lion | AnimalKind::Wolf | AnimalKind::Fox | AnimalKind::RedPanda | AnimalKind::Panda | AnimalKind::Capybara => {}
        AnimalKind::Hamster | AnimalKind::Mouse => {
            let t = p.chest.y - p.pelvis.y;
            let n = p.head.x - p.chest.x;
            let y = p.head.y - p.chest.y;
            let s = p.head.z - p.chest.z;
            p.pelvis.y = 11.5 + 0.36 * p.pelvis.y;
            p.chest.y = p.pelvis.y - 1.0 + 0.62 * t;
            p.pelvis.z *= 0.55;
            p.chest.z *= 0.55;
            p.head.x = p.chest.x + 0.75 * n;
            p.head.y = p.chest.y + 0.62 * y;
            p.head.z = p.chest.z + 0.6 * s + 4.0;
            let v = smoothstep(0.0, 34.0, p.leg_fl.y.min(p.leg_fr.y))
                * smoothstep(28.0, 38.0, p.leg_fl.z.min(p.leg_fr.z));
            p.chest.y += 11.0 * v;
            p.chest.z += 4.0 * v;
            p.head.y += 11.0 * v;
            p.head.z += 3.0 * v;
            if p.leg_bl.y > 0.0 {
                p.leg_bl.y *= 0.5;
            }
            if p.leg_br.y > 0.0 {
                p.leg_br.y *= 0.5;
            }
            let r = p.eyes.open;
            p.eyes.open = if r < 0.42 {
                0.1 * r
            } else {
                mix(0.042, r.max(0.6), smoothstep(0.42, 0.5, r))
            };
            p.cheek = clamp(
                p.tail.wave.max(p.spinner_alpha * (0.72 + 0.28 * p.spinner_phase.sin())),
                0.0,
                1.0,
            );
            p.nose_wiggle = p.tail.phase.sin();
            p.tail.lift = mix(180.0, mix(-40.0, 35.0, smoothstep(4.0, 16.0, t)), clamp(p.tail.ground, 0.0, 1.0)) * DEG;
            p.tail.curl_up = 0.6;
            p.tail.side = 0.4 * clamp(p.tail.side, -0.6, 0.6);
            p.tail.curl_side = 0.0;
            p.tail.wave = 0.0;
            p.tail.phase = 0.0;
        }
        AnimalKind::Rabbit => {
            let g = p.chest.y - p.pelvis.y;
            let q = p.head.x - p.chest.x;
            let v = p.head.y - p.chest.y;
            let r = p.head.z - p.chest.z;
            p.pelvis.y = 3.5 + 0.74 * p.pelvis.y;
            p.chest.y = p.pelvis.y - 2.0 + 0.86 * g;
            p.pelvis.z *= 0.72;
            p.chest.z *= 0.74;
            p.head.x = p.chest.x + 0.85 * q;
            p.head.y = p.chest.y + 0.76 * v;
            p.head.z = p.chest.z + 0.66 * r + 2.5;
            let l = smoothstep(8.0, 34.0, p.leg_fl.y.min(p.leg_fr.y))
                * smoothstep(28.0, 38.0, p.leg_fl.z.min(p.leg_fr.z));
            p.chest.y += 7.0 * l;
            p.chest.z += 5.0 * l;
            p.head.y += 7.0 * l;
            p.head.z += 4.0 * l;
            let o = p.eyes.open;
            p.eyes.open = if o < 0.42 {
                0.1 * o
            } else {
                mix(0.042, o.max(0.6), smoothstep(0.42, 0.5, o))
            };
            p.ear_tip = clamp(p.tail.wave, -1.6, 2.2);
            p.nose_wiggle = p.tail.phase.sin();
            let ea = clamp(
                (p.chest.y - p.pelvis.y).atan2((p.chest.x - p.pelvis.x).hypot(p.chest.z - p.pelvis.z).max(4.0)),
                -0.6,
                0.5,
            ) * (1.0 - smoothstep(8.0, 18.0, g));
            p.tail.lift = mix(180.0, mix(-42.0 - 22.0 * ea, 12.0, smoothstep(8.0, 18.0, g)), clamp(p.tail.ground, 0.0, 1.0)) * DEG;
            p.tail.curl_up = 0.0;
            p.tail.side = 0.0;
            p.tail.curl_side = 0.0;
            p.tail.wave = 0.0;
            p.tail.phase = 0.0;
            p.tail.ground = 0.0;
        }
        _ => {}
    }
    if matches!(kind, AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund | AnimalKind::Wolf | AnimalKind::Fox) {
        let lift = clamp((p.tail.lift - 0.2) / 0.5, 0.0, 1.0);
        let sickle = if matches!(kind, AnimalKind::Dog | AnimalKind::Wolf) { 0.45 } else { 0.0 };
        p.tail.curl_up += sickle * lift;
    }
    p
}

#[inline]
fn solve_ik_2bone(o: Vec3, q: Vec3, mut l1: f32, mut l2: f32, pole: Vec3) -> (Vec3, Vec3) {
    let mut g = q.sub(o);
    let mut x = g.len();
    let max_reach = (l1 + l2) * 0.985;
    let mut e = q;
    if x > max_reach {
        let r = (x / max_reach).min(1.7);
        l1 *= r;
        l2 *= r;
        if x > max_reach * 1.7 {
            e = o.add_scaled(g, max_reach * 1.7 / x);
            g = e.sub(o);
            x = max_reach * 1.7;
        }
    }
    let a = g.nrm(Vec3::new(0.0, -1.0, 0.0));
    let c = x.max((l1 - l2).abs() + 0.5);
    let mut h = pole.add_scaled(a, -pole.dot(a));
    if h.len() < 0.05 {
        h = Vec3::new(0.0, 1.0, 0.0).add_scaled(a, -a.y);
    }
    let h = h.nrm(Vec3::new(0.0, 1.0, 0.0));
    let p = clamp((l1 * l1 - l2 * l2 + c * c) / (2.0 * c), -l1, l1);
    let t = (l1 * l1 - p * p).max(0.0).sqrt();
    (o.add_scaled(a, p).add_scaled(h, t), e)
}

#[inline]
fn cat_ear_sample(side: f32, ear: EarPose, y: f32) -> (f32, f32, f32, f32, f32, f32, f32) {
    let a = |v: f32, q: f32, p: f32| q * (1.0 - (1.0 - (v / 34.0).min(1.0)).powf(p)).powf(0.86);
    let o_w = 1.0 + a(y, 10.4, 1.9);
    let i_w = 1.0 + a(y, 12.5, 1.6);
    let th = 1.0 + a(y, 9.5, 1.5);
    let k = smoothstep(-34.0, -10.0, -y);
    let gx = 15.5 + (o_w - i_w) * 0.5;
    let gy = 41.0 - y;
    let gz = -2.5 + 0.06 * y;
    let (ex, ey, ez) = (15.0f32, 13.0f32, -2.0f32);
    let h = -ear.pitch * k;
    let p = -ear.splay * k;
    let (ch, sh) = (h.cos(), h.sin());
    let (cp, sp) = (p.cos(), p.sin());
    let tx0 = gx - ex;
    let ty0 = gy - ey;
    let tz0 = gz - ez;
    let ty1 = ty0 * ch - tz0 * sh;
    let tz1 = ty0 * sh + tz0 * ch;
    let tx2 = tx0 * cp - ty1 * sp;
    let ty2 = tx0 * sp + ty1 * cp;
    (
        side * (ex + tx2),
        ey + ty2,
        ez + tz1,
        0.5 * (o_w + i_w),
        th,
        h,
        side * p,
    )
}

pub fn solve_skeleton(kind: AnimalKind, pose_in: &Pose) -> (Pose, SolvedRig) {
    solve_skeleton_dims(kind, animal_dims(kind), pose_in)
}

pub(crate) fn solve_skeleton_dims(kind: AnimalKind, dims: AnimalDims, pose_in: &Pose) -> (Pose, SolvedRig) {
    let q = adjust_pose(kind, *pose_in);
    let mut frame = RootFrame::new(&q.root);

    let f = Vec3::new(q.pelvis.x, q.pelvis.y, q.pelvis.z);
    let j = Vec3::new(q.chest.x, q.chest.y, q.chest.z);
    let g = j.sub(f);
    let x_dir = g.nrm(Vec3::new(0.0, 0.0, 1.0));
    let sl = g.len();
    let up = smoothstep(0.05, 0.85, x_dir.y);
    let a = Vec3::new(g.x, 0.0, g.z.max(-6.0) + 9.0 + 6.0 * up).nrm(Vec3::new(0.0, 0.0, 1.0));
    let c = Vec3::new(a.z, 0.0, -a.x);

    let hip_pt = |base: Vec3, side: f32, off_x: f32, off_y: f32, off_z: f32, roll: f32| {
        let cr = roll.cos();
        let sr = roll.sin();
        let cx = side * off_x;
        let cy = -off_y;
        let dx = cx * cr - cy * sr;
        let dy = cx * sr + cy * cr;
        Vec3::new(base.x, base.y + dy, base.z)
            .add_scaled(c, dx)
            .add_scaled(a, off_z)
    };

    let mut p_dir = Vec3::new(-a.x * up, 1.0 - up, -a.z * up);
    p_dir = p_dir.add_scaled(x_dir, -p_dir.dot(x_dir)).nrm(Vec3::new(0.0, 1.0, 0.0));
    let mid_off = clamp(1.5 + (28.0 - sl) * 0.35, -2.0, 7.0);
    let r_mid = f.lerp(j, 0.5).add_scaled(p_dir, mid_off);

    let lift = 8.0 - (frame.pt(f).y - q.root.y).min(frame.pt(j).y - q.root.y);
    frame.lift = lift.max(0.0);

    let hw = &q.head;
    let (cy, sy) = (hw.yaw.cos(), hw.yaw.sin());
    let (cp, sp) = (hw.pitch.cos(), hw.pitch.sin());
    let (cr, sr) = (hw.roll.cos(), hw.roll.sin());
    let head_rot = |lx: f32, ly: f32, lz: f32| {
        let x1 = lx * cr - ly * sr;
        let y1 = lx * sr + ly * cr;
        let y2 = y1 * cp - lz * sp;
        let z2 = y1 * sp + lz * cp;
        Vec3::new(x1 * cy + z2 * sy, y2, -x1 * sy + z2 * cy)
    };
    let hs = dims.head_scale;
    let hx = frame.vec(head_rot(hs, 0.0, 0.0));
    let hy = frame.vec(head_rot(0.0, hs, 0.0));
    let hz = frame.vec(head_rot(0.0, 0.0, hs));
    let mut head_pos = frame.pt(j.lerp(Vec3::new(hw.x, hw.y, hw.z), dims.head_pull));
    let skull_clear = (hx.y * dims.skull[0])
        .hypot(hy.y * dims.skull[1])
        .hypot(hz.y * dims.skull[2]);
    head_pos.y += (skull_clear - (head_pos.y - q.root.y)).max(0.0);

    let mut legs = [LegSolved {
        hip: Vec3::default(),
        knee: Vec3::default(),
        paw: Vec3::default(),
        foot: Vec3::default(),
        toe: Vec3::default(),
        dir: Vec3::default(),
        front: true,
    }; 4];

    for (idx, (side, front)) in [(1.0f32, true), (-1.0, true), (1.0, false), (-1.0, false)]
        .into_iter()
        .enumerate()
    {
        let lp = q.leg(idx);
        let hip_local = if front {
            hip_pt(j, side, 8.6, 5.0 + up, 1.0 + 9.5 * up, q.chest.roll)
        } else {
            hip_pt(f, side, 9.2 + 2.0 * up, 5.0 - 4.0 * up, 2.5 * up, q.pelvis.roll)
        };
        let jq = smoothstep(4.0, 16.0, lp.y);
        let curl = clamp(lp.curl, 0.0, 1.0);
        let cv = Vec3::new(0.1 * side, 0.0, 1.0).add_scaled(a, 0.6).nrm(Vec3::new(0.0, 0.0, 1.0));
        let paw_target = Vec3::new(lp.x, lp.y + 4.6, lp.z);
        let uv = paw_target.sub(hip_local).nrm(Vec3::new(0.0, -1.0, 0.0));
        let dv = uv.cross(c);
        let gv = if front { -1.0 } else { 1.0 };
        let pole = dv
            .scale(gv)
            .add_scaled(
                if front { Vec3::new(0.0, 1.0, 0.0) } else { a },
                0.7 * gv * uv.dot(c).powi(2),
            )
            .add_scaled(c, 0.28 * side);
        let (knee, paw) = if front {
            solve_ik_2bone(hip_local, paw_target, dims.upper, dims.fore, pole)
        } else {
            solve_ik_2bone(hip_local, paw_target, dims.thigh, dims.shin, pole)
        };
        let lv = paw
            .sub(knee)
            .nrm(Vec3::new(0.0, -1.0, 0.0))
            .add_scaled(a, if front { 0.9 } else { 0.0 })
            .nrm(cv);
        let fv = cv
            .lerp(lv, jq * 0.85)
            .nrm(cv)
            .lerp(Vec3::new(0.0, -1.0, -0.25), curl * 0.8)
            .nrm(cv);
        let mut foot = paw.add_scaled(fv, 1.8);
        foot.y -= 0.2;
        let toe = paw.add_scaled(fv, dims.foot_r[1]);
        legs[idx] = LegSolved {
            hip: frame.pt(hip_local),
            knee: frame.pt(knee),
            paw: frame.pt(paw),
            foot: frame.pt(foot),
            toe: frame.pt(toe),
            dir: fv,
            front,
        };
    }

    // Tail spline
    let tail_n = dims.tail_n.min(12);
    let seg_len = dims.tail_len / tail_n as f32;
    let t_lift = q.tail.lift;
    let mut ma = Vec3::new(-a.x * t_lift.cos(), t_lift.sin(), -a.z * t_lift.cos());
    let mut xa = Vec3::new(a.x * t_lift.sin(), t_lift.cos(), a.z * t_lift.sin());
    ma = rot_axis(ma, Vec3::new(0.0, 1.0, 0.0), -q.tail.side);
    xa = rot_axis(xa, Vec3::new(0.0, 1.0, 0.0), -q.tail.side);
    let tail_base = f
        .add_scaled(x_dir, -9.0 - up)
        .add_scaled(a, -3.0 - 7.0 * up)
        .add_scaled(p_dir, 3.0 * (1.0 - up));
    ma = frame.dir(ma);
    xa = frame.dir(xa);

    let mut tail = [Vec3::default(); 13];
    tail[0] = frame.pt(tail_base);
    let tail_r = |i: f32| mix(dims.tail_r0, dims.tail_r1, (i / tail_n as f32).powf(0.9));
    let ground_w = clamp(q.tail.ground, 0.0, 1.0);
    if ground_w > 0.0 {
        tail[0].y = tail[0].y.max(mix(tail[0].y, q.root.y + tail_r(0.0), ground_w));
    }

    let flat0 = frame.dir(rot_axis(Vec3::new(-a.x, 0.0, -a.z), Vec3::new(0.0, 1.0, 0.0), -q.tail.side));
    let flat_len = flat0.x.hypot(flat0.z);
    let (mut dax, mut daz) = if flat_len > 0.05 {
        (flat0.x / flat_len, flat0.z / flat_len)
    } else {
        (0.0, 1.0)
    };
    let mut prev_wave = 0.0f32;
    for i in 1..=tail_n {
        let ca = xa.cross(ma);
        let sq = i as f32 / tail_n as f32;
        let wv = q.tail.wave * (q.tail.phase - 3.6 * sq).sin() * (0.15 + 0.85 * sq);
        let mq = q.tail.curl_side / tail_n as f32 + (wv - prev_wave);
        let jq = q.tail.curl_up / tail_n as f32;
        prev_wave = wv;

        let sv = ma.add_scaled(ca, -clamp(mq, -1.2, 1.2).tan()).nrm(ma);
        let cv = sv.scale(jq.cos()).add_scaled(xa, jq.sin());
        xa = xa
            .add_scaled(sv, -jq.sin() / jq.cos().max(0.2))
            .nrm(xa);
        ma = cv.nrm(sv);
        xa = xa.add_scaled(ma, -xa.dot(ma)).nrm(xa);

        let prev = tail[i - 1];
        let mut uv = prev.add_scaled(ma, seg_len);
        let dy_min = q.root.y + tail_r(i as f32);
        if ground_w > 0.0 && uv.y < dy_min {
            let gv = uv;
            let fv = xa;
            let kv = ((dy_min - uv.y) / seg_len).min(1.0);
            let lv = mix(uv.y, dy_min, ground_w);
            let f_dy = clamp(lv - prev.y, -seg_len, seg_len);
            let tv = (seg_len * seg_len - f_dy * f_dy).max(0.05).sqrt();
            let zv = (0.45 - (ma.x * dax + ma.z * daz)).max(0.0);
            let mut zx = ma.x + dax * zv;
            let mut zz = ma.z + daz * zv;
            let jv = zx.hypot(zz).max(1e-5);
            zx /= jv;
            zz /= jv;
            uv = Vec3::new(prev.x + zx * tv, lv, prev.z + zz * tv);
            ma = uv.sub(prev).nrm(ma);
            xa = xa.add_scaled(Vec3::new(0.0, 1.0, 0.0), 3.0 * kv * ground_w);
            xa = xa.add_scaled(ma, -xa.dot(ma)).nrm(Vec3::new(0.0, 1.0, 0.0));
            if ground_w < 1.0 {
                uv = gv.lerp(uv, ground_w);
                ma = uv.sub(prev).nrm(ma);
                xa = fv.lerp(xa, ground_w).nrm(fv);
                xa = xa.add_scaled(ma, -xa.dot(ma)).nrm(fv);
            }
        }
        let g_horiz = ma.x.hypot(ma.z);
        let fx = dax * (1.0 - g_horiz) + ma.x;
        let fz = daz * (1.0 - g_horiz) + ma.z;
        let fl = fx.hypot(fz).max(1.0);
        dax = fx / fl;
        daz = fz / fl;
        tail[i] = uv;
    }

    let pelvis_w = frame.pt(f);
    let chest_w = frame.pt(j);
    let neck_ctl = j.add_scaled(x_dir, 6.0);
    let back_dir = frame.dir(p_dir);

    let ear_geom = |side: f32, ear: EarPose| -> (Vec3, Vec3) {
        let base = head_pos
            .add_scaled(hx, side * 15.0)
            .add_scaled(hy, 13.0)
            .add_scaled(hz, -2.0);
        let tip = match kind {
            AnimalKind::Cat => {
                let (x, y, z, ..) = cat_ear_sample(side, ear, 0.0);
                head_pos.add_scaled(hx, x).add_scaled(hy, y).add_scaled(hz, z)
            }
            AnimalKind::Rabbit => {
                let mut ex = side * 8.5;
                let mut ey = 12.0;
                let mut ez = -3.0;
                let step = 35.0 / 7.0;
                for s in 0..7 {
                    let u = s as f32 / 7.0;
                    let w_ang = -(clamp(ear.pitch, -0.6, 2.4) * mix(0.8, 1.06, u) + (0.12 + q.ear_tip) * u * u);
                    let l_ang = -(0.2 + clamp(ear.splay, -0.7, 2.2) - 0.16 * u) * side;
                    ex += -l_ang.sin() * w_ang.cos() * step;
                    ey += l_ang.cos() * w_ang.cos() * step;
                    ez += w_ang.sin() * step;
                }
                head_pos.add_scaled(hx, ex).add_scaled(hy, ey).add_scaled(hz, ez)
            }
            _ => head_pos.add_scaled(hx, side * 18.0).add_scaled(hy, 12.0).add_scaled(hz, -3.0),
        };
        (base, tip)
    };
    let (ear_l_base, ear_l_tip) = ear_geom(1.0, q.ear_l);
    let (ear_r_base, ear_r_tip) = ear_geom(-1.0, q.ear_r);

    let solved = SolvedRig {
        pelvis: pelvis_w,
        chest: chest_w,
        head: head_pos,
        mid: frame.pt(r_mid),
        neck_ctl: frame.pt(neck_ctl),
        up,
        sl,
        back_dir,
        ear_l_base,
        ear_r_base,
        ear_l_tip,
        ear_r_tip,
        head_axes: [hx, hy, hz],
        legs,
        tail,
        tail_n,
        tail_r0: dims.tail_r0,
        tail_r1: dims.tail_r1,
    };

    (q, solved)
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuEllipsoid {
    pub cx: f32,
    pub cy: f32,
    pub depth: f32,
    pub bound_r2: f32,
    pub inv_xx: f32,
    pub inv_xy: f32,
    pub inv_yy: f32,
    pub rad_approx: f32,
    pub grad_x: f32,
    pub grad_y: f32,
    pub thick_sq: f32,
    pub part_id: u32,
    pub sh_cx: f32,
    pub sh_cy: f32,
    pub sh_xx: f32,
    pub sh_xy: f32,
    pub sh_yy: f32,
    pub sh_r: f32,
    pub world_y: f32,
    pub rim_mode: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuDecalSeg {
    pub p0: [f32; 2],
    pub p1: [f32; 2],
    pub r0: f32,
    pub r1: f32,
    pub depth: f32,
    pub flags: u32,
    pub col: [f32; 4],
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuUniforms {
    pub viewport_w: f32,
    pub viewport_h: f32,
    pub anchor_x: f32,
    pub anchor_y: f32,
    pub scale: f32,
    pub count: u32,
    pub animal_id: u32,
    pub coat_id: u32,
    pub outline_px: f32,
    pub ear_melt: f32,
    pub leg_melt: f32,
    pub shadow_alpha: f32,
    pub shadow_scale: f32,
    pub root_y: f32,
    pub root_z: f32,
    pub decal_count: u32,

    pub fur_col: [f32; 4],
    pub rim_col: [f32; 4],
    pub eye_col: [f32; 4],
    pub lid_col: [f32; 4],
    pub pupil_col: [f32; 4],
    pub accent_col: [f32; 4],
    pub ear_col: [f32; 4],
    pub nose_col: [f32; 4],
    pub mouth_col: [f32; 4],
    pub tongue_col: [f32; 4],
    pub spin_col0: [f32; 4],
    pub spin_col1: [f32; 4],

    // Head axes & skull for 3D surface eyes/mouth/spinner/stripes
    pub head_center: [f32; 4], // x, y, z, head_scale
    pub head_ax_x: [f32; 4],
    pub head_ax_y: [f32; 4],
    pub head_ax_z: [f32; 4],
    pub skull_r: [f32; 4], // rx, ry, rz, eye_az
    pub eye_params: [f32; 4], // eye_el, eye_r, eye_w, eye_open
    pub eye_state: [f32; 4],  // look_x, look_y, happy, dizzy
    pub eye_extra: [f32; 4],  // eye_phase, mouth_open, spin_alpha, spin_phase
    pub spin_geom: [f32; 4],  // spin_el, spin_r, has_pupil, has_stripe

    // FX
    pub fx_state: [f32; 4],   // zzz, hearts, stars, purr
    pub fx_meow: [f32; 4],    // meow, loud, boil, fx_phase
    pub fx_impact: [f32; 4],  // impact_l, impact_r, impact_dir, ripple_t
    pub fx_pts: [f32; 4],     // fl_foot_x, fl_foot_y, fr_foot_x, fr_foot_y
    pub fx_head_proj: [f32; 4], // hx_2d, hy_2d, earL_tip_x, earL_tip_y
    pub fx_ear_r_proj: [f32; 4], // earR_tip_x, earR_tip_y, nose_wiggle, cheek
    pub fx_ripple: [f32; 4],  // ripple_x, ripple_y, ripple_s, word_len

    // Projected spine & limb descriptors for procedural coat stripes / belly shading
    pub pelvis_proj: [f32; 4], // x, y, z, radius
    pub chest_proj: [f32; 4],  // x, y, z, radius
    pub nose_proj: [f32; 4],   // x, y, z, radius
    pub bbox: [f32; 4],        // min_x, min_y, max_x, max_y (pet-local unscaled)
    pub mark_col: [f32; 4],    // Secondary coat / stripe / shell band / patch color
    pub render_opts: [f32; 4], // [shading, species_id, 0, suppress_quad_face]
    pub speech_packed: [u32; 4], // [word0..3, word4..7, word_len, flags]
}

#[repr(C)]
#[derive(Clone)]
pub struct GpuFrame {
    pub uniforms: GpuUniforms,
    pub ellipsoids: [GpuEllipsoid; MAX_ELLIPSOIDS],
    pub decals: [GpuDecalSeg; MAX_DECALS],
}

impl Default for GpuFrame {
    fn default() -> Self {
        Self {
            uniforms: GpuUniforms::default(),
            ellipsoids: [GpuEllipsoid::default(); MAX_ELLIPSOIDS],
            decals: [GpuDecalSeg::default(); MAX_DECALS],
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_ellipsoid(
    out: &mut [GpuEllipsoid; MAX_ELLIPSOIDS],
    n: &mut usize,
    part: u32,
    rim_mode: u32,
    pos: Vec3,
    mut cxx: f32,
    mut cxy: f32,
    mut cyy: f32,
    mut cxz: f32,
    mut cyz: f32,
    mut czz: f32,
    floor_y: Option<f32>,
) {
    if *n >= MAX_ELLIPSOIDS {
        return;
    }
    if let Some(fy) = floor_y {
        let g = cyy.sqrt();
        let s = pos.y - fy;
        if s < g {
            let u = (s / g.max(1e-4)).max(0.3);
            let m = u.powf(-0.22);
            cxy *= u * m;
            cyz *= u * m;
            cyy *= u * u;
            cxx *= m * m;
            cxz *= m * m;
            czz *= m * m;
        }
    }

    let proj = project(pos);
    let a = cxx;
    let b = cxz * SIN_E - cxy * COS_E;
    let c = czz * SIN_E * SIN_E - 2.0 * cyz * SIN_E * COS_E + cyy * COS_E * COS_E;
    let t = cxz * COS_E + cxy * SIN_E;
    let r = czz * SIN_E * COS_E + cyz * (SIN_E * SIN_E - COS_E * COS_E) - cyy * SIN_E * COS_E;
    let i_zz = czz * COS_E * COS_E + 2.0 * cyz * SIN_E * COS_E + cyy * SIN_E * SIN_E;

    let det = (a * c - b * b).max(1e-6);
    let ixx = c / det;
    let ixy = -b / det;
    let iyy = a / det;
    let gx = ixx * t + ixy * r;
    let gy = ixy * t + iyy * r;
    let thick_sq = (i_zz - (gx * t + gy * r)).max(0.0);

    // Shadow ellipse
    const SH_L: f32 = 0.34;
    const SH_P: f32 = 0.13;
    const SH_EA: f32 = 34.0;
    let sb = (-pos.y.max(0.0) / SH_EA).exp();
    let qa = SH_L * sb;
    let qb = SH_P * sb;
    let si = SH_EA * (1.0 - sb);
    let sh_cx = pos.x + SH_L * si;
    let sh_cz = pos.z + SH_P * si;
    let sda = cxx + 2.0 * qa * cxy + qa * qa * cyy;
    let sn = cxz + qa * cyz + qb * cxy + qa * qb * cyy;
    let sy = czz + 2.0 * qb * cyz + qb * qb * cyy;
    let s_det = (sda * sy - sn * sn).max(1e-6);

    let eig_max = 0.5 * (a + c) + (0.5 * (a - c)).hypot(b);
    let r_approx = ((a + c) * 0.5).max(0.0).sqrt();

    out[*n] = GpuEllipsoid {
        cx: proj.x,
        cy: proj.y,
        depth: proj.depth,
        bound_r2: (eig_max.max(0.0).sqrt() + 10.0).powi(2),
        inv_xx: ixx,
        inv_xy: ixy,
        inv_yy: iyy,
        rad_approx: r_approx,
        grad_x: gx,
        grad_y: gy,
        thick_sq,
        part_id: part,
        sh_cx,
        sh_cy: sh_cz * SIN_E,
        sh_xx: sy / s_det,
        sh_xy: -sn / s_det,
        sh_yy: sda / s_det,
        sh_r: (0.5 * (sda + sy) + (0.5 * (sda - sy)).hypot(sn)).max(0.0).sqrt(),
        world_y: pos.y,
        rim_mode,
    };
    *n += 1;
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_oriented(
    out: &mut [GpuEllipsoid; MAX_ELLIPSOIDS],
    n: &mut usize,
    part: u32,
    rim_mode: u32,
    pos: Vec3,
    ax: Vec3,
    ay: Vec3,
    az: Vec3,
    rx: f32,
    ry: f32,
    rz: f32,
    floor_y: Option<f32>,
) {
    let rx2 = rx * rx;
    let ry2 = ry * ry;
    let rz2 = rz * rz;
    push_ellipsoid(
        out,
        n,
        part,
        rim_mode,
        pos,
        ax.x * ax.x * rx2 + ay.x * ay.x * ry2 + az.x * az.x * rz2,
        ax.x * ax.y * rx2 + ay.x * ay.y * ry2 + az.x * az.y * rz2,
        ay.y * ay.y * ry2 + ax.y * ax.y * rx2 + az.y * az.y * rz2,
        ax.x * ax.z * rx2 + ay.x * ay.z * ry2 + az.x * az.z * rz2,
        ax.y * ax.z * rx2 + ay.y * ay.z * ry2 + az.y * az.z * rz2,
        ax.z * ax.z * rx2 + ay.z * ay.z * ry2 + az.z * az.z * rz2,
        floor_y,
    );
}

#[inline]
pub(crate) fn link_chain(ell: &mut [GpuEllipsoid; MAX_ELLIPSOIDS], start: usize, end: usize, rim_type: u32) {
    if end <= start + 1 {
        return;
    }
    for i in start..(end - 1) {
        ell[i].rim_mode = pack_rim(rim_type, Some(i + 1));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_decal(
    decals: &mut [GpuDecalSeg; MAX_DECALS],
    cnt: &mut usize,
    p0: [f32; 2],
    p1: [f32; 2],
    r0: f32,
    r1: f32,
    depth: f32,
    flags: u32,
    col: [f32; 4],
) {
    if *cnt >= MAX_DECALS || col[3] <= 0.004 {
        return;
    }
    decals[*cnt] = GpuDecalSeg { p0, p1, r0, r1, depth, flags, col };
    *cnt += 1;
}

fn eval_dog_ear_chain(
    kind: AnimalKind,
    is_jack_russell: bool,
    side: f32,
    ear: EarPose,
    skull: [f32; 3],
    grav: Vec3,
    floor_lim: f32,
) -> Vec<(f32, f32, f32, f32, f32, f32, f32, f32)> {
    let (ex0, ey0, ez0, elen, eflare, thicks, wides) = if is_jack_russell {
        (17.6, 13.8, -1.5, 20.5, 0.28, [2.5, 3.1, 3.3, 2.3], [6.4, 7.8, 7.0, 3.6])
    } else {
        match kind {
            AnimalKind::Pug => (20.0, 14.6, -1.0, 14.0, 0.45, [2.4, 3.0, 3.2, 2.4], [6.0, 7.0, 6.6, 3.2]),
            AnimalKind::Dachshund => (17.0, 11.4, -4.0, 31.0, 0.12, [2.6, 3.4, 4.0, 3.0], [6.0, 7.6, 9.0, 6.0]),
            _ => (18.6, 12.6, -3.0, 27.5, 0.16, [2.6, 3.5, 4.1, 3.0], [6.6, 8.4, 9.0, 5.4]),
        }
    };
    let splay = 1.5 * ear.splay;
    let pitch = 1.1 * ear.pitch;
    let mut dx = grav.x + side * (splay + eflare);
    let mut dy = grav.y - 0.25;
    let mut dz = clamp(grav.z, -0.8, 0.4) - pitch;
    let dl = (dx * dx + dy * dy + dz * dz).sqrt().max(1e-4);
    dx /= dl;
    dy /= dl;
    dz /= dl;

    const M: usize = 20;
    let mut pts = [[0.0f32; 3]; M + 1];
    pts[0] = [side * ex0, ey0, ez0];
    let fl = floor_lim - 2.6;
    let mut nx = pts[0][0];
    let mut ny = pts[0][1];
    let mut nz = pts[0][2];
    for a in 1..=M {
        let o = smoothstep(0.0, 0.45, a as f32 / M as f32);
        let mut px = side * 0.5 * (1.0 - o) + dx * o;
        let mut py = -0.8 * (1.0 - o) + dy * o;
        let mut pz = dz * o;
        let k = nx * grav.x + ny * grav.y + nz * grav.z - fl;
        if k > -3.0 {
            let yv = smoothstep(-3.0, 0.0, k);
            let nq = (px * grav.x + py * grav.y + pz * grav.z).max(0.0) * yv;
            px += side * 0.35 * yv - nq * grav.x;
            py -= nq * grav.y;
            pz -= nq * grav.z;
        }
        let step = (elen / M as f32) / (px * px + py * py + pz * pz).sqrt().max(1e-4);
        nx += px * step;
        ny += py * step;
        nz += pz * step;
        let k2 = nx * grav.x + ny * grav.y + nz * grav.z - fl;
        if k2 > 0.0 {
            nx -= k2 * grav.x;
            ny -= k2 * grav.y;
            nz -= k2 * grav.z;
        }
        let sk = ((nx / (skull[0] + 1.6)).powi(2)
            + (ny / (skull[1] + 1.6)).powi(2)
            + (nz / (skull[2] + 1.6)).powi(2))
        .sqrt();
        if sk < 1.0 && sk > 1e-4 {
            nx /= sk;
            ny /= sk;
            nz /= sk;
        }
        pts[a] = [nx, ny, nz];
    }
    for _ in 0..14 {
        for a in 1..M {
            for k in 0..3 {
                pts[a][k] = (pts[a - 1][k] + 2.0 * pts[a][k] + pts[a + 1][k]) * 0.25;
            }
        }
    }
    let tq = 8usize;
    let mut out = Vec::with_capacity(tq);
    for s in 0..tq {
        let o = 1.0 - s as f32 / (tq - 1) as f32;
        let p = ((o * M as f32).floor() as usize).min(M - 1);
        let r = o * M as f32 - p as f32;
        let bv = pts[p];
        let kv = pts[p + 1];
        let vv = pts[p.saturating_sub(1)];
        let xw = pts[(p + 2).min(M)];
        let yv = xw[0] - vv[0];
        let nv = xw[1] - vv[1];
        let kq = xw[2] - vv[2];
        let hq = (yv * yv + nv * nv + kq * kq).sqrt().max(1e-4);
        let so = o * 3.0;
        let qi = (so.floor() as usize).min(2);
        let sf = smoothstep(0.0, 1.0, so - qi as f32);
        out.push((
            mix(bv[0], kv[0], r),
            mix(bv[1], kv[1], r),
            mix(bv[2], kv[2], r),
            mix(thicks[qi], thicks[qi + 1], sf),
            3.6,
            mix(wides[qi], wides[qi + 1], sf),
            clamp(-kq / hq, -0.96, 0.96).asin(),
            nv.atan2(yv),
        ));
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn pack_gpu_frame(
    frame: &mut GpuFrame,
    coat: CoatId,
    pose_raw: &Pose,
    scale: f32,
    vp_w: f32,
    vp_h: f32,
    anchor_x: f32,
    anchor_y: f32,
    ripple: Option<(f32, f32, f32, f32)>,
) {
    pack_gpu_frame_opts(frame, coat, pose_raw, scale, vp_w, vp_h, anchor_x, anchor_y, ripple, false);
}

#[allow(clippy::too_many_arguments)]
pub fn pack_gpu_frame_opts(
    frame: &mut GpuFrame,
    coat: CoatId,
    pose_raw: &Pose,
    scale: f32,
    vp_w: f32,
    vp_h: f32,
    anchor_x: f32,
    anchor_y: f32,
    ripple: Option<(f32, f32, f32, f32)>,
    debug_bones: bool,
) {
    pack_appearance_frame_opts(
        frame,
        coat.to_appearance(),
        pose_raw,
        scale,
        vp_w,
        vp_h,
        anchor_x,
        anchor_y,
        ripple,
        debug_bones,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn pack_appearance_frame_opts(
    frame: &mut GpuFrame,
    appearance: PetAppearance,
    pose_raw: &Pose,
    scale: f32,
    vp_w: f32,
    vp_h: f32,
    anchor_x: f32,
    anchor_y: f32,
    ripple: Option<(f32, f32, f32, f32)>,
    debug_bones: bool,
) {
    let species = appearance.species;
    let kind = species.animal();
    let dims = crate::species_rig::apply_species_dims(species, animal_dims(kind));
    let mut pose_adj = *pose_raw;
    match species {
        SpeciesId::Spitz => {
            // Spitz signature curled feather plume over the back + calm closed smile when not barking loudly
            pose_adj.tail.lift = (pose_adj.tail.lift + 0.65).max(0.75);
            pose_adj.tail.curl_up = 2.65;
            if pose_adj.fx.meow < 0.2 && pose_adj.mouth_open < 0.65 {
                pose_adj.mouth_open = 0.0;
            }
        }
        SpeciesId::Munchkin => {
            // Authentic short-legged lowrider stride & torso height
            let stand = smoothstep(14.0, 24.0, pose_adj.pelvis.y);
            pose_adj.pelvis.y -= 4.8 * stand;
            pose_adj.chest.y -= 4.4 * stand;
            pose_adj.head.y -= 3.6 * stand;
            for idx in 0..4 {
                let l = pose_adj.leg_mut(idx);
                let base_z = if idx < 2 { 16.0 } else { -16.0 };
                l.z = base_z + (l.z - base_z) * 0.68;
                l.y *= 0.70;
            }
            let trot = ((pose_adj.leg_fl.z - pose_adj.leg_fr.z).abs() / 16.0).min(1.0);
            pose_adj.pelvis.y += 1.2 * trot * stand;
        }
        SpeciesId::ScottishFold => {
            // Keep folded triangular flaps hinged cleanly rather than flipping upright
            pose_adj.ear_l.pitch *= 0.45;
            pose_adj.ear_r.pitch *= 0.45;
        }
        SpeciesId::GoldenRetriever => {
            if pose_adj.fx.zzz < 0.1 && pose_adj.eyes.open > 0.5 && pose_adj.mouth_open < 0.05 {
                pose_adj.mouth_open = 0.44;
            }
        }
        SpeciesId::JackRussell | SpeciesId::Pug | SpeciesId::Dachshund => {
            // Keep calm smiling closed muzzle unless barking/spinning loudly (no stray floating tongue droplet during Sit)
            if pose_adj.fx.meow < 0.2 && pose_adj.mouth_open < 0.65 {
                pose_adj.mouth_open = 0.0;
            }
        }
        _ => {}
    }
    let (q, mut solved) = solve_skeleton_dims(kind, dims, &pose_adj);
    let pal = appearance.resolve_colors();

    let rf = RootFrame::new(&q.root);
    let ax_x = rf.vec(Vec3::new(1.0, 0.0, 0.0));
    let ax_y = rf.vec(Vec3::new(0.0, 1.0, 0.0));
    let ax_z = rf.vec(Vec3::new(0.0, 0.0, 1.0));
    let p_cov = [
        ax_x.x * ax_x.x + ax_y.x * ax_y.x + ax_z.x * ax_z.x,
        ax_x.x * ax_x.y + ax_y.x * ax_y.y + ax_z.x * ax_z.y,
        ax_x.y * ax_x.y + ax_y.y * ax_y.y + ax_z.y * ax_z.y,
        ax_x.x * ax_x.z + ax_y.x * ax_y.z + ax_z.x * ax_z.z,
        ax_x.y * ax_x.z + ax_y.y * ax_y.z + ax_z.y * ax_z.z,
        ax_x.z * ax_x.z + ax_y.z * ax_y.z + ax_z.z * ax_z.z,
    ];

    let mut count = 0usize;
    let mut decal_count = 0usize;
    let push_iso = |out: &mut [GpuEllipsoid; MAX_ELLIPSOIDS], cnt: &mut usize, part: u32, rim: u32, pos: Vec3, r: f32, fl: Option<f32>| {
        let r2 = r * r;
        push_ellipsoid(
            out,
            cnt,
            part,
            rim,
            pos,
            p_cov[0] * r2,
            p_cov[1] * r2,
            p_cov[2] * r2,
            p_cov[3] * r2,
            p_cov[4] * r2,
            p_cov[5] * r2,
            fl,
        );
    };

    let fy = Some(q.root.y);
    let q_stretch = clamp((28.0 / solved.sl.max(8.0)).powf(0.25), 0.93, 1.13);
    let rp = mix(dims.body_pelvis[0], dims.body_pelvis[1], solved.up) * q_stretch;
    let rm = mix(dims.body_mid[0], dims.body_mid[1], solved.up) * q_stretch;
    let rc = mix(dims.body_chest[0], dims.body_chest[1], solved.up) * q_stretch;
    let rn = mix(dims.body_neck[0], dims.body_neck[1], solved.up);

    let mut ear_tips = [solved.ear_l_tip, solved.ear_r_tip];
    let mut custom_head = solved.head;
    let mut custom_haxes = solved.head_axes;
    let mut custom_pel = solved.pelvis;
    let mut custom_che = solved.chest;
    let mut custom_nose = solved.head;

    let (ear_l_slice, ear_r_slice) = ear_tips.split_at_mut(1);
    let is_custom = crate::species_rig::pack_special_body(
        frame,
        &mut count,
        &mut decal_count,
        species,
        &q,
        &dims,
        &pal,
        &rf,
        &p_cov,
        &mut custom_head,
        &mut custom_haxes,
        &mut ear_l_slice[0],
        &mut ear_r_slice[0],
        &mut custom_pel,
        &mut custom_che,
        &mut custom_nose,
    );
    if is_custom {
        solved.head = custom_head;
        solved.head_axes = custom_haxes;
        solved.pelvis = custom_pel;
        solved.chest = custom_che;
    }

    let [hx, hy, hz] = solved.head_axes;
    let hp = |lx: f32, ly: f32, lz: f32| solved.head.add_scaled(hx, lx).add_scaled(hy, ly).add_scaled(hz, lz);
    let mut nose_world = if is_custom { custom_nose } else { hp(0.0, -2.0, dims.skull[2]) };
    let (rx, ry, rs, wlen) = ripple.unwrap_or((0.0, 0.0, 0.0, (species.word().len() + 1) as f32));
    let cam_f = Vec3::new(0.0, SIN_E, COS_E);

    if !is_custom {
        // Torso & neck (7 + 4 capsules chained continuously)
        let torso_start = count;
        for i in 0..=6 {
            let u = i as f32 / 6.0;
            let rad = (1.0 - u) * (1.0 - u) * rp + 2.0 * u * (1.0 - u) * rm + u * u * rc;
            push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, qbez(solved.pelvis, solved.mid, solved.chest, u), rad, fy);
        }
        for i in 1..=4 {
            let u = i as f32 / 4.0;
            push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, qbez(solved.chest, solved.neck_ctl, solved.head, u), mix(rc, rn, u.sqrt()), fy);
        }
        link_chain(&mut frame.ellipsoids, torso_start, count, 0);

        // 4 Legs + feet (chained continuously into foot)
        let mut paw_ell = [(Vec3::default(), 0.0f32); 4];
        for (idx, leg) in solved.legs.iter().enumerate() {
            let part = PART_LEG_FL + idx as u32;
            let leg_start = count;
            let hip_in = leg.hip.lerp(if leg.front { solved.chest } else { solved.pelvis }, 0.22);
            let knee_ctrl = leg.knee.scale(1.7).sub(leg.hip.add(leg.paw).scale(0.35));
            let r0 = if leg.front { dims.body_front[0] } else { mix(dims.body_back0[0], dims.body_back0[1], solved.up) };
            let r1 = if leg.front { dims.body_front[1] } else { mix(dims.body_back1[0], dims.body_back1[1], solved.up) };
            for s in 0..=4 {
                let u = s as f32 / 4.0;
                let rad = (1.0 - u) * (1.0 - u) * r0 + 2.0 * u * (1.0 - u) * r1 + u * u * dims.paw_r;
                let leg_flags = if kind == AnimalKind::Dachshund && s == 4 {
                    part | FLAG_TAN_SOCK
                } else {
                    part
                };
                push_iso(&mut frame.ellipsoids, &mut count, leg_flags, 1, qbez(hip_in, knee_ctrl, leg.paw, u), rad, fy);
            }
            paw_ell[idx] = (leg.paw, dims.paw_r);
            let f_dir = rf.vec(leg.dir);
            let f_side = rf.vec(Vec3::new(0.0, 1.0, 0.0).cross(leg.dir).nrm(Vec3::new(1.0, 0.0, 0.0)));
            let k0 = dims.foot_r[0] * dims.foot_r[0];
            let kd = dims.foot_r[1] * dims.foot_r[1] - k0;
            let ks = dims.foot_r[2] * dims.foot_r[2] - k0;
            let foot_part = match kind {
                AnimalKind::Hamster => part | FLAG_ACCENT_MASK,
                AnimalKind::Dachshund => part | FLAG_TAN_SOCK,
                _ => part,
            };
            push_ellipsoid(
                &mut frame.ellipsoids,
                &mut count,
                foot_part,
                1,
                leg.foot,
                p_cov[0] * k0 + f_dir.x * f_dir.x * kd + f_side.x * f_side.x * ks,
                p_cov[1] * k0 + f_dir.x * f_dir.y * kd + f_side.x * f_side.y * ks,
                p_cov[2] * k0 + f_dir.y * f_dir.y * kd + f_side.y * f_side.y * ks,
                p_cov[3] * k0 + f_dir.x * f_dir.z * kd + f_side.x * f_side.z * ks,
                p_cov[4] * k0 + f_dir.y * f_dir.z * kd + f_side.y * f_side.z * ks,
                p_cov[5] * k0 + f_dir.z * f_dir.z * kd + f_side.z * f_side.z * ks,
                fy,
            );
            link_chain(&mut frame.ellipsoids, leg_start, count, 1);
            if kind == AnimalKind::Rabbit && !leg.front {
                let rs = count;
                push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, leg.foot.add_scaled(leg.dir, -1.0), 4.4, fy);
                push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, leg.foot.add_scaled(leg.dir, 7.0), 3.9, fy);
                link_chain(&mut frame.ellipsoids, rs, count, 0);
            }
        }

        // Lying-down leg-to-torso bridges
        let lie_e = (1.0 - smoothstep(17.0, 24.0, solved.pelvis.y - q.root.y))
            * (1.0 - smoothstep(0.2, 0.6, q.root.roll.abs()));
        if lie_e > 0.02 {
            let up_pt = |p: Vec3| (p.y - q.root.y - 5.0).max(0.0);
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let g = 14.0 * (1.0 - lie_e) + 1.2 * up_pt(paw_ell[i].0).max(up_pt(paw_ell[j].0));
                    let r_eff = dims.paw_r - g;
                    if r_eff > 0.6 {
                        let bs = count;
                        push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, paw_ell[i].0, r_eff, fy);
                        push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, paw_ell[j].0, r_eff, fy);
                        link_chain(&mut frame.ellipsoids, bs, count, 0);
                    }
                }
                if i < 2 && solved.up > 0.05 {
                    let g = 14.0 * (1.0 - lie_e * solved.up) + 1.2 * up_pt(paw_ell[i].0);
                    let r0 = rc - g;
                    let r1 = dims.paw_r - g;
                    if r0 > 0.6 && r1 > 0.6 {
                        let bs = count;
                        push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, solved.chest, r0, fy);
                        push_iso(&mut frame.ellipsoids, &mut count, PART_BODY, 0, paw_ell[i].0, r1, fy);
                        link_chain(&mut frame.ellipsoids, bs, count, 0);
                    }
                }
            }
        }

        // Tail (chained continuously with Catmull-Rom midpoint spheres)
        let tail_start = count;
        for i in 0..=solved.tail_n {
            let rad = mix(solved.tail_r0, solved.tail_r1, (i as f32 / solved.tail_n as f32).powf(0.9));
            push_iso(&mut frame.ellipsoids, &mut count, PART_TAIL, 1, solved.tail[i], rad, fy);
            if i < solved.tail_n {
                let p0 = solved.tail[i.saturating_sub(1)];
                let p1 = solved.tail[i];
                let p2 = solved.tail[i + 1];
                let p3 = solved.tail[(i + 2).min(solved.tail_n)];
                let mid = Vec3::new(
                    (9.0 * (p1.x + p2.x) - p0.x - p3.x) / 16.0,
                    (9.0 * (p1.y + p2.y) - p0.y - p3.y) / 16.0,
                    (9.0 * (p1.z + p2.z) - p0.z - p3.z) / 16.0,
                );
                let rm = mix(dims.tail_r0, dims.tail_r1, ((i as f32 + 0.5) / solved.tail_n as f32).powf(0.9));
                push_iso(&mut frame.ellipsoids, &mut count, PART_TAIL, 1, mid, rm, fy);
            }
        }
        link_chain(&mut frame.ellipsoids, tail_start, count, 1);

        // Head & Animal-specific skull/snout/jaw/cheeks
        push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL, 2, solved.head, hx, hy, hz, dims.skull[0], dims.skull[1], dims.skull[2], None);

        if matches!(kind, AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund) {
            let (snouts, nose_y, nose_z, nose_r, jaw_hy, jaw_hz, jaw_y, jaw_z, jaw_r, jaw_lip) = match kind {
                AnimalKind::Pug => (
                    [(-5.8, 9.0, [13.6, 8.6, 8.5]), (-7.2, 11.8, [14.8, 8.2, 8.2]), (-7.2, 19.6, [11.2, 7.6, 6.2])],
                    -1.8, 24.8, [4.4, 3.0, 2.4], -9.0, 6.0, -2.0, 12.4, 8.8, 6.8,
                ),
                AnimalKind::Dachshund => (
                    [(-5.8, 11.0, [11.0, 8.0, 9.0]), (-6.8, 25.0, [8.4, 6.6, 9.0]), (-7.4, 38.0, [6.6, 5.2, 6.0])],
                    -4.4, 42.4, [3.9, 3.1, 2.8], -8.0, 12.0, -2.0, 22.0, 5.8, 4.3,
                ),
                _ => (
                    [(-6.8, 11.0, [13.0, 8.4, 9.0]), (-7.2, 20.5, [10.6, 7.6, 8.0]), (-7.4, 27.8, [8.8, 6.4, 6.4])],
                    -3.6, 32.2, [4.4, 3.4, 3.1], -8.5, 11.0, -2.0, 14.0, 7.4, 5.6,
                ),
            };
            let sn_start = count;
            for (si, (sy, sz, sr)) in snouts.into_iter().enumerate() {
                let pflag = if si >= 1 { PART_SKULL | FLAG_ACCENT_MASK } else { PART_SKULL };
                push_oriented(&mut frame.ellipsoids, &mut count, pflag, 0, hp(0.0, sy, sz), hx, hy, hz, sr[0], sr[1], sr[2], None);
            }
            link_chain(&mut frame.ellipsoids, sn_start, count, 0);
            nose_world = hp(0.0, nose_y, nose_z);
            push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL | FLAG_NOSE_PART, 0, nose_world, hx, hy, hz, nose_r[0], nose_r[1], nose_r[2], None);
            let d_open = q.mouth_open.clamp(0.0, 1.1);
            if d_open > 0.02 {
                let xa = 0.95 * d_open;
                let jy = jaw_hy + jaw_y * xa.cos() - jaw_z * xa.sin();
                let jz = jaw_hz + jaw_y * xa.sin() + jaw_z * xa.cos();
                let j_start = count;
                push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, snouts[1].0, snouts[1].1), hx, hy, hz, snouts[1].2[0], snouts[1].2[1], snouts[1].2[2], None);
                push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, jy, jz), hx, hy, hz, jaw_r, 3.5, 5.0, None);
                push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, jy + 2.7, jz + 0.2), hx, hy, hz, jaw_lip, 1.8, 3.8, None);
                link_chain(&mut frame.ellipsoids, j_start, count, 0);
            }
        } else if matches!(kind, AnimalKind::Hamster | AnimalKind::Mouse) {
            let ch = q.cheek;
            for sx in [1.0f32, -1.0] {
                push_oriented(
                    &mut frame.ellipsoids,
                    &mut count,
                    PART_SKULL,
                    0,
                    hp(sx * (15.0 + 2.5 * ch), -8.5, 6.0),
                    hx,
                    hy,
                    hz,
                    12.0 + 3.4 * ch,
                    10.0 + 2.6 * ch,
                    11.0 + 2.0 * ch,
                    None,
                );
            }
            nose_world = hp(0.0, -3.5, dims.skull[2] * 0.96);
        } else if kind == AnimalKind::Rabbit {
            for sx in [1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, &mut count, PART_SKULL, 0, hp(sx * 12.0, -8.0, 8.0), hx, hy, hz, 9.0, 8.5, 9.5, None);
            }
            nose_world = hp(0.0, -3.2, dims.skull[2] * 0.98);
        }

        // Gravity vector in head local coordinates for floppy ears (Dogs)
        let rot_v = |mut t: f32, mut l: f32, mut zv: f32, yaw: f32, pitch: f32, roll: f32| -> (f32, f32, f32) {
            let (cy, sy) = (yaw.cos(), yaw.sin());
            let v = t * cy - zv * sy;
            zv = t * sy + zv * cy;
            t = v;
            let (cp, sp) = (pitch.cos(), pitch.sin());
            let v = l * cp + zv * sp;
            zv = -l * sp + zv * cp;
            l = v;
            let (cr, sr) = (roll.cos(), roll.sin());
            let v = t * cr + l * sr;
            l = -t * sr + l * cr;
            t = v;
            (t, l, zv)
        };
        let (gx0, gy0, gz0) = rot_v(0.0, -1.0, 0.0, q.root.yaw, q.root.pitch, q.root.roll);
        let (gx1, gy1, gz1) = rot_v(gx0, gy0, gz0, q.head.yaw, q.head.pitch, q.head.roll);
        let grav_head = Vec3::new(gx1, gy1, gz1);
        let g_len = (grav_head.x * dims.skull[0]).hypot(grav_head.y * dims.skull[1]).hypot(grav_head.z * dims.skull[2]);
        let zq_map = |v: Vec3| -> f32 {
            let kx = 1.0 / clamp(q.root.squash, 0.4, 2.0).sqrt();
            let py = q.root.pivot_y;
            (v.x * kx * q.root.roll.sin() + (v.y * clamp(q.root.squash, 0.4, 2.0) - py) * q.root.roll.cos()) * q.root.pitch.cos()
                - v.z * kx * q.root.pitch.sin()
                + py
        };
        let sv_floor = (8.0 - zq_map(Vec3::new(q.pelvis.x, q.pelvis.y, q.pelvis.z)).min(zq_map(Vec3::new(q.chest.x, q.chest.y, q.chest.z)))).max(0.0);
        let head_pull_pt = Vec3::new(q.chest.x, q.chest.y, q.chest.z).lerp(Vec3::new(q.head.x, q.head.y, q.head.z), dims.head_pull);
        let dog_ear_floor = (zq_map(head_pull_pt) + sv_floor).max(g_len) / dims.head_scale;

        // Ears (left & right chained continuously)
        let mut dog_ear_pts: [Vec<(f32, f32, f32, f32, f32, f32, f32, f32)>; 2] = [Vec::new(), Vec::new()];
        let mut rabbit_ear_pts: [Vec<(f32, f32, f32, f32, f32, f32, f32, f32)>; 2] = [Vec::new(), Vec::new()];

        let pointed_ear_species = matches!(species, SpeciesId::Spitz | SpeciesId::BorderCollie)
            || matches!(kind, AnimalKind::Cat | AnimalKind::Wolf | AnimalKind::Fox);
        let round_ear_species = matches!(
            kind,
            AnimalKind::Hamster | AnimalKind::Mouse | AnimalKind::Lion | AnimalKind::Tiger | AnimalKind::Panda | AnimalKind::RedPanda | AnimalKind::Capybara
        );

        for (ear_idx, (part, side, ear)) in [(PART_EAR_L, 1.0f32, q.ear_l), (PART_EAR_R, -1.0f32, q.ear_r)].into_iter().enumerate() {
            let ear_start = count;
            let ear_color_flag = match species {
                SpeciesId::Panda | SpeciesId::Siamese | SpeciesId::Ragdoll | SpeciesId::BorderCollie | SpeciesId::JackRussell => FLAG_MARK_COLOR,
                SpeciesId::JapaneseBobtail if ear_idx == 1 => FLAG_MARK_COLOR,
                SpeciesId::JapaneseBobtail if ear_idx == 0 => FLAG_EAR_COLOR,
                SpeciesId::Fox | SpeciesId::RedPanda | SpeciesId::Capybara => FLAG_EAR_COLOR,
                _ => 0,
            };
            if pointed_ear_species {
                let is_sphynx = species == SpeciesId::Sphynx;
                let is_fold = species == SpeciesId::ScottishFold;
                let is_maine = species == SpeciesId::MaineCoon;
                let is_spitz = species == SpeciesId::Spitz;
                let is_british = species == SpeciesId::BritishShorthair;
                let is_collie = species == SpeciesId::BorderCollie;
                let e_scl = if is_sphynx {
                    1.14
                } else if is_maine {
                    1.10
                } else if is_spitz {
                    0.78
                } else if is_british {
                    0.85
                } else if is_collie {
                    0.90
                } else if kind == AnimalKind::Wolf {
                    0.84
                } else if kind == AnimalKind::Fox {
                    0.96
                } else {
                    1.0
                };
                let e_adj = EarPose {
                    pitch: ear.pitch + if is_fold { 0.12 } else if is_collie { 0.18 } else { 0.0 },
                    splay: ear.splay + if is_sphynx { 0.14 } else if is_fold { 0.06 } else { 0.0 },
                };
                for step in 0..8 {
                    let g = step as f32 / 7.0;
                    let ty = 25.0 * (0.4 * g + 0.6 * g * g);
                    let (mut ex, mut ey, mut ez, mut hw, mut th, mut a_ang, b_ang) = cat_ear_sample(side, e_adj, ty);
                    if is_fold {
                        // Crisp forward-downward folded triangular ear flaps outside the round owl skull
                        let u = 1.0 - g;
                        let u2 = u * u;
                        ex = side * mix(14.8, 21.6, u);
                        ey = mix(19.8, 11.4, u2);
                        ez = mix(-1.4, 9.2, u);
                        a_ang -= 0.98 * u;
                        hw = mix(5.8, 3.0, u);
                        th = mix(3.5, 2.2, u);
                    } else if is_maine {
                        ey *= 1.06;
                        if step == 0 {
                            hw = 1.45;
                            th = 1.25;
                        } else if step == 1 {
                            hw *= 0.86;
                        }
                    } else if is_collie && step <= 2 {
                        // Soft tipped forward Border Collie ear tips
                        let tf = 1.0 - step as f32 / 3.0;
                        ez += 4.2 * tf;
                        ey -= 2.0 * tf;
                    }
                    ex *= e_scl;
                    ey *= e_scl;
                    let tip_dark = if species == SpeciesId::Fox && step <= 2 {
                        FLAG_MARK_COLOR
                    } else if is_sphynx && ear_idx == 0 {
                        FLAG_MARK_COLOR
                    } else {
                        ear_color_flag
                    };
                    let (ca, sa) = (a_ang.cos(), a_ang.sin());
                    let (cb, sb) = (b_ang.cos(), b_ang.sin());
                    let rot_e = |kx: f32, ky: f32, kz: f32| {
                        let qy = ky * ca - kz * sa;
                        let qz = ky * sa + kz * ca;
                        let yk = kx * cb - qy * sb;
                        let ck = kx * sb + qy * cb;
                        hx.scale(yk).add_scaled(hy, ck).add_scaled(hz, qz)
                    };
                    push_oriented(&mut frame.ellipsoids, &mut count, part | tip_dark, 3, hp(ex, ey, ez), rot_e(1.0, 0.0, 0.0), rot_e(0.0, 1.0, 0.0), rot_e(0.0, 0.0, 1.0), hw * e_scl, 1.0 + 0.03 * ty, th, None);
                }
                if is_fold {
                    ear_tips[ear_idx] = hp(side * 21.0, 11.4, 9.2);
                } else {
                    let (tx, ty, tz, ..) = cat_ear_sample(side, e_adj, 0.0);
                    ear_tips[ear_idx] = hp(tx * e_scl, ty * e_scl, tz);
                }
            } else if round_ear_species {
                let h_ang = -clamp(ear.pitch, -0.5, 1.7) * 0.8;
                let d_ang = -0.52 - 0.5 * clamp(ear.splay, -0.6, 1.0);
                let r = match kind {
                    AnimalKind::Mouse => 11.6,
                    AnimalKind::Panda => 9.2,
                    AnimalKind::RedPanda => 8.4,
                    AnimalKind::Lion => 8.2,
                    AnimalKind::Tiger => 7.8,
                    AnimalKind::Capybara => 5.6,
                    _ => 7.2,
                };
                let cx = side * (15.5 - r * 0.88 * h_ang.cos() * d_ang.sin());
                let cy = (if kind == AnimalKind::Lion || kind == AnimalKind::Mouse { 14.5 } else { 12.0 }) + r * 0.88 * h_ang.cos() * d_ang.cos();
                let cz = -2.0 + r * 0.88 * h_ang.sin();
                for s in 0..3 {
                    let k = 1.0 - s as f32 * 0.18;
                    push_oriented(&mut frame.ellipsoids, &mut count, part | ear_color_flag, 3, hp(cx * k + side * 13.0 * (1.0 - k), cy * k + 9.0 * (1.0 - k), cz * k - 2.0 * (1.0 - k)), hx, hy, hz, r, r * 0.9, r * 0.55, None);
                }
                ear_tips[ear_idx] = hp(cx, cy + r * 0.6, cz);
            } else if kind == AnimalKind::Rabbit {
                let ear_len = 35.0f32;
                let segs = 7;
                let step_len = ear_len / segs as f32;
                let mut ex = side * 8.5;
                let mut ey = 12.0;
                let mut ez = -3.0;
                for s in 0..=segs {
                    let u = s as f32 / segs as f32;
                    let w_ang = -(clamp(ear.pitch, -0.6, 2.4) * mix(0.8, 1.06, u) + (0.12 + q.ear_tip) * u * u);
                    let l_ang = -(0.2 + clamp(ear.splay, -0.7, 2.2) - 0.16 * u) * side;
                    let prof = 0.62 + 0.38 * ((u / 0.62).min(1.0) * std::f32::consts::FRAC_PI_2).sin()
                        - 0.5 * clamp((u - 0.62) / 0.38, 0.0, 1.0).powi(2);
                    let (ca, sa) = (w_ang.cos(), w_ang.sin());
                    let (cb, sb) = (l_ang.cos(), l_ang.sin());
                    let rot_e = |kx: f32, ky: f32, kz: f32| {
                        let qy = ky * ca - kz * sa;
                        let qz = ky * sa + kz * ca;
                        let yk = kx * cb - qy * sb;
                        let ck = kx * sb + qy * cb;
                        hx.scale(yk).add_scaled(hy, ck).add_scaled(hz, qz)
                    };
                    let wp = hp(ex, ey, ez);
                    if s == segs {
                        ear_tips[ear_idx] = wp;
                    }
                    rabbit_ear_pts[ear_idx].push((ex, ey, ez, 6.6 * prof, 2.6 + 0.6 * prof, 4.0 * prof, w_ang, l_ang));
                    push_oriented(&mut frame.ellipsoids, &mut count, part, 3, wp, rot_e(1.0, 0.0, 0.0), rot_e(0.0, 1.0, 0.0), rot_e(0.0, 0.0, 1.0), 6.6 * prof, 2.6 + 0.6 * prof, 4.0 * prof, None);
                    ex += -l_ang.sin() * w_ang.cos() * step_len;
                    ey += l_ang.cos() * w_ang.cos() * step_len;
                    ez += w_ang.sin() * step_len;
                }
            } else {
                let chain = eval_dog_ear_chain(kind, species == SpeciesId::JackRussell, side, ear, dims.skull, grav_head, dog_ear_floor);
                for &(ex, ey, ez, hw, hh, th, a_ang, b_ang) in &chain {
                    let (ca, sa) = (a_ang.cos(), a_ang.sin());
                    let (cb, sb) = (b_ang.cos(), b_ang.sin());
                    let rot_e = |kx: f32, ky: f32, kz: f32| {
                        let ex = kx * cb - ky * ca * sb + kz * sa * sb;
                        let ey = kx * sb + ky * ca * cb - kz * sa * cb;
                        let ez = ky * sa + kz * ca;
                        hx.scale(ex).add_scaled(hy, ey).add_scaled(hz, ez)
                    };
                    push_oriented(&mut frame.ellipsoids, &mut count, part | ear_color_flag, 3, hp(ex, ey, ez), rot_e(1.0, 0.0, 0.0), rot_e(0.0, 1.0, 0.0), rot_e(0.0, 0.0, 1.0), hw, hh, th, None);
                }
                if let Some(tip) = chain.first() {
                    ear_tips[ear_idx] = hp(tip.0, tip.1, tip.2);
                }
                dog_ear_pts[ear_idx] = chain;
            }
            link_chain(&mut frame.ellipsoids, ear_start, count, 3);
            if pointed_ear_species && count > ear_start {
                let base_idx = count - 1;
                let skull_bridge_idx = count;
                push_oriented(
                    &mut frame.ellipsoids,
                    &mut count,
                    part,
                    0,
                    solved.head,
                    hx,
                    hy,
                    hz,
                    dims.skull[0] * 0.995,
                    dims.skull[1] * 0.995,
                    dims.skull[2] * 0.995,
                    None,
                );
                if count > skull_bridge_idx {
                    frame.ellipsoids[base_idx].rim_mode = pack_rim(0, Some(skull_bridge_idx));
                }
            }
        }

        // Populate coat decals (stripes + breed traits)
        let decals = &mut frame.decals;
        if pal.has_stripe {
            let stripe_col = pal.mark;
            let q_stretch = clamp((28.0 / solved.sl.max(8.0)).powf(0.25), 0.93, 1.13);
            let rp_s = mix(dims.body_pelvis[0], dims.body_pelvis[1], solved.up) * q_stretch;
            let rm_s = mix(dims.body_mid[0], dims.body_mid[1], solved.up) * q_stretch;
            let rc_s = mix(dims.body_chest[0], dims.body_chest[1], solved.up) * q_stretch;

            let push_band = |decals: &mut [GpuDecalSeg; MAX_DECALS],
                             decal_count: &mut usize,
                             pts: &[(Vec3, Vec3, f32)],
                             mask: u32,
                             tol_x4: u32,
                             col: [f32; 4]| {
                let mut prev: Option<(crate::math::Projected, f32)> = None;
                for &(wp, wn, wr) in pts {
                    let fn_v = wn.y * SIN_E + wn.z * COS_E;
                    if fn_v < -0.12 {
                        prev = None;
                        continue;
                    }
                    let q = project(wp);
                    if let Some((pq, pr)) = prev {
                        let fl = (mask & 0xFFF) | ((tol_x4 & 0x3F) << 12);
                        push_decal(decals, decal_count, [pq.x, pq.y], [q.x, q.y], pr, wr, 0.5 * (pq.depth + q.depth), fl, col);
                    }
                    prev = Some((q, wr));
                }
            };

            let sample_arc = |m: Vec3, d: Vec3, back: Vec3, rad: f32, half_ang: f32, hw: f32, n: usize| -> Vec<(Vec3, Vec3, f32)> {
                let v = back.add_scaled(d, -back.dot(d)).nrm(Vec3::new(0.0, 1.0, 0.0));
                let ba = d.cross(v);
                (0..=n)
                    .map(|k| {
                        let u = (k as f32 / n as f32) * 2.0 - 1.0;
                        let aa = u * half_ang;
                        let nv = v.scale(aa.cos()).add_scaled(ba, aa.sin());
                        let w = hw * (1.0 - u * u).max(0.0).powf(0.6);
                        (m.add_scaled(nv, rad), nv, w)
                    })
                    .collect()
            };

            for &(m, f_ang, hw) in &[(-0.02, 1.5, 1.9), (0.24, 1.95, 2.1), (0.49, 1.5, 2.1), (0.74, 1.95, 2.1), (0.98, 1.45, 1.9)] {
                let mc = clamp(m, 0.0, 1.0);
                let k = qbez(solved.pelvis, solved.mid, solved.chest, m);
                let k0 = qbez(solved.pelvis, solved.mid, solved.chest, (mc - 0.05).max(0.0));
                let k1 = qbez(solved.pelvis, solved.mid, solved.chest, (mc + 0.05).min(1.0));
                let tang = k1.sub(k0).nrm(Vec3::new(0.0, 0.0, 1.0));
                let rad = (1.0 - m) * (1.0 - m) * rp_s + 2.0 * m * (1.0 - m) * rm_s + m * m * rc_s;
                let arc = sample_arc(k, tang, solved.back_dir, rad, f_ang, hw, 8);
                push_band(decals, &mut decal_count, &arc, 1 << PART_BODY, 16, stripe_col);
            }

            for (lidx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + lidx as u32);
                let u_pt = leg.hip.lerp(if leg.front { solved.chest } else { solved.pelvis }, 0.22);
                let k_ctrl = leg.knee.scale(1.7).sub(leg.hip.add(leg.paw).scale(0.35));
                let l_dir = rf.dir(Vec3::new(if lidx % 2 == 0 { 1.0 } else { -1.0 }, 0.0, 0.35));
                let r0_l = if leg.front { 7.4 } else { mix(8.6, 12.0, solved.up) };
                let r1_l = if leg.front { 6.4 } else { mix(7.2, 9.5, solved.up) };
                for &ua in &[0.56f32, 0.86] {
                    let p = qbez(u_pt, k_ctrl, leg.paw, ua);
                    let p0 = qbez(u_pt, k_ctrl, leg.paw, (ua - 0.05).max(0.0));
                    let p1 = qbez(u_pt, k_ctrl, leg.paw, (ua + 0.05).min(1.0));
                    let tang = p1.sub(p0).nrm(Vec3::new(0.0, -1.0, 0.0));
                    let rad = (1.0 - ua) * (1.0 - ua) * r0_l + 2.0 * ua * (1.0 - ua) * r1_l + ua * ua * 5.1;
                    let arc = sample_arc(p, tang, l_dir, rad, 1.35, 1.35, 5);
                    push_band(decals, &mut decal_count, &arc, mask, 10, stripe_col);
                }
            }

            let tmask = 1u32 << PART_TAIL;
            for &m in &[2.5f32, 4.7, 6.9, 9.1] {
                let idx = (m.floor() as usize).min(solved.tail_n - 1);
                let p = solved.tail[idx].lerp(solved.tail[idx + 1], m - idx as f32);
                let tang = solved.tail[idx + 1].sub(solved.tail[idx]).nrm(Vec3::new(0.0, 1.0, 0.0));
                let rad = mix(solved.tail_r0, solved.tail_r1, (m / solved.tail_n as f32).powf(0.9));
                let arc = sample_arc(p, tang, cam_f, rad, 1.75, 1.25, 5);
                push_band(decals, &mut decal_count, &arc, tmask, 8, stripe_col);
            }
            for &m in &[10.9f32, 11.4, 12.0] {
                let idx = (m.floor() as usize).min(solved.tail_n - 1);
                let p = project(solved.tail[idx].lerp(solved.tail[idx + 1], m - idx as f32));
                let rad = mix(solved.tail_r0, solved.tail_r1, (m / solved.tail_n as f32).powf(0.9)) + 0.9;
                push_decal(decals, &mut decal_count, [p.x, p.y], [p.x, p.y], rad, rad, p.depth, tmask | (6 << 12), stripe_col);
            }

            let hx_u = hx.nrm(Vec3::new(1.0, 0.0, 0.0));
            let hy_u = hy.nrm(Vec3::new(0.0, 1.0, 0.0));
            let hz_u = hz.nrm(Vec3::new(0.0, 0.0, 1.0));
            let sk_pt = |az: f32, el: f32| -> (Vec3, Vec3) {
                let lx = dims.skull[0] * az.sin();
                let ly = dims.skull[1] * az.cos() * el.sin();
                let lz = dims.skull[2] * az.cos() * el.cos();
                let wp = hp(lx, ly, lz);
                let nx = lx / (dims.skull[0] * dims.skull[0]);
                let ny = ly / (dims.skull[1] * dims.skull[1]);
                let nz = lz / (dims.skull[2] * dims.skull[2]);
                let wn = hx_u.scale(nx).add_scaled(hy_u, ny).add_scaled(hz_u, nz).nrm(hz_u);
                (wp, wn)
            };
            let emit_sk = |decals: &mut [GpuDecalSeg; MAX_DECALS], decal_count: &mut usize, az0: f32, el0: f32, az1: f32, el1: f32, hw: f32, col: [f32; 4]| {
                let steps = 5;
                let mut pts = Vec::with_capacity(steps + 1);
                for k in 0..=steps {
                    let u = k as f32 / steps as f32;
                    let (wp, wn) = sk_pt(mix(az0, az1, u), mix(el0, el1, u));
                    let t_u = (u * 2.0 - 1.0).abs();
                    pts.push((wp, wn, hw * (1.0 - t_u * t_u).max(0.0).powf(0.6)));
                }
                push_band(decals, decal_count, &pts, 1 << PART_SKULL, 6, col);
            };
            for &m in &[1.0f32, -1.0] {
                emit_sk(decals, &mut decal_count, m * 0.98, 0.02, m * 1.5, -0.25, 1.25, stripe_col);
                emit_sk(decals, &mut decal_count, m * 0.94, -0.42, m * 1.42, -0.95, 1.2, stripe_col);
                emit_sk(decals, &mut decal_count, m * 0.36, 1.85, m * 0.42, 2.75, 1.5, stripe_col);
            }
            emit_sk(decals, &mut decal_count, 0.0, 1.75, 0.0, 2.95, 1.7, stripe_col);
            let m_alpha = (1.0 - clamp(q.spinner_alpha, 0.0, 1.0)).clamp(0.0, 1.0);
            if m_alpha > 0.02 {
                let m_col = [stripe_col[0], stripe_col[1], stripe_col[2], m_alpha];
                for &(az0, el0, az1, el1, hw) in &[
                    (0.0f32, 0.62, 0.0, 1.6, 1.7),
                    (0.27, 0.68, 0.3, 1.5, 1.5),
                    (-0.27, 0.68, -0.3, 1.5, 1.5),
                ] {
                    emit_sk(decals, &mut decal_count, az0, el0, az1, el1, hw, m_col);
                }
            }
        } else if matches!(kind, AnimalKind::Dog | AnimalKind::Pug | AnimalKind::Dachshund) {
            let head_mask = 1 << PART_SKULL;
            if kind == AnimalKind::Pug {
                let n_v = solved.tail[1].sub(solved.tail[0]).cross(solved.tail[4].sub(solved.tail[3])).nrm(Vec3::new(1.0, 0.0, 0.0));
                let swirl_a = smoothstep(0.2, 0.5, (n_v.y * SIN_E + n_v.z * COS_E).abs());
                if swirl_a > 0.08 {
                    let mut prev_sw: Option<crate::math::Projected> = None;
                    let swirl_col = [pal.rim[0], pal.rim[1], pal.rim[2], swirl_a];
                    for i in 2..solved.tail_n {
                        let d0 = solved.tail[i].sub(solved.tail[i - 1]);
                        let d1 = solved.tail[i + 1].sub(solved.tail[i]);
                        let nv = d1.sub(d0);
                        let nl = nv.len().max(1e-4);
                        let ev = mix(solved.tail_r0, solved.tail_r1, (i as f32 / solved.tail_n as f32).powf(0.9))
                            * mix(0.4, 0.95, i as f32 / solved.tail_n as f32);
                        let qp = project(solved.tail[i].add_scaled(nv, ev / nl));
                        if let Some(pq) = prev_sw {
                            push_decal(
                                decals,
                                &mut decal_count,
                                [pq.x, pq.y],
                                [qp.x, qp.y],
                                0.72,
                                0.72,
                                0.5 * (pq.depth + qp.depth) + 10.0,
                                (1 << PART_TAIL) | (24 << 12),
                                swirl_col,
                            );
                        }
                        prev_sw = Some(qp);
                    }
                }
            }
            if kind == AnimalKind::Dachshund {
                for &sx in &[1.0f32, -1.0] {
                    let bp = hp(
                        sx * dims.skull[0] * (0.34f32).sin() * (0.64f32).cos(),
                        dims.skull[1] * (0.64f32).sin(),
                        dims.skull[2] * (0.34f32).cos() * (0.64f32).cos(),
                    );
                    let qb = project(bp);
                    push_decal(decals, &mut decal_count, [qb.x, qb.y], [qb.x, qb.y], 2.1, 2.1, qb.depth + 2.0, head_mask | (10 << 12), pal.accent);
                }
                let cp = project(solved.chest.add_scaled(hz, 4.0).add_scaled(hy, -4.0));
                push_decal(decals, &mut decal_count, [cp.x, cp.y], [cp.x, cp.y], 6.0, 6.0, cp.depth + 1.0, (1 << PART_BODY) | (14 << 12), pal.accent);
            } else if species == SpeciesId::BrownDog {
                let tp = project(solved.tail[solved.tail_n]);
                push_decal(decals, &mut decal_count, [tp.x, tp.y], [tp.x, tp.y], 4.8, 4.8, tp.depth + 4.0, (1 << PART_TAIL) | (24 << 12), pal.accent);
            }
            let d_open = q.mouth_open.clamp(0.0, 1.1);
            if d_open > 0.03 {
                let (mz, tz0, tz1, my) = match kind {
                    AnimalKind::Dachshund => (34.0, 35.5, 38.0, -8.2),
                    AnimalKind::Pug => (20.0, 21.0, 22.8, -7.8),
                    _ => (27.5, 28.0, 30.2, -7.2),
                };
                let mp = project(hp(0.0, my, mz));
                push_decal(decals, &mut decal_count, [mp.x, mp.y], [mp.x, mp.y], 3.8 * d_open, 3.8 * d_open, mp.depth + 3.0, head_mask | (16 << 12), pal.mouth);
                let tp0 = project(hp(0.0, my - 0.8 * d_open, tz0));
                let tp1 = project(hp(0.0, my - 5.2 * d_open, tz1));
                push_decal(decals, &mut decal_count, [tp0.x, tp0.y], [tp1.x, tp1.y], 3.8 * d_open, 3.2 * d_open, tp1.depth + 4.5, head_mask | (16 << 12), pal.tongue);
            }
            let _ = dog_ear_pts;
        } else if kind == AnimalKind::Hamster {
            for &sx in &[1.0f32, -1.0] {
                let h_ang = -clamp(if sx > 0.0 { q.ear_l.pitch } else { q.ear_r.pitch }, -0.5, 1.7) * 0.8;
                let d_ang = -0.52 - 0.5 * clamp(if sx > 0.0 { q.ear_l.splay } else { q.ear_r.splay }, -0.6, 1.0);
                let r = 7.2f32;
                let cx = sx * (15.0 - r * 0.95 * h_ang.cos() * d_ang.sin());
                let cy = 11.0 + r * 0.95 * h_ang.cos() * d_ang.cos();
                let cz = -2.0 + r * 0.95 * h_ang.sin();
                let e_dir = hx.scale(sx * 0.6).add_scaled(hy, 0.05).add_scaled(hz, 1.0).nrm(hz);
                if e_dir.dot(cam_f) > 0.05 {
                    let p_center = project(hp(cx, cy, cz).add_scaled(e_dir, 2.2));
                    let pid = PART_EAR_L + if sx > 0.0 { 0 } else { 1 };
                    push_decal(decals, &mut decal_count, [p_center.x, p_center.y], [p_center.x, p_center.y], 3.5, 3.5, p_center.depth + 4.0, (1 << pid) | (16 << 12), pal.ear);
                }
            }
        } else if kind == AnimalKind::Rabbit {
            for (ear_idx, ch) in rabbit_ear_pts.iter().enumerate() {
                let side = if ear_idx == 0 { 1.0f32 } else { -1.0f32 };
                let mask = 1u32 << (PART_EAR_L + ear_idx as u32);
                let b_ang = 0.5 * side;
                let hx_u = hx.nrm(Vec3::new(1.0, 0.0, 0.0));
                let hy_u = hy.nrm(Vec3::new(0.0, 1.0, 0.0));
                let hz_u = hz.nrm(Vec3::new(0.0, 0.0, 1.0));
                let mut prev_in: Option<(crate::math::Projected, f32)> = None;
                let n_pts = ch.len();
                for (k, &(ex, ey, ez, hw, _hh, th, a_ang, l_ang)) in ch.iter().enumerate() {
                    if k <= 1 || k + 1 >= n_pts {
                        prev_in = None;
                        continue;
                    }
                    let (ca, sa) = (a_ang.cos(), a_ang.sin());
                    let (cb, sb) = (l_ang.cos(), l_ang.sin());
                    let tq = hx_u.scale(cb).add_scaled(hy_u, sb);
                    let ma_e = hx_u.scale(sb * sa).add_scaled(hy_u, -cb * sa).add_scaled(hz_u, ca);
                    let face_n = ma_e.scale(b_ang.cos()).add_scaled(tq, b_ang.sin()).nrm(hz_u);
                    let zq = face_n.dot(cam_f);
                    if zq <= 0.02 {
                        prev_in = None;
                        continue;
                    }
                    let t_u = clamp((k as f32 - 1.0) / 11.4, 0.0, 1.0);
                    let nq = ((std::f32::consts::PI * t_u).sin().max(0.0)).powf(0.7) * 0.56 * smoothstep(0.02, 0.4, zq);
                    let pos = hp(ex, ey, ez)
                        .add_scaled(ma_e, th * b_ang.cos() * 0.9)
                        .add_scaled(tq, hw * b_ang.sin() * 0.65);
                    let q = project(pos);
                    let wr = hw * nq * 0.95;
                    if let Some((pq, pr)) = prev_in {
                        push_decal(decals, &mut decal_count, [pq.x, pq.y], [q.x, q.y], pr, wr, q.depth.max(pq.depth) + 8.0, mask | (24 << 12), pal.ear);
                    }
                    prev_in = Some((q, wr));
                }
            }
            let tp = project(solved.tail[solved.tail_n]);
            push_decal(decals, &mut decal_count, [tp.x, tp.y], [tp.x, tp.y], 5.4, 5.4, tp.depth + 8.0, (1 << PART_TAIL) | (30 << 12), pal.accent);
        }

        // Species props & breed coat markings across all 37 species
        crate::species_rig::decorate_quadruped_species(
            frame,
            &mut count,
            &mut decal_count,
            species,
            &q,
            &dims,
            &solved,
            &pal,
            &rf,
            &p_cov,
        );
    }

    let head_p = project(solved.head);
    let ear_lp = project(ear_tips[0]);
    let ear_rp = project(ear_tips[1]);
    let fl_p = project(solved.legs[0].foot);
    let fr_p = project(solved.legs[1].foot);
    let pel_p = project(solved.pelvis);
    let che_p = project(solved.chest);
    let nose_p = project(nose_world);
    let fwd = rf.dir(Vec3::new(0.0, 0.0, 1.0));
    let decals = &mut frame.decals;

    // Skeleton Bones Overlay (Show bones mode - matching xV)
    if debug_bones {
        let bl_col = srgb_rgba(0x33B5E5, 1.0);
        let br_col = srgb_rgba(0xFF5D73, 1.0);
        let tl_col = srgb_rgba(0xB07CFF, 1.0);
        let er_col = srgb_rgba(0x5FD38D, 1.0);
        let sp_col = srgb_rgba(0xEAB73C, 1.0);
        let line_flag = 0x8000_0000u32;
        let dot_flag = 0x4000_0000u32;
        let lw = (1.4 / scale.max(0.5)).max(1.1);
        let dr = (1.6 / scale.max(0.5)).max(1.2);

        let mut push_bone_chain = |pts: &[Vec3], col: [f32; 4]| {
            let projs: Vec<_> = pts.iter().map(|&p| project(p)).collect();
            for w in projs.windows(2) {
                push_decal(decals, &mut decal_count, [w[0].x, w[0].y], [w[1].x, w[1].y], lw, lw, 0.0, line_flag, col);
            }
            for pt in projs {
                push_decal(decals, &mut decal_count, [pt.x, pt.y], [pt.x, pt.y], dr, lw * 0.5, 0.0, dot_flag, col);
            }
        };
        push_bone_chain(&[solved.chest, solved.legs[0].hip, solved.legs[0].knee, solved.legs[0].paw, solved.legs[0].toe], bl_col);
        push_bone_chain(&[solved.pelvis, solved.legs[2].hip, solved.legs[2].knee, solved.legs[2].paw, solved.legs[2].toe], bl_col);
        push_bone_chain(&[solved.chest, solved.legs[1].hip, solved.legs[1].knee, solved.legs[1].paw, solved.legs[1].toe], br_col);
        push_bone_chain(&[solved.pelvis, solved.legs[3].hip, solved.legs[3].knee, solved.legs[3].paw, solved.legs[3].toe], br_col);
        let mut t_chain = vec![solved.pelvis];
        t_chain.extend_from_slice(&solved.tail[..=solved.tail_n]);
        push_bone_chain(&t_chain, tl_col);
        push_bone_chain(&[solved.head, solved.ear_l_base, ear_tips[0]], er_col);
        push_bone_chain(&[solved.head, solved.ear_r_base, ear_tips[1]], er_col);
        push_bone_chain(&[solved.pelvis, solved.mid, solved.chest, solved.neck_ctl, solved.head], sp_col);
    }

    let mut min_x = -45.0f32;
    let mut min_y = -65.0f32;
    let mut max_x = 45.0f32;
    let mut max_y = 35.0f32;
    for e in &frame.ellipsoids[..count] {
        let r = e.rad_approx + 12.0;
        min_x = min_x.min(e.cx - r).min(e.sh_cx - e.sh_r - 8.0);
        max_x = max_x.max(e.cx + r).max(e.sh_cx + e.sh_r + 8.0);
        min_y = min_y.min(e.cy - r).min(e.sh_cy - e.sh_r * SIN_E - 8.0);
        max_y = max_y.max(e.cy + r).max(e.sh_cy + e.sh_r * SIN_E + 8.0);
    }
    if q.fx.meow > 0.04 || q.fx.stars > 0.04 || q.fx.hearts > 0.04 || q.fx.zzz > 0.04 || q.fx.purr > 0.04 {
        min_x = min_x.min(head_p.x - 75.0);
        max_x = max_x.max(head_p.x + 75.0);
        min_y = min_y.min(head_p.y - 105.0);
        max_y = max_y.max(head_p.y + 30.0);
    }
    if q.fx.impact_l > 0.02 || q.fx.impact_r > 0.02 {
        min_x = min_x.min(fl_p.x - 24.0).min(fr_p.x - 24.0);
        max_x = max_x.max(fl_p.x + 24.0).max(fr_p.x + 24.0);
        min_y = min_y.min(fl_p.y - 24.0).min(fr_p.y - 24.0);
        max_y = max_y.max(fl_p.y + 24.0).max(fr_p.y + 24.0);
    }
    if ripple.is_some() {
        min_x = min_x.min(rx - 44.0);
        max_x = max_x.max(rx + 44.0);
        min_y = min_y.min(ry - 44.0);
        max_y = max_y.max(ry + 44.0);
    }

    if debug_bones {
        for d in &decals[..decal_count] {
            let r = d.r0.max(d.r1) + 4.0;
            min_x = min_x.min(d.p0[0] - r).min(d.p1[0] - r);
            max_x = max_x.max(d.p0[0] + r).max(d.p1[0] + r);
            min_y = min_y.min(d.p0[1] - r).min(d.p1[1] - r);
            max_y = max_y.max(d.p0[1] + r).max(d.p1[1] + r);
        }
    }

    let mut w_bytes = [0u8; 8];
    let raw_w = species.word().as_bytes();
    let w_n = raw_w.len().min(7);
    w_bytes[..w_n].copy_from_slice(&raw_w[..w_n]);
    w_bytes[w_n] = b'!';
    let speech_len = (w_n + 1) as u32;
    let sp_w0 = u32::from_le_bytes([w_bytes[0], w_bytes[1], w_bytes[2], w_bytes[3]]);
    let sp_w1 = u32::from_le_bytes([w_bytes[4], w_bytes[5], w_bytes[6], w_bytes[7]]);
    let suppress_quad_face = if crate::species_rig::species_suppresses_quad_skull_face(species) { 1.0 } else { 0.0 };

    frame.uniforms = GpuUniforms {
        viewport_w: vp_w,
        viewport_h: vp_h,
        anchor_x,
        anchor_y,
        scale,
        count: count as u32,
        animal_id: kind as u32,
        coat_id: (appearance.to_coat_fallback() as u32) | ((debug_bones as u32) << 8),
        outline_px: dims.outline,
        ear_melt: dims.ear_melt,
        leg_melt: 4.5 - 4.0 * smoothstep(17.0, 24.0, solved.pelvis.y - q.root.y) * (1.0 - smoothstep(0.2, 0.6, q.root.roll.abs())),
        shadow_alpha: clamp(q.shadow_alpha, 0.0, 1.0) * 0.16,
        shadow_scale: q.shadow_scale,
        root_y: q.root.y,
        root_z: q.root.z,
        decal_count: decal_count as u32,
        fur_col: pal.fur,
        rim_col: pal.rim,
        eye_col: pal.eye,
        lid_col: pal.lid,
        pupil_col: pal.pupil,
        accent_col: pal.accent,
        ear_col: pal.ear,
        nose_col: pal.nose,
        mouth_col: pal.mouth,
        tongue_col: pal.tongue,
        spin_col0: pal.spin0,
        spin_col1: pal.spin1,
        head_center: [solved.head.x, solved.head.y, solved.head.z, dims.head_scale],
        head_ax_x: [hx.x, hx.y, hx.z, 0.0],
        head_ax_y: [hy.x, hy.y, hy.z, 0.0],
        head_ax_z: [hz.x, hz.y, hz.z, 0.0],
        skull_r: [dims.skull[0], dims.skull[1], dims.skull[2], dims.eye_az],
        eye_params: [dims.eye_el, dims.eye_r, dims.eye_w, clamp(q.eyes.open, 0.0, 1.25)],
        eye_state: [
            clamp(q.eyes.look_x, -1.0, 1.0),
            clamp(q.eyes.look_y, -1.0, 1.0),
            clamp(q.eyes.happy, 0.0, 1.0),
            clamp(q.eyes.dizzy, 0.0, 1.0),
        ],
        eye_extra: [
            q.eyes.phase,
            clamp(q.mouth_open, 0.0, 1.15),
            clamp(q.spinner_alpha, 0.0, 1.0),
            q.spinner_phase,
        ],
        spin_geom: [
            dims.spin_el,
            dims.spin_r,
            if pal.has_pupil { 1.0 } else { 0.0 },
            if pal.has_stripe { 1.0 } else { 0.0 },
        ],
        fx_state: [q.fx.zzz, q.fx.hearts, q.fx.stars, q.fx.purr],
        fx_meow: [q.fx.meow, q.fx.loud, q.fx.boil, q.fx.phase],
        fx_impact: [q.fx.impact_l, q.fx.impact_r, fwd.z.atan2(fwd.x), rs],
        fx_pts: [fl_p.x, fl_p.y, fr_p.x, fr_p.y],
        fx_head_proj: [head_p.x, head_p.y, ear_lp.x, ear_lp.y],
        fx_ear_r_proj: [ear_rp.x, ear_rp.y, q.nose_wiggle, q.cheek],
        fx_ripple: [rx, ry, ripple.map_or(0.0, |r| r.2), wlen],
        pelvis_proj: [pel_p.x, pel_p.y, pel_p.depth, rp],
        chest_proj: [che_p.x, che_p.y, che_p.depth, rc],
        nose_proj: [nose_p.x, nose_p.y, nose_p.depth, wrap_angle(q.root.yaw)],
        bbox: [min_x, min_y, max_x, max_y],
        mark_col: pal.mark,
        render_opts: [
            if appearance.shading { 1.0 } else { 0.0 },
            species as u8 as f32,
            0.0,
            suppress_quad_face,
        ],
        speech_packed: [sp_w0, sp_w1, speech_len, 0],
    };
}

/// Fast visual state hash for eliding redundant GPU/CPU renders on unchanged or sub-1/64px frames.
pub fn scene_signature(
    frame: Option<&GpuFrame>,
    dot_geom: Option<[f32; 8]>,
    yarn: Option<&crate::yarn::GpuYarnUniforms>,
) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    #[inline]
    fn mix(h: &mut u64, v: u64) {
        *h ^= v;
        *h = h.wrapping_mul(0x100000001b3);
    }
    #[inline]
    fn qf(v: f32) -> u64 {
        (v * 64.0).round() as i64 as u64
    }

    if let Some(f) = frame {
        let u = &f.uniforms;
        mix(&mut h, qf(u.viewport_w));
        mix(&mut h, qf(u.viewport_h));
        mix(&mut h, qf(u.anchor_x));
        mix(&mut h, qf(u.anchor_y));
        mix(&mut h, qf(u.scale));
        mix(&mut h, ((u.animal_id as u64) << 32) | (u.coat_id as u64));
        mix(&mut h, ((u.render_opts[1] as u64) << 16) | ((u.render_opts[0] as u64) << 1) | (u.decal_count as u64));
        for v in [
            u.fur_col[0], u.fur_col[1], u.fur_col[2],
            u.eye_col[0], u.eye_col[1], u.eye_col[2],
            u.mark_col[0], u.mark_col[1], u.mark_col[2],
        ] {
            mix(&mut h, qf(v));
        }
        mix(&mut h, ((u.count as u64) << 32) | (u.decal_count as u64));
        for v in [
            u.shadow_alpha, u.shadow_scale, u.root_y, u.root_z,
            u.eye_params[3], u.eye_state[0], u.eye_state[1], u.eye_state[2], u.eye_state[3],
            u.eye_extra[0], u.eye_extra[1], u.eye_extra[2], u.eye_extra[3],
            u.fx_state[0], u.fx_state[1], u.fx_state[2], u.fx_state[3],
            u.fx_meow[0], u.fx_meow[1], u.fx_meow[3],
            u.fx_impact[0], u.fx_impact[1], u.fx_ripple[2],
            u.nose_proj[3],
        ] {
            mix(&mut h, qf(v));
        }
        let n = (u.count as usize).min(MAX_ELLIPSOIDS);
        for e in &f.ellipsoids[..n] {
            mix(&mut h, qf(e.cx));
            mix(&mut h, qf(e.cy));
            mix(&mut h, qf(e.rad_approx));
            mix(&mut h, (e.inv_xx * 256.0).round() as i64 as u64);
            mix(&mut h, (e.inv_yy * 256.0).round() as i64 as u64);
        }
    }
    if let Some(d) = dot_geom {
        for v in d {
            mix(&mut h, qf(v));
        }
    }
    if let Some(y) = yarn {
        for v in [
            y.center_x, y.center_y, y.radius, y.ground_y, y.ball_y,
            y.mat_row0[0], y.mat_row0[1], y.mat_row1[0], y.mat_row1[1],
        ] {
            mix(&mut h, qf(v));
        }
        mix(&mut h, y.tail_count as u64);
        let tc = (y.tail_count as usize).min(y.tail_pts.len());
        for pt in &y.tail_pts[..tc] {
            mix(&mut h, qf(pt[0]));
            mix(&mut h, qf(pt[1]));
        }
    }
    h
}
