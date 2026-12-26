use crate::controller::ControllerOutput;
use crate::math::{clamp, COS_E, SIN_E};

pub const YARN_TAIL_LEN: usize = 15;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuYarnUniforms {
    pub vp_w: f32,
    pub vp_h: f32,
    pub center_x: f32,
    pub center_y: f32,
    pub radius: f32,
    pub ground_y: f32,
    pub ball_y: f32,
    pub tail_count: u32,
    pub mat_row0: [f32; 4],
    pub mat_row1: [f32; 4],
    pub mat_row2: [f32; 4],
    pub tail_pts: [[f32; 4]; YARN_TAIL_LEN], // x, y (projected), 0, 0
}

pub struct YarnBall {
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub vx: f32,
    pub vz: f32,
    pub vy: f32,
    pub r: f32,
    pub mat: [f32; 9],
    pub tail: [(f32, f32); YARN_TAIL_LEN],
    bounds: (f32, f32, f32, f32), // x0, x1, z0, z1
    init: bool,
}

impl YarnBall {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            z: 0.0,
            y: 0.0,
            vx: 0.0,
            vz: 0.0,
            vy: 0.0,
            r: 20.0,
            mat: [0.8, 0.36, 0.48, -0.6, 0.48, 0.64, 0.0, -0.8, 0.6],
            tail: [(0.0, 0.0); YARN_TAIL_LEN],
            bounds: (0.0, 1200.0, 0.0, 2000.0),
            init: false,
        }
    }

    pub fn set_bounds(&mut self, x0: f32, w: f32, y0: f32, y1: f32, scale: f32, reset: bool) {
        self.r = 17.0 * scale;
        if reset {
            self.init = false;
            self.vx = 0.0;
            self.vz = 0.0;
            self.vy = 0.0;
            self.y = 0.0;
        }
        let k = self.r + 8.0;
        self.bounds = (
            x0 + k,
            x0 + w - k - self.r * 0.4,
            (y0 + k * 1.2) / SIN_E,
            (y1 - self.r * 0.6) / SIN_E,
        );
        if !self.init {
            self.init = true;
            self.x = x0 + w * 0.74;
            self.z = (y0 + (y1 - y0) * 0.78) / SIN_E;
            for (i, pt) in self.tail.iter_mut().enumerate() {
                let fi = i as f32;
                *pt = (
                    self.x + self.r * 0.2 + fi * self.r * 0.2,
                    self.z + self.r * 0.5 + (fi * 0.62).sin() * self.r * 0.42,
                );
            }
        }
        self.x = clamp(self.x, self.bounds.0, self.bounds.1.max(self.bounds.0));
        self.z = clamp(self.z, self.bounds.2, self.bounds.3.max(self.bounds.2));
    }

    pub fn center_2d(&self) -> (f32, f32) {
        (self.x, self.z * SIN_E - (self.y + self.r) * crate::math::COS_E)
    }

    pub fn roll_rot(&mut self, dx: f32, dz: f32) {
        let u = dx.hypot(dz);
        if u < 1e-4 {
            return;
        }
        let ang = u / self.r;
        let ax = dz / u;
        let az = -dx / u;
        let c = ang.cos();
        let s = ang.sin();
        let t = 1.0 - c;
        let b = [
            t * ax * ax + c,
            -s * az,
            t * ax * az,
            s * az,
            c,
            -s * ax,
            t * ax * az,
            s * ax,
            t * az * az + c,
        ];
        let mut res = [0.0f32; 9];
        for r in 0..3 {
            for col in 0..3 {
                res[r * 3 + col] =
                    b[r * 3] * self.mat[col] + b[r * 3 + 1] * self.mat[3 + col] + b[r * 3 + 2] * self.mat[6 + col];
            }
        }
        self.mat = res;
    }

    pub fn push(&mut self, dvx: f32, dvz: f32, dvy: f32) {
        self.vx += dvx;
        self.vz += dvz;
        self.vy = self.vy.max(dvy);
        let spd = self.vx.hypot(self.vz);
        if spd > 1500.0 {
            self.vx *= 1500.0 / spd;
            self.vz *= 1500.0 / spd;
        }
    }

    pub fn carry(&mut self, nx: f32, nz: f32, dt: f32) {
        let dx = nx - self.x;
        let dz = nz - self.z;
        let u = 1.0 - (-dt / 0.06).exp();
        let inv = 1.0 / dt.max(0.004);
        self.x = nx;
        self.z = nz;
        self.y = 0.0;
        self.vy = 0.0;
        self.roll_rot(dx, dz);
        self.vx += (dx * inv - self.vx) * u;
        self.vz += (dz * inv - self.vz) * u;
    }

    pub fn interact_with_pet(
        &mut self,
        out: &ControllerOutput,
        prev_cat_pos: &mut Option<(f32, f32)>,
        held: bool,
        dt: f32,
    ) {
        if let Some(hit) = out.hit {
            let dx = self.x - hit.x;
            let dz = self.z - hit.y / SIN_E;
            if dx.hypot(dz) <= self.r + 28.0 * out.scale {
                let b = out.pose.root.yaw;
                let ix = b.sin() + dx * 0.1;
                let iz = b.cos() + dz * 0.1;
                let il = ix.hypot(iz).max(1.0);
                self.vx *= 0.2;
                self.vz *= 0.2;
                self.push(ix / il * 820.0, iz / il * 820.0, 210.0);
            }
        }
        if held {
            let g = out.grip.map_or(0.0, |gr| gr.g);
            let hx = out.hotspot_x;
            let hy = out.hotspot_y + self.r * COS_E;
            let gx = out.grip.map_or(0.0, |gr| gr.x + out.pose.root.yaw.sin() * self.r * 0.85);
            let gy = out.grip.map_or(0.0, |gr| gr.y + out.pose.root.yaw.cos() * self.r * 0.85 * SIN_E);
            self.carry(
                self.x + ((hx + (gx - hx) * g) - self.x) * 0.55,
                self.z + ((hy + (gy - hy) * g) / SIN_E - self.z) * 0.55,
                dt,
            );
            *prev_cat_pos = None;
        } else {
            let yaw = out.pose.root.yaw;
            let cp = out.y / SIN_E;
            let tx = out.x + yaw.sin() * 6.0 * out.scale;
            let tz = cp + yaw.cos() * 6.0 * out.scale;
            let (cvx, cvz) = prev_cat_pos.map_or((0.0, 0.0), |(px, pz)| ((out.x - px) / dt, (cp - pz) / dt));
            *prev_cat_pos = Some((out.x, cp));
            if self.y <= self.r * 1.5 {
                let dx = self.x - tx;
                let dz = self.z - tz;
                let dist = dx.hypot(dz).max(1.0);
                let min_d = 13.0 * out.scale + self.r;
                if dist < min_d {
                    let ex = dx / dist;
                    let ez = dz / dist;
                    let rel = (cvx - self.vx) * ex + (cvz - self.vz) * ez;
                    self.x += ex * (min_d - dist);
                    self.z += ez * (min_d - dist);
                    if rel > 0.0 {
                        self.push(ex * rel * 1.12, ez * rel * 1.12, if rel > 500.0 { 90.0 } else { 0.0 });
                    }
                }
            }
        }
        self.step(dt, held);
    }

    pub fn release_throw(&mut self) {
        let spd = self.vx.hypot(self.vz);
        let cap = if spd < 60.0 { 0.0 } else { (1100.0 / spd).min(1.0) };
        self.vx *= cap;
        self.vz *= cap;
    }

    pub fn step(&mut self, dt: f32, held: bool) {
        let (x0, x1, z0, z1) = self.bounds;
        let m = 1.0 - (-dt / 0.09).exp();
        if !held {
            for (val, v, lo, hi) in [
                (&mut self.x, &mut self.vx, x0, x1),
                (&mut self.z, &mut self.vz, z0, z1),
            ] {
                let fix = if *val < lo {
                    lo - *val
                } else if *val > hi {
                    hi - *val
                } else {
                    0.0
                };
                if fix != 0.0 {
                    *val += if fix.abs() < 0.5 { fix } else { fix * m };
                    *v = 0.0;
                }
            }
        }
        let spd = if held { 0.0 } else { self.vx.hypot(self.vz) };
        if spd > 0.0 {
            let next_spd = (spd * (-1.05 * dt).exp() - 46.0 * dt).max(0.0);
            let k = next_spd / spd;
            self.vx *= k;
            self.vz *= k;
            let dx = self.vx * dt;
            let dz = self.vz * dt;
            self.x += dx;
            self.z += dz;
            self.roll_rot(dx, dz);
            if self.x < x0 && self.vx < 0.0 {
                self.x = x0;
                self.vx = self.vx.abs() * 0.72;
            }
            if self.x > x1 && self.vx > 0.0 {
                self.x = x1;
                self.vx = -self.vx.abs() * 0.72;
            }
            if self.z < z0 && self.vz < 0.0 {
                self.z = z0;
                self.vz = self.vz.abs() * 0.72;
            }
            if self.z > z1 && self.vz > 0.0 {
                self.z = z1;
                self.vz = -self.vz.abs() * 0.72;
            }
        }
        if self.y > 0.0 || self.vy > 0.0 {
            self.vy -= 1500.0 * dt;
            self.y += self.vy * dt;
            if self.y <= 0.0 {
                self.y = 0.0;
                self.vy = if self.vy < -90.0 { -self.vy * 0.42 } else { 0.0 };
            }
        }
        let mut px = self.x;
        let mut pz = self.z;
        let mut seg = self.r * 0.55;
        for (i, pt) in self.tail.iter_mut().enumerate() {
            let dx = pt.0 - px;
            let dz = pt.1 - pz;
            let len = dx.hypot(dz).max(1.0);
            if len > seg {
                let ux = dx / len;
                let uz = dz / len;
                let h = (len - seg).min(seg) * 0.5 * (i as f32 * 0.75).sin();
                pt.0 = px + ux * seg - uz * h;
                pt.1 = pz + uz * seg + ux * h;
            }
            px = pt.0;
            pz = pt.1;
            seg = self.r * 0.24;
        }
    }

    pub fn pack_uniforms(&self, vp_w: f32, vp_h: f32, origin_x: f32, origin_y: f32) -> GpuYarnUniforms {
        let (cx, cy) = self.center_2d();
        let mut pts = [[0.0f32; 4]; YARN_TAIL_LEN];
        for (i, (tx, tz)) in self.tail.iter().enumerate() {
            pts[i] = [*tx - origin_x, *tz * SIN_E - 1.5 - origin_y, 0.0, 0.0];
        }
        GpuYarnUniforms {
            vp_w,
            vp_h,
            center_x: cx - origin_x,
            center_y: cy - origin_y,
            radius: self.r,
            ground_y: self.z * SIN_E - origin_y,
            ball_y: self.y,
            tail_count: YARN_TAIL_LEN as u32,
            mat_row0: [self.mat[0], self.mat[1], self.mat[2], 0.0],
            mat_row1: [self.mat[3], self.mat[4], self.mat[5], 0.0],
            mat_row2: [self.mat[6], self.mat[7], self.mat[8], 0.0],
            tail_pts: pts,
        }
    }
}
