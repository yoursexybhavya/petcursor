#![allow(dead_code)]

use crate::math::{clamp, frac, mix, smoothstep, COS_E, SIN_E, TAU};
use std::f32::consts::PI;
use crate::rig::{GpuDecalSeg, GpuEllipsoid, GpuFrame, GpuUniforms, MAX_DECALS, MAX_ELLIPSOIDS};
use crate::yarn::GpuYarnUniforms;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GpuDotUniforms {
    pub geom: [f32; 4], // cx, cy, radius, border (in viewport points)
    pub opts: [f32; 4], // alpha, press_scale, shadow_a, 0
}

pub fn pet_tight_rect(frame: &GpuFrame, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let u = &frame.uniforms;
    let pad = 8.0 * u.scale.max(0.5);
    let x0 = (u.anchor_x + u.bbox[0] * u.scale - pad).floor().max(0.0);
    let y0 = (u.anchor_y + u.bbox[1] * u.scale - pad).floor().max(0.0);
    let x1 = (u.anchor_x + u.bbox[2] * u.scale + pad).ceil().min(vp_w);
    let y1 = (u.anchor_y + u.bbox[3] * u.scale + pad).ceil().min(vp_h);
    [x0, y0, x1.max(x0), y1.max(y0)]
}

pub fn yarn_tight_rect(y: &GpuYarnUniforms, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let mut x0 = y.center_x - y.radius * 2.2;
    let mut x1 = y.center_x + y.radius * 2.2;
    let mut y0 = y.center_y - y.radius * 2.2;
    let mut y1 = y.center_y + y.radius * 2.2;
    let n = (y.tail_count as usize).min(15);
    for pt in &y.tail_pts[..n] {
        x0 = x0.min(pt[0] - 12.0);
        x1 = x1.max(pt[0] + 12.0);
        y0 = y0.min(pt[1] - 12.0);
        y1 = y1.max(pt[1] + 12.0);
    }
    [
        x0.floor().max(0.0),
        y0.floor().max(0.0),
        x1.ceil().min(vp_w).max(x0),
        y1.ceil().min(vp_h).max(y0),
    ]
}

pub fn dot_tight_rect(d: &GpuDotUniforms, vp_w: f32, vp_h: f32) -> [f32; 4] {
    let r = d.geom[2] * d.opts[1] + d.geom[3] + 6.0;
    let x0 = (d.geom[0] - r).floor().max(0.0);
    let y0 = (d.geom[1] - r).floor().max(0.0);
    let x1 = (d.geom[0] + r).ceil().min(vp_w);
    let y1 = (d.geom[1] + r).ceil().min(vp_h);
    [x0, y0, x1.max(x0), y1.max(y0)]
}

#[derive(Copy, Clone, Default)]
struct Rgba {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
}

impl Rgba {
    #[inline]
    const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[inline]
    fn over(self, src: Rgba) -> Self {
        let sa = clamp(src.a, 0.0, 1.0);
        if sa <= 1e-4 {
            return self;
        }
        let a = sa + self.a * (1.0 - sa);
        if a < 1e-5 {
            return Rgba::default();
        }
        let inv = 1.0 / a;
        let k = self.a * (1.0 - sa);
        Self {
            r: (src.r * sa + self.r * k) * inv,
            g: (src.g * sa + self.g * k) * inv,
            b: (src.b * sa + self.b * k) * inv,
            a,
        }
    }
}

#[inline]
fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = clamp(t, 0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

#[inline]
fn rgb4(v: [f32; 4]) -> [f32; 3] {
    [v[0], v[1], v[2]]
}

#[inline]
fn smin_quad(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

#[inline]
fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let denom = (bax * bax + bay * bay).max(1e-6);
    let h = clamp((pax * bax + pay * bay) / denom, 0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h)
}

#[inline]
fn sd_heart(x: f32, y: f32) -> f32 {
    let ax = x.abs();
    let py = -y + 0.5;
    if py + ax > 1.0 {
        return (ax - 0.25).hypot(py - 0.75) - 0.35355339;
    }
    let d1 = ax * ax + (py - 1.0) * (py - 1.0);
    let m = 0.5 * (ax + py).max(0.0);
    let d2 = (ax - m) * (ax - m) + (py - m) * (py - m);
    d1.min(d2).sqrt() * if ax >= py { 1.0 } else { -1.0 }
}

#[inline]
fn sd_star5(x: f32, y: f32, r: f32, rf: f32) -> f32 {
    let k1x = 0.809017f32;
    let k1y = -0.58778524f32;
    let k2x = -k1x;
    let k2y = k1y;
    let mut px = x.abs();
    let mut py = -y;
    let d1 = (k1x * px + k1y * py).max(0.0);
    px -= 2.0 * d1 * k1x;
    py -= 2.0 * d1 * k1y;
    let d2 = (k2x * px + k2y * py).max(0.0);
    px -= 2.0 * d2 * k2x;
    py -= 2.0 * d2 * k2y;
    px = px.abs();
    py -= r;
    let bax = rf * (-k1y);
    let bay = rf * k1x - 1.0;
    let h = clamp((px * bax + py * bay) / (bax * bax + bay * bay), 0.0, r);
    (px - bax * h).hypot(py - bay * h) * if py * bax - px * bay >= 0.0 { 1.0 } else { -1.0 }
}

#[inline]
fn sd_triangle(px: f32, py: f32, p0: [f32; 2], p1: [f32; 2], p2: [f32; 2]) -> f32 {
    let e0 = [p1[0] - p0[0], p1[1] - p0[1]];
    let e1 = [p2[0] - p1[0], p2[1] - p1[1]];
    let e2 = [p0[0] - p2[0], p0[1] - p2[1]];
    let v0 = [px - p0[0], py - p0[1]];
    let v1 = [px - p1[0], py - p1[1]];
    let v2 = [px - p2[0], py - p2[1]];
    let q = |v: [f32; 2], e: [f32; 2]| -> [f32; 2] {
        let t = clamp((v[0] * e[0] + v[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-6), 0.0, 1.0);
        [v[0] - e[0] * t, v[1] - e[1] * t]
    };
    let pq0 = q(v0, e0);
    let pq1 = q(v1, e1);
    let pq2 = q(v2, e2);
    let s = if e0[0] * e2[1] - e0[1] * e2[0] >= 0.0 { 1.0 } else { -1.0 };
    let mut best_d = pq0[0] * pq0[0] + pq0[1] * pq0[1];
    let mut best_s = s * (v0[0] * e0[1] - v0[1] * e0[0]);
    for (pq, v, e) in [(pq1, v1, e1), (pq2, v2, e2)] {
        let dd = pq[0] * pq[0] + pq[1] * pq[1];
        let ss = s * (v[0] * e[1] - v[1] * e[0]);
        if dd < best_d {
            best_d = dd;
        }
        if ss < best_s {
            best_s = ss;
        }
    }
    -best_d.sqrt() * if best_s >= 0.0 { 1.0 } else { -1.0 }
}

#[inline]
fn hash11(n: f32) -> f32 {
    let f = (n * 127.1 + 3.7).sin() * 43758.5453;
    frac(f) * 2.0 - 1.0
}

fn sd_glyph(ch: u8, px: f32, py: f32, idx: f32, boil: f32) -> f32 {
    let mut d = 1e5f32;
    let seg = |ax: f32, ay: f32, bx: f32, by: f32, k: f32| -> f32 {
        let jx = hash11(idx * 40.0 + boil + k) * 0.032;
        let jy = hash11(idx * 40.0 + boil + k + 0.5) * 0.032;
        sd_segment(px, py, ax + jx, ay + jy, bx - jx, by - jy)
    };
    match ch {
        b'M' => {
            d = d.min(seg(0.04, 1.0, 0.14, 0.02, 1.0));
            d = d.min(seg(0.14, 0.02, 0.50, 0.65, 2.0));
            d = d.min(seg(0.50, 0.65, 0.86, 0.0, 3.0));
            d = d.min(seg(0.86, 0.0, 0.96, 0.98, 4.0));
        }
        b'E' => {
            d = d.min(seg(0.90, 0.05, 0.12, 0.06, 1.0));
            d = d.min(seg(0.12, 0.06, 0.10, 0.95, 2.0));
            d = d.min(seg(0.10, 0.95, 0.92, 0.93, 3.0));
            d = d.min(seg(0.11, 0.50, 0.76, 0.48, 4.0));
        }
        b'O' => {
            let qx = (px - 0.5) / 0.43;
            let qy = (py - 0.5) / 0.48;
            d = ((qx.hypot(qy) - 1.0) * 0.44).abs();
        }
        b'W' => {
            d = d.min(seg(0.04, 0.04, 0.24, 0.98, 1.0));
            d = d.min(seg(0.24, 0.98, 0.50, 0.28, 2.0));
            d = d.min(seg(0.50, 0.28, 0.76, 0.97, 3.0));
            d = d.min(seg(0.76, 0.97, 0.96, 0.02, 4.0));
        }
        b'!' => {
            d = d.min(seg(0.51, 0.02, 0.49, 0.56, 1.0));
            d = d.min((px - 0.49).hypot(py - 0.94));
        }
        b'F' => {
            d = d.min(seg(0.88, 0.05, 0.15, 0.05, 1.0));
            d = d.min(seg(0.15, 0.05, 0.15, 0.98, 2.0));
            d = d.min(seg(0.15, 0.50, 0.75, 0.50, 3.0));
        }
        b'A' => {
            d = d.min(seg(0.05, 0.98, 0.50, 0.02, 1.0));
            d = d.min(seg(0.50, 0.02, 0.95, 0.98, 2.0));
            d = d.min(seg(0.25, 0.64, 0.75, 0.64, 3.0));
        }
        b'R' => {
            d = d.min(seg(0.15, 0.98, 0.15, 0.02, 1.0));
            d = d.min(seg(0.15, 0.02, 0.75, 0.15, 2.0));
            d = d.min(seg(0.75, 0.15, 0.75, 0.45, 3.0));
            d = d.min(seg(0.75, 0.45, 0.15, 0.52, 4.0));
            d = d.min(seg(0.42, 0.52, 0.90, 0.98, 5.0));
        }
        b'S' => {
            d = d.min(seg(0.85, 0.12, 0.40, 0.03, 1.0));
            d = d.min(seg(0.40, 0.03, 0.15, 0.28, 2.0));
            d = d.min(seg(0.15, 0.28, 0.85, 0.72, 3.0));
            d = d.min(seg(0.85, 0.72, 0.55, 0.97, 4.0));
            d = d.min(seg(0.55, 0.97, 0.10, 0.85, 5.0));
        }
        b'Q' => {
            let qx = (px - 0.5) / 0.42;
            let qy = (py - 0.5) / 0.48;
            d = ((qx.hypot(qy) - 1.0) * 0.44).abs().min(seg(0.55, 0.65, 0.95, 1.02, 2.0));
        }
        b'U' => {
            d = d.min(seg(0.12, 0.02, 0.18, 0.85, 1.0));
            d = d.min(seg(0.18, 0.85, 0.50, 0.98, 2.0));
            d = d.min(seg(0.50, 0.98, 0.82, 0.85, 3.0));
            d = d.min(seg(0.82, 0.85, 0.88, 0.02, 4.0));
        }
        b'K' => {
            d = d.min(seg(0.15, 0.02, 0.15, 0.98, 1.0));
            d = d.min(seg(0.88, 0.02, 0.18, 0.54, 2.0));
            d = d.min(seg(0.38, 0.42, 0.90, 0.98, 3.0));
        }
        b'T' => {
            d = d.min(seg(0.05, 0.05, 0.95, 0.05, 1.0));
            d = d.min(seg(0.50, 0.05, 0.50, 0.98, 2.0));
        }
        b'H' => {
            d = d.min(seg(0.15, 0.02, 0.15, 0.98, 1.0));
            d = d.min(seg(0.85, 0.02, 0.85, 0.98, 2.0));
            d = d.min(seg(0.15, 0.50, 0.85, 0.50, 3.0));
        }
        b'P' => {
            d = d.min(seg(0.15, 0.98, 0.15, 0.02, 1.0));
            d = d.min(seg(0.15, 0.05, 0.80, 0.12, 2.0));
            d = d.min(seg(0.80, 0.12, 0.80, 0.45, 3.0));
            d = d.min(seg(0.80, 0.45, 0.15, 0.54, 4.0));
        }
        b'B' => {
            d = d.min(seg(0.16, 0.02, 0.16, 0.98, 1.0));
            d = d.min(seg(0.16, 0.04, 0.76, 0.14, 2.0));
            d = d.min(seg(0.76, 0.14, 0.72, 0.44, 3.0));
            d = d.min(seg(0.72, 0.44, 0.16, 0.48, 4.0));
            d = d.min(seg(0.74, 0.49, 0.86, 0.72, 5.0));
            d = d.min(seg(0.86, 0.72, 0.76, 0.96, 6.0));
            d = d.min(seg(0.76, 0.96, 0.16, 0.98, 7.0));
        }
        b'C' => {
            d = d.min(seg(0.86, 0.14, 0.48, 0.03, 1.0));
            d = d.min(seg(0.48, 0.03, 0.16, 0.28, 2.0));
            d = d.min(seg(0.16, 0.28, 0.16, 0.74, 3.0));
            d = d.min(seg(0.16, 0.74, 0.48, 0.97, 4.0));
            d = d.min(seg(0.48, 0.97, 0.86, 0.86, 5.0));
        }
        b'D' => {
            d = d.min(seg(0.16, 0.02, 0.16, 0.98, 1.0));
            d = d.min(seg(0.16, 0.04, 0.78, 0.20, 2.0));
            d = d.min(seg(0.78, 0.20, 0.84, 0.50, 3.0));
            d = d.min(seg(0.84, 0.50, 0.78, 0.80, 4.0));
            d = d.min(seg(0.78, 0.80, 0.16, 0.96, 5.0));
        }
        b'G' => {
            d = d.min(seg(0.86, 0.14, 0.48, 0.03, 1.0));
            d = d.min(seg(0.48, 0.03, 0.16, 0.30, 2.0));
            d = d.min(seg(0.16, 0.30, 0.16, 0.74, 3.0));
            d = d.min(seg(0.16, 0.74, 0.52, 0.97, 4.0));
            d = d.min(seg(0.52, 0.97, 0.86, 0.82, 5.0));
            d = d.min(seg(0.86, 0.82, 0.86, 0.52, 6.0));
            d = d.min(seg(0.86, 0.52, 0.50, 0.52, 7.0));
        }
        b'I' => {
            d = d.min(seg(0.24, 0.05, 0.76, 0.05, 1.0));
            d = d.min(seg(0.50, 0.05, 0.50, 0.96, 2.0));
            d = d.min(seg(0.24, 0.96, 0.76, 0.96, 3.0));
        }
        b'J' => {
            d = d.min(seg(0.78, 0.04, 0.76, 0.80, 1.0));
            d = d.min(seg(0.76, 0.80, 0.46, 0.97, 2.0));
            d = d.min(seg(0.46, 0.97, 0.18, 0.78, 3.0));
        }
        b'L' => {
            d = d.min(seg(0.18, 0.02, 0.18, 0.96, 1.0));
            d = d.min(seg(0.18, 0.96, 0.88, 0.94, 2.0));
        }
        b'N' => {
            d = d.min(seg(0.14, 0.98, 0.14, 0.02, 1.0));
            d = d.min(seg(0.14, 0.02, 0.86, 0.98, 2.0));
            d = d.min(seg(0.86, 0.98, 0.86, 0.02, 3.0));
        }
        b'V' => {
            d = d.min(seg(0.08, 0.04, 0.50, 0.98, 1.0));
            d = d.min(seg(0.50, 0.98, 0.92, 0.04, 2.0));
        }
        b'X' => {
            d = d.min(seg(0.12, 0.04, 0.88, 0.96, 1.0));
            d = d.min(seg(0.88, 0.04, 0.12, 0.96, 2.0));
        }
        b'Y' => {
            d = d.min(seg(0.08, 0.04, 0.50, 0.50, 1.0));
            d = d.min(seg(0.92, 0.04, 0.50, 0.50, 2.0));
            d = d.min(seg(0.50, 0.50, 0.50, 0.98, 3.0));
        }
        b'Z' => {
            d = d.min(seg(0.12, 0.05, 0.88, 0.05, 1.0));
            d = d.min(seg(0.88, 0.05, 0.12, 0.95, 2.0));
            d = d.min(seg(0.12, 0.95, 0.88, 0.95, 3.0));
        }
        _ => {}
    }
    d
}

#[derive(Copy, Clone)]
struct CovSqrt {
    sx: f32,
    sy: f32,
    sz: f32,
}

#[inline]
fn cov_sqrt_from_inv(ixx: f32, ixy: f32, iyy: f32) -> CovSqrt {
    let det_inv = (ixx * iyy - ixy * ixy).max(1e-12);
    let cxx = iyy / det_inv;
    let cxy = -ixy / det_inv;
    let cyy = ixx / det_inv;
    let det_c = (cxx * cyy - cxy * cxy).max(1e-10);
    let sc = det_c.sqrt();
    let tr = (cxx + cyy + 2.0 * sc).max(1e-6).sqrt();
    CovSqrt {
        sx: (cxx + sc) / tr,
        sy: cxy / tr,
        sz: (cyy + sc) / tr,
    }
}

#[inline]
fn ellipse_sdf(px: f32, py: f32, e: &GpuEllipsoid, out_depth: &mut f32, out_nxy: &mut [f32; 2]) -> f32 {
    let dx = px - e.cx;
    let dy = py - e.cy;
    let q = dx * dx * e.inv_xx + 2.0 * dx * dy * e.inv_xy + dy * dy * e.inv_yy;
    let gx = e.inv_xx * dx + e.inv_xy * dy;
    let gy = e.inv_xy * dx + e.inv_yy * dy;
    let g = (gx * gx + gy * gy).sqrt();
    if q < 1.0 {
        let cand = e.depth + e.grad_x * dx + e.grad_y * dy + ((1.0 - q) * e.thick_sq).max(0.0).sqrt();
        if cand > *out_depth {
            *out_depth = cand;
            let rf = q.max(0.0).sqrt();
            if g > 1e-5 {
                *out_nxy = [(gx / g) * rf, (gy / g) * rf];
            } else {
                *out_nxy = [0.0, 0.0];
            }
        }
    }
    let sq = q.max(1e-6).sqrt();
    if q > 1e-5 { (sq - 1.0) * sq / g.max(1e-5) } else { -e.rad_approx }
}

#[inline]
fn eval_s_hull(
    px: f32,
    py: f32,
    c0x: f32,
    c0y: f32,
    c1x: f32,
    c1y: f32,
    s0: CovSqrt,
    s1: CovSqrt,
    t: f32,
) -> (f32, f32, f32, f32) {
    let cx = c0x + (c1x - c0x) * t;
    let cy = c0y + (c1y - c0y) * t;
    let sx = s0.sx + (s1.sx - s0.sx) * t;
    let sy = s0.sy + (s1.sy - s0.sy) * t;
    let sz = s0.sz + (s1.sz - s0.sz) * t;
    let det_s = (sx * sz - sy * sy).max(1e-7);
    let inv_s = 1.0 / det_s;
    let dx = px - cx;
    let dy = py - cy;
    let ux = (sz * dx - sy * dy) * inv_s;
    let uy = (-sy * dx + sx * dy) * inv_s;
    let gx = (sz * ux - sy * uy) * inv_s;
    let gy = (-sy * ux + sx * uy) * inv_s;
    let q = ux * ux + uy * uy;
    let sq = q.max(1e-6).sqrt();
    let sd = if q > 1e-5 { (sq - 1.0) * sq / gx.hypot(gy).max(1e-5) } else { -det_s.sqrt() };
    (sd, q, dx, dy)
}

#[inline]
fn chain_hull_sdf(
    px: f32,
    py: f32,
    e0: &GpuEllipsoid,
    s0: CovSqrt,
    e1: &GpuEllipsoid,
    s1: CovSqrt,
    out_depth: &mut f32,
    out_nxy: &mut [f32; 2],
) -> f32 {
    let dcx = e1.cx - e0.cx;
    let dcy = e1.cy - e0.cy;
    let d2 = dcx * dcx + dcy * dcy;
    if d2 < 1e-4 {
        return 100.0;
    }
    let t0 = clamp(((px - e0.cx) * dcx + (py - e0.cy) * dcy) / d2, 0.0, 1.0);
    let mut best_sd = 1e5f32;
    let mut best_t = t0;
    let mut best_q = 2.0f32;
    let mut best_dx = 0.0f32;
    let mut best_dy = 0.0f32;

    for k in -2..=2 {
        let tk = clamp(t0 + k as f32 * 0.16, 0.0, 1.0);
        let (sdk, qk, dx, dy) = eval_s_hull(px, py, e0.cx, e0.cy, e1.cx, e1.cy, s0, s1, tk);
        if sdk < best_sd {
            best_sd = sdk;
            best_t = tk;
            best_q = qk;
            best_dx = dx;
            best_dy = dy;
        }
    }
    for step in [0.07f32, 0.035] {
        for dir in [-1.0f32, 1.0] {
            let tn = clamp(best_t + dir * step, 0.0, 1.0);
            let (sdn, qn, dx, dy) = eval_s_hull(px, py, e0.cx, e0.cy, e1.cx, e1.cy, s0, s1, tn);
            if sdn < best_sd {
                best_sd = sdn;
                best_t = tn;
                best_q = qn;
                best_dx = dx;
                best_dy = dy;
            }
        }
    }
    if best_q < 1.0 {
        let z_t = e0.depth + (e1.depth - e0.depth) * best_t;
        let gx_t = e0.grad_x + (e1.grad_x - e0.grad_x) * best_t;
        let gy_t = e0.grad_y + (e1.grad_y - e0.grad_y) * best_t;
        let th_t = e0.thick_sq + (e1.thick_sq - e0.thick_sq) * best_t;
        let cand = z_t + gx_t * best_dx + gy_t * best_dy + ((1.0 - best_q) * th_t).max(0.0).sqrt();
        if cand > *out_depth {
            *out_depth = cand;
            let sx = s0.sx + (s1.sx - s0.sx) * best_t;
            let sy = s0.sy + (s1.sy - s0.sy) * best_t;
            let sz = s0.sz + (s1.sz - s0.sz) * best_t;
            let inv_s = 1.0 / (sx * sz - sy * sy).max(1e-7);
            let ux = (sz * best_dx - sy * best_dy) * inv_s;
            let uy = (-sy * best_dx + sx * best_dy) * inv_s;
            let gvx = (sz * ux - sy * uy) * inv_s;
            let gvy = (-sy * ux + sx * uy) * inv_s;
            let gl = gvx.hypot(gvy);
            let rf = best_q.max(0.0).sqrt();
            *out_nxy = if gl > 1e-5 { [(gvx / gl) * rf, (gvy / gl) * rf] } else { [0.0, 0.0] };
        }
    }
    best_sd
}

#[derive(Copy, Clone)]
struct DecalFrame {
    p0: [f32; 3],
    i1: [f32; 3],
    i2: [f32; 3],
    front_f: f32,
    valid: bool,
}

fn make_decal(u: &GpuUniforms, az: f32, el: f32) -> DecalFrame {
    let r = [u.skull_r[0], u.skull_r[1], u.skull_r[2]];
    let ca = az.cos();
    let sa = az.sin();
    let ce = el.cos();
    let se = el.sin();
    let dir = [sa * ce, se, ca * ce];
    let nrm2 = (dir[0] / r[0]).powi(2) + (dir[1] / r[1]).powi(2) + (dir[2] / r[2]).powi(2);
    let inv_n = 1.0 / nrm2.max(1e-8).sqrt();
    let p0 = [dir[0] * inv_n, dir[1] * inv_n, dir[2] * inv_n];

    let nl_raw = [p0[0] / (r[0] * r[0]), p0[1] / (r[1] * r[1]), p0[2] / (r[2] * r[2])];
    let nl_len = (nl_raw[0] * nl_raw[0] + nl_raw[1] * nl_raw[1] + nl_raw[2] * nl_raw[2]).max(1e-8).sqrt();
    let n_loc = [nl_raw[0] / nl_len, nl_raw[1] / nl_len, nl_raw[2] / nl_len];

    let i1_len = n_loc[2].hypot(n_loc[0]);
    let i1 = if i1_len < 1e-4 {
        [1.0, 0.0, 0.0]
    } else {
        [n_loc[2] / i1_len, 0.0, -n_loc[0] / i1_len]
    };
    let i2 = [
        n_loc[1] * i1[2] - n_loc[2] * i1[1],
        n_loc[2] * i1[0] - n_loc[0] * i1[2],
        n_loc[0] * i1[1] - n_loc[1] * i1[0],
    ];
    let fn_y = u.head_ax_x[1] * n_loc[0] + u.head_ax_y[1] * n_loc[1] + u.head_ax_z[1] * n_loc[2];
    let fn_z = u.head_ax_x[2] * n_loc[0] + u.head_ax_y[2] * n_loc[1] + u.head_ax_z[2] * n_loc[2];
    let front_f = (fn_y * SIN_E + fn_z * COS_E) / u.head_center[3].max(1e-4);
    DecalFrame {
        p0,
        i1,
        i2,
        front_f,
        valid: front_f > 0.06,
    }
}

fn decal_project(u: &GpuUniforms, df: DecalFrame, bx: f32, by: f32) -> (f32, f32, f32) {
    let r = [u.skull_r[0], u.skull_r[1], u.skull_r[2]];
    let q = [
        df.p0[0] + df.i1[0] * bx + df.i2[0] * by,
        df.p0[1] + df.i1[1] * bx + df.i2[1] * by,
        df.p0[2] + df.i1[2] * bx + df.i2[2] * by,
    ];
    let inv = 1.0 / ((q[0] / r[0]).powi(2) + (q[1] / r[1]).powi(2) + (q[2] / r[2]).powi(2)).max(1e-8).sqrt();
    let qx = q[0] * inv;
    let qy = q[1] * inv;
    let qz = q[2] * inv;
    let wx = u.head_center[0] + u.head_ax_x[0] * qx + u.head_ax_y[0] * qy + u.head_ax_z[0] * qz;
    let wy = u.head_center[1] + u.head_ax_x[1] * qx + u.head_ax_y[1] * qy + u.head_ax_z[1] * qz;
    let wz = u.head_center[2] + u.head_ax_x[2] * qx + u.head_ax_y[2] * qy + u.head_ax_z[2] * qz;
    (wx, wz * SIN_E - wy * COS_E, wz * COS_E + wy * SIN_E)
}

#[derive(Copy, Clone)]
struct PreparedEye {
    active: bool,
    side: i32,
    b_vis: f32,
    ec_x: f32,
    ec_y: f32,
    dz_c: f32,
    du_xx: f32,
    du_xy: f32,
    du_yx: f32,
    du_yy: f32,
    det: f32,
    is_closed: f32,
    stroke_c: [f32; 3],
    w_mod: f32,
    pts: [[f32; 2]; 27],
}

impl Default for PreparedEye {
    fn default() -> Self {
        Self {
            active: false,
            side: 1,
            b_vis: 0.0,
            ec_x: 0.0,
            ec_y: 0.0,
            dz_c: 0.0,
            du_xx: 0.0,
            du_xy: 0.0,
            du_yx: 0.0,
            du_yy: 0.0,
            det: 0.0,
            is_closed: 0.0,
            stroke_c: [0.0; 3],
            w_mod: 1.0,
            pts: [[0.0; 2]; 27],
        }
    }
}

fn eval_pet_pixel(
    px: f32,
    py: f32,
    u: &GpuUniforms,
    ell: &[GpuEllipsoid],
    cov_s: &[CovSqrt],
    decals: &[GpuDecalSeg],
    eyes: &[PreparedEye; 2],
    aa: f32,
) -> Rgba {
    let mut col = Rgba::default();

    // 1. Contact shadow
    if u.shadow_alpha > 0.002 {
        let spx = px;
        let spy = py / SIN_E;
        let mut sh_d = 1e5f32;
        let sh_s = u.shadow_scale.max(0.1);
        for e in ell {
            let scx = e.sh_cx * sh_s;
            let scy = (e.sh_cy / SIN_E) * sh_s;
            let nxt = ((e.rim_mode >> 8) & 0xFF) as usize;
            if nxt > 0 && nxt - 1 < ell.len() {
                let e1 = &ell[nxt - 1];
                let sc1x = e1.sh_cx * sh_s;
                let sc1y = (e1.sh_cy / SIN_E) * sh_s;
                let r0 = e.sh_r.max(1.0) * sh_s;
                let r1 = e1.sh_r.max(1.0) * sh_s;
                let abx = sc1x - scx;
                let aby = sc1y - scy;
                let ab2 = abx * abx + aby * aby;
                let t = if ab2 > 1e-5 { clamp(((spx - scx) * abx + (spy - scy) * aby) / ab2, 0.0, 1.0) } else { 0.0 };
                let dist = (spx - (scx + abx * t)).hypot(spy - (scy + aby * t)) - (r0 + (r1 - r0) * t);
                sh_d = sh_d.min(dist);
            } else {
                let dx = (spx - scx) / sh_s;
                let dy = (spy - scy) / sh_s;
                let bound = e.sh_r + 10.0;
                if dx * dx + dy * dy > bound * bound {
                    continue;
                }
                let q = dx * dx * e.sh_xx + 2.0 * dx * dy * e.sh_xy + dy * dy * e.sh_yy;
                let sd = (q.max(1e-6).sqrt() - 1.0) * e.sh_r.max(1.0) * sh_s;
                sh_d = sh_d.min(sd);
            }
        }
        let sh_soft = 1.0 - smoothstep(-4.2, 5.0, sh_d);
        if sh_soft > 0.001 {
            col = col.over(Rgba::new(0.0, 0.0, 0.0, u.shadow_alpha * sh_soft));
        }
    }

    // Ripple
    if u.fx_ripple[2] > 0.001 && u.fx_ripple[2] < 1.0 {
        let rt = u.fx_ripple[2];
        let ease = 1.0 - (1.0 - rt).powi(3);
        let rad = (8.0 + 36.0 * ease) * u.fx_impact[3];
        let rpx = px - u.fx_ripple[0];
        let rpy = (py - u.fx_ripple[1]) / SIN_E;
        let rd = rpx.hypot(rpy) - rad;
        let fade = 1.0 - rt;
        let fill_mask = 1.0 - smoothstep(-aa, aa, rd);
        let ring_w = (2.8 * fade + 0.8) * u.fx_impact[3];
        let hw = ring_w * 0.5;
        let dark_a = 0.28 * fade * (1.0 - smoothstep(hw + 0.9 - aa, hw + 0.9 + aa, rd.abs()));
        let bright_a = 0.86 * fade * (1.0 - smoothstep(hw - aa, hw + aa, rd.abs()));
        col = col.over(Rgba::new(0.0, 0.0, 0.0, 0.11 * fade * fill_mask));
        col = col.over(Rgba::new(0.08, 0.08, 0.08, dark_a));
        col = col.over(Rgba::new(0.965, 0.965, 0.953, bright_a));
    }

    // 2. Back FX (Purr waves & back stars)
    let fx_ph = frac(u.fx_meow[3]);
    if u.fx_state[3] > 0.01 {
        let pcx = mix(u.chest_proj[0], u.fx_head_proj[0], 0.15);
        let pcy = mix(u.chest_proj[1], u.fx_head_proj[1], 0.15);
        for s in [-1.0f32, 1.0] {
            for k in 0..3 {
                let m = frac(fx_ph * 2.0 + k as f32 / 3.0);
                let a = smoothstep(0.0, 0.25, m) * (1.0 - smoothstep(0.55, 1.0, m)) * u.fx_state[3];
                if a < 0.02 {
                    continue;
                }
                let r = 29.0 + m * 11.0;
                let dpx = px - (pcx + s * 2.0);
                let dpy = py - pcy;
                let ang = dpy.atan2(dpx);
                let in_arc = if s > 0.0 { ang.abs() < 0.3 } else { (ang.abs() - PI).abs() < 0.3 };
                if in_arc {
                    let d = (dpx.hypot(dpy) - r).abs();
                    let w = smoothstep(0.9 + aa, 0.9 - aa, d);
                    col = col.over(Rgba::new(0.55, 0.55, 0.55, a * w));
                }
            }
        }
    }
    if u.fx_state[2] > 0.01 {
        let st_r = 24.0 * (0.7 + 0.3 * u.fx_state[2]);
        let st_y = u.head_center[1] + 40.0;
        for i in 0..5 {
            let ang = (i as f32 / 5.0 + fx_ph) * TAU;
            let spx3 = u.head_center[0] + ang.cos() * st_r;
            let spy3 = st_y + 1.5 * (ang * 2.0).sin();
            let spz3 = u.head_center[2] + ang.sin() * st_r;
            if spz3 >= u.head_center[2] {
                continue;
            }
            let sp2x = spx3;
            let sp2y = spz3 * SIN_E - spy3 * COS_E;
            let m = 4.1 * (0.85 + 0.15 * (spz3 - u.head_center[2]) / st_r) * mix(0.4, 1.0, u.fx_state[2]);
            let d = sd_star5(px - sp2x, py - sp2y, m, 0.52);
            let sa = clamp(u.fx_state[2] * 1.5, 0.0, 1.0);
            col = col.over(Rgba::new(0.965, 0.965, 0.953, sa * smoothstep(1.3 + aa, 1.3 - aa, d)));
            col = col.over(Rgba::new(0.918, 0.718, 0.235, sa * smoothstep(aa, -aa, d)));
        }
    }

    // 3. Body SDF
    let mut d_part = [100.0f32; 12];
    let mut z_part = [-1e8f32; 12];
    let mut d_accent_m = 100.0f32;
    let mut z_accent_m = -1e8f32;
    let mut d_sock_m = 100.0f32;
    let mut z_sock_m = -1e8f32;
    let mut d_nose_m = 100.0f32;
    let mut z_nose_m = -1e8f32;
    let mut d_mark_m = 100.0f32;
    let mut z_mark_m = -1e8f32;
    let mut d_ear_m = 100.0f32;
    let mut z_ear_m = -1e8f32;
    let mut d_tongue_m = 100.0f32;
    let mut z_tongue_m = -1e8f32;
    let mut surf_z = -1e8f32;
    let mut nrm_acc = [0.0f32, 0.0f32];
    let mut nrm_w = 0.0f32;
    #[inline]
    fn accumulate_normal(score: f32, tn: [f32; 2], surf_z: &mut f32, nrm_acc: &mut [f32; 2], nrm_w: &mut f32) {
        if score > *surf_z {
            let rescale = if *surf_z > -1e7 { (*surf_z - score).exp() } else { 0.0 };
            nrm_acc[0] = nrm_acc[0] * rescale + tn[0];
            nrm_acc[1] = nrm_acc[1] * rescale + tn[1];
            *nrm_w = *nrm_w * rescale + 1.0;
            *surf_z = score;
        } else if score > *surf_z - 7.0 {
            let w = (score - *surf_z).exp();
            nrm_acc[0] += tn[0] * w;
            nrm_acc[1] += tn[1] * w;
            *nrm_w += w;
        }
    }

    for (i, e) in ell.iter().enumerate() {
        let pid = ((e.part_id & 0xF) as usize).min(11);
        let pflags = e.part_id;
        let dx = px - e.cx;
        let dy = py - e.cy;
        if dx * dx + dy * dy <= e.bound_r2 {
            let mut tz = -1e8f32;
            let mut tn = [0.0f32; 2];
            let sd = ellipse_sdf(px, py, e, &mut tz, &mut tn);
            let k_intra = if pid == 6 && (pflags & (1 << 10)) == 0 {
                1.6
            } else if pid == 11 {
                2.0
            } else if pid == 0 {
                1.2
            } else {
                0.0
            };
            d_part[pid] = if k_intra > 0.0 { smin_quad(d_part[pid], sd, k_intra) } else { d_part[pid].min(sd) };
            z_part[pid] = z_part[pid].max(tz);
            if sd < 1.8 {
                let score = tz * 0.44 - sd.max(0.0) * 1.25;
                accumulate_normal(score, tn, &mut surf_z, &mut nrm_acc, &mut nrm_w);
            }
            if (pflags & (1 << 8)) != 0 { d_accent_m = if pid == 6 { smin_quad(d_accent_m, sd, 1.4) } else { d_accent_m.min(sd) }; z_accent_m = z_accent_m.max(tz); }
            if (pflags & (1 << 9)) != 0 { d_sock_m = d_sock_m.min(sd); z_sock_m = z_sock_m.max(tz); }
            if (pflags & (1 << 10)) != 0 { d_nose_m = d_nose_m.min(sd); z_nose_m = z_nose_m.max(tz); }
            if (pflags & (1 << 11)) != 0 { d_mark_m = if pid == 6 || pid == 11 { smin_quad(d_mark_m, sd, 1.4) } else { d_mark_m.min(sd) }; z_mark_m = z_mark_m.max(tz); }
            if (pflags & (1 << 12)) != 0 { d_ear_m = d_ear_m.min(sd); z_ear_m = z_ear_m.max(tz); }
            if (pflags & (1 << 13)) != 0 { d_tongue_m = d_tongue_m.min(sd); z_tongue_m = z_tongue_m.max(tz); }
        }
        let nxt = ((e.rim_mode >> 8) & 0xFF) as usize;
        if nxt > 0 && nxt - 1 < ell.len() {
            let e1 = &ell[nxt - 1];
            let r_guard = e.bound_r2.max(e1.bound_r2).sqrt() + 6.0;
            if sd_segment(px, py, e.cx, e.cy, e1.cx, e1.cy) <= r_guard {
                let mut tz = -1e8f32;
                let mut tn = [0.0f32; 2];
                let csd = chain_hull_sdf(px, py, e, cov_s[i], e1, cov_s[nxt - 1], &mut tz, &mut tn);
                let k_intra = if pid == 6 { 1.6 } else if pid == 11 { 2.0 } else if pid == 0 { 1.2 } else { 0.0 };
                d_part[pid] = if k_intra > 0.0 { smin_quad(d_part[pid], csd, k_intra) } else { d_part[pid].min(csd) };
                z_part[pid] = z_part[pid].max(tz);
                if csd < 1.8 {
                    let score = tz * 0.44 - csd.max(0.0) * 1.25;
                    accumulate_normal(score, tn, &mut surf_z, &mut nrm_acc, &mut nrm_w);
                }
                let both_f = pflags & e1.part_id;
                if (both_f & (1 << 8)) != 0 { d_accent_m = d_accent_m.min(csd); z_accent_m = z_accent_m.max(tz); }
                if (both_f & (1 << 9)) != 0 { d_sock_m = d_sock_m.min(csd); z_sock_m = z_sock_m.max(tz); }
                if (both_f & (1 << 11)) != 0 { d_mark_m = d_mark_m.min(csd); z_mark_m = z_mark_m.max(tz); }
                if (both_f & (1 << 12)) != 0 { d_ear_m = d_ear_m.min(csd); z_ear_m = z_ear_m.max(tz); }
                if (both_f & (1 << 13)) != 0 { d_tongue_m = d_tongue_m.min(csd); z_tongue_m = z_tongue_m.max(tz); }
            }
        }
    }

    let mut d_legs = d_part[1];
    let mut d_legs_st = d_part[1];
    for idx in 2..=4 {
        d_legs = smin_quad(d_legs, d_part[idx], 2.2);
        d_legs_st = smin_quad(d_legs_st, d_part[idx], 3.4);
    }
    let d_body_head = smin_quad(d_part[0], d_part[6], 4.4);
    let d_body_legs = smin_quad(d_part[0], d_legs, u.leg_melt.max(2.4));
    let d_torso = smin_quad(d_body_head, d_body_legs, 2.8);
    let d_ears = d_part[7].min(d_part[8]);
    let mut ear_k = u.ear_melt;
    let d_tip_min = (px - u.fx_head_proj[2]).hypot(py - u.fx_head_proj[3])
        .min((px - u.fx_ear_r_proj[0]).hypot(py - u.fx_ear_r_proj[1]));
    if u.animal_id == 0 || u.animal_id == 5 {
        ear_k *= smoothstep(3.5, 11.0, d_tip_min);
    }
    let d_head_ears = smin_quad(d_part[6], d_ears, ear_k);
    let mut d_whole = smin_quad(d_torso, d_head_ears, 2.2);
    d_whole = smin_quad(d_whole, d_part[5], 5.2);
    d_whole = smin_quad(d_whole, d_part[11], 2.0);
    d_whole = smin_quad(d_whole, d_part[9], 1.2);
    d_whole = smin_quad(d_whole, d_part[10], 1.0);

    let d_bh_st = smin_quad(d_part[0], d_part[6], 6.8);
    let d_bl_st = smin_quad(d_part[0], d_legs_st, u.leg_melt.max(3.8) + 2.6);
    let d_torso_st = smin_quad(d_bh_st, d_bl_st, 5.2);
    let mut ear_k_st = (u.ear_melt + 1.8).max(3.2);
    if u.animal_id == 0 || u.animal_id == 5 {
        ear_k_st *= smoothstep(2.5, 9.5, d_tip_min);
    }
    let d_ears_st = smin_quad(d_part[7], d_part[8], 2.2 * smoothstep(3.0, 10.0, d_tip_min));
    let d_he_st = smin_quad(d_part[6], d_ears_st, ear_k_st);
    let mut d_sticker = smin_quad(d_torso_st, d_he_st, 4.6);
    d_sticker = smin_quad(d_sticker, d_part[5], 7.0);
    d_sticker = smin_quad(d_sticker, d_part[11], 3.2);
    d_sticker = smin_quad(d_sticker, d_part[9], 2.4);
    d_sticker = smin_quad(d_sticker, d_part[10], 2.2);

    // 4. Sticker contour + Fur + Decals + Rim + Face
    let sticker_cov = smoothstep(u.outline_px + aa * 0.65, u.outline_px - aa * 0.65, d_sticker);
    if sticker_cov > 0.001 {
        col = col.over(Rgba::new(0.965, 0.965, 0.953, sticker_cov));
    }

    let surf_nxy = if nrm_w > 1e-5 { [nrm_acc[0] / nrm_w, nrm_acc[1] / nrm_w] } else { [0.0, -0.25] };
    let fur_cov = smoothstep(aa * 0.60, -aa * 0.60, d_whole);
    if fur_cov > 0.001 {
        let mut fur = rgb4(u.fur_col);
        let mut top_part = 0usize;
        let mut max_z = z_part[0];
        for pid in 1..12 {
            if d_part[pid] < 1.2 && z_part[pid] > max_z {
                max_z = z_part[pid];
                top_part = pid;
            }
        }

        if u.animal_id >= 1 && u.animal_id <= 3 {
            if top_part == 7 || top_part == 8 {
                fur = mix3(fur, rgb4(u.ear_col), 1.0 - smoothstep(-0.4, 0.5, d_ears));
            }
            if top_part == 6 && d_accent_m < 0.8 && z_accent_m + 3.5 >= z_part[6] {
                if u.animal_id == 3 {
                    let halo_k = (1.0 - smoothstep(1.5, 2.4, d_accent_m)) * smoothstep(-0.2, 0.6, d_accent_m);
                    if halo_k > 0.01 {
                        fur = mix3(fur, rgb4(u.fur_col), halo_k);
                    }
                }
                fur = mix3(fur, rgb4(u.accent_col), 1.0 - smoothstep(-aa * 0.55, aa * 0.55, d_accent_m));
            }
            if u.animal_id == 3 && (1..=4).contains(&top_part) && d_sock_m < 1.6 && z_sock_m + 0.5 >= z_part[top_part] {
                let fur_ring = (1.0 - smoothstep(0.45, 1.35, d_sock_m)) * smoothstep(-0.2, 0.5, d_sock_m);
                fur = mix3(fur, rgb4(u.fur_col), fur_ring);
                fur = mix3(fur, rgb4(u.accent_col), 1.0 - smoothstep(-aa * 0.55, aa * 0.55, d_sock_m));
            }
            if top_part == 6 && d_nose_m < 0.8 && z_nose_m + 4.0 >= z_part[6] {
                fur = mix3(fur, rgb4(u.nose_col), 1.0 - smoothstep(-aa * 0.55, aa * 0.55, d_nose_m));
            }
        } else if u.animal_id == 0 || u.animal_id >= 6 {
            let mut cur_mat_z = -1e7f32;
            let mut apply_mat = |dm: f32, zm: f32, z_bias: f32, mc: [f32; 3]| {
                if dm < 0.8 && zm + 3.2 >= max_z && (zm + z_bias) >= cur_mat_z {
                    cur_mat_z = zm + z_bias;
                    fur = mix3(fur, mc, 1.0 - smoothstep(-aa * 0.55, aa * 0.55, dm));
                }
            };
            apply_mat(d_accent_m, z_accent_m, 0.0, rgb4(u.accent_col));
            apply_mat(d_ear_m, z_ear_m, 0.0, rgb4(u.ear_col));
            apply_mat(d_mark_m, z_mark_m, 0.0, rgb4(u.mark_col));
            apply_mat(d_tongue_m, z_tongue_m, 0.8, rgb4(u.tongue_col));
            apply_mat(d_nose_m, z_nose_m, 0.9, rgb4(u.nose_col));
        }

        if u.animal_id == 4 || u.animal_id == 5 {
            if u.animal_id == 4 && (1..=4).contains(&top_part) && d_accent_m < 0.8 {
                fur = mix3(fur, rgb4(u.ear_col), 1.0 - smoothstep(-aa * 0.55, aa * 0.55, d_accent_m));
            }
            if top_part == 6 {
                let hs = u.head_center[3].max(0.1);
                let mm = if u.animal_id == 4 { [1.14, 1.06, 1.05] } else { [1.08, 1.06, 1.05] };
                let sr = [u.skull_r[0] * hs * mm[0], u.skull_r[1] * hs * mm[1], u.skull_r[2] * hs * mm[2]];
                let d0x = px - u.fx_head_proj[0];
                let d0y = py - u.fx_head_proj[1];
                let norm = |a: [f32; 4]| -> [f32; 3] {
                    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).max(1e-8).sqrt();
                    [a[0] / l, a[1] / l, a[2] / l]
                };
                let ax_u = norm(u.head_ax_x);
                let ay_u = norm(u.head_ax_y);
                let az_u = norm(u.head_ax_z);
                let ox = (ax_u[0] * d0x + (-ax_u[1] * COS_E + ax_u[2] * SIN_E) * d0y) / sr[0];
                let oy = (ay_u[0] * d0x + (-ay_u[1] * COS_E + ay_u[2] * SIN_E) * d0y) / sr[1];
                let oz = (az_u[0] * d0x + (-az_u[1] * COS_E + az_u[2] * SIN_E) * d0y) / sr[2];
                let dx_r = (ax_u[1] * SIN_E + ax_u[2] * COS_E) / sr[0];
                let dy_r = (ay_u[1] * SIN_E + ay_u[2] * COS_E) / sr[1];
                let dz_r = (az_u[1] * SIN_E + az_u[2] * COS_E) / sr[2];
                let aa_r = (dx_r * dx_r + dy_r * dy_r + dz_r * dz_r).max(1e-6);
                let bb_r = ox * dx_r + oy * dy_r + oz * dz_r;
                let cc_r = ox * ox + oy * oy + oz * oz - 1.0;
                let disc = bb_r * bb_r - aa_r * cc_r;
                let s_hit = if disc >= 0.0 { (-bb_r + disc.sqrt()) / aa_r } else { -bb_r / aa_r };
                let qx = ox + s_hit * dx_r;
                let qy = oy + s_hit * dy_r;
                let qz = oz + s_hit * dz_r;
                let ql = (qx * qx + qy * qy + qz * qz).max(1e-8).sqrt();
                let qv = [qx / ql, qy / ql, qz / ql];
                let ncap = |a: f32, b: f32, c: f32| -> f32 {
                    let l = (a * a + b * b + c * c).sqrt();
                    (qv[0] * a + qv[1] * b + qv[2] * c) / l
                };
                let d_cap = if u.animal_id == 4 {
                    (ncap(0.62, -0.50, 0.62) - 0.79)
                        .max(ncap(-0.62, -0.50, 0.62) - 0.79)
                        .max(ncap(0.0, -0.60, 1.0) - 0.82)
                } else {
                    (ncap(0.30, -0.52, 0.85) - 0.86).max(ncap(-0.30, -0.52, 0.85) - 0.86)
                };
                fur = mix3(fur, rgb4(u.accent_col), smoothstep(-0.018, 0.018, d_cap));
            }
            if top_part == 0 {
                let pel3 = [u.pelvis_proj[0], -u.pelvis_proj[1] * COS_E + u.pelvis_proj[2] * SIN_E, u.pelvis_proj[1] * SIN_E + u.pelvis_proj[2] * COS_E];
                let che3 = [u.chest_proj[0], -u.chest_proj[1] * COS_E + u.chest_proj[2] * SIN_E, u.chest_proj[1] * SIN_E + u.chest_proj[2] * COS_E];
                let kf = if u.animal_id == 4 { 0.50 } else { 0.55 };
                let mid3 = [mix(pel3[0], che3[0], kf), mix(pel3[1], che3[1], kf), mix(pel3[2], che3[2], kf)];
                let sp = [che3[0] - pel3[0], che3[1] - pel3[1], che3[2] - pel3[2]];
                let sp_len = (sp[0] * sp[0] + sp[1] * sp[1] + sp[2] * sp[2]).sqrt();
                let b_v = if sp_len > 1e-3 { [sp[0] / sp_len, sp[1] / sp_len, sp[2] / sp_len] } else { [0.0, 1.0, 0.0] };
                let surf3 = [px, -py * COS_E + z_part[0] * SIN_E, py * SIN_E + z_part[0] * COS_E];
                let up_k = smoothstep(0.05, 0.85, b_v[1]);
                let b_rad = if u.animal_id == 4 { 18.5 } else { 17.5 };
                let ds = [surf3[0] - mid3[0], surf3[1] - mid3[1], surf3[2] - mid3[2]];
                let vc = ds[0] * b_v[0] + ds[1] * b_v[1] + ds[2] * b_v[2];
                let pp = [ds[0] - b_v[0] * vc, ds[1] - b_v[1] * vc, ds[2] - b_v[2] * vc];
                let s_long = sp_len * 0.5 + b_rad;
                let qb = [b_v[0] * (vc / s_long) + pp[0] / b_rad, b_v[1] * (vc / s_long) + pp[1] / b_rad, b_v[2] * (vc / s_long) + pp[2] / b_rad];
                let ql = (qb[0] * qb[0] + qb[1] * qb[1] + qb[2] * qb[2]).max(1e-8).sqrt();
                let qn = [qb[0] / ql, qb[1] / ql, qb[2] / ql];
                let (bdz, bel_th) = if u.animal_id == 4 {
                    (mix(0.35, 0.10, up_k), mix(0.56, 0.42, up_k))
                } else {
                    (0.35, mix(0.95, 0.50, smoothstep(0.50, 0.90, up_k)))
                };
                let bdl = (1.0f32 + bdz * bdz).sqrt();
                let dot_b = (-qn[1] + qn[2] * bdz) / bdl;
                fur = mix3(fur, rgb4(u.accent_col), smoothstep(-0.025, 0.025, dot_b - bel_th));
            }
        }

        // Coat decals
        let top_mask = 1u32 << (top_part as u32);
        for dec in decals {
            if (dec.flags & 0xC000_0000) != 0 || ((dec.flags & 0xFFF) & top_mask) == 0 {
                continue;
            }
            let tol = ((dec.flags >> 12) & 0x3F) as f32 * 0.25;
            if dec.depth + tol < max_z {
                continue;
            }
            let abx = dec.p1[0] - dec.p0[0];
            let aby = dec.p1[1] - dec.p0[1];
            let ab2 = abx * abx + aby * aby;
            let t = if ab2 > 1e-4 { clamp(((px - dec.p0[0]) * abx + (py - dec.p0[1]) * aby) / ab2, 0.0, 1.0) } else { 0.0 };
            let r_t = dec.r0 + (dec.r1 - dec.r0) * t;
            let dc = (px - (dec.p0[0] + abx * t)).hypot(py - (dec.p0[1] + aby * t)) - r_t;
            let soft = aa * 0.55;
            if dc < soft {
                let cov = dec.col[3] * smoothstep(soft, -soft, dc);
                fur = mix3(fur, rgb4(dec.col), cov);
            }
        }

        // Crescent rim
        let edge_fade = smoothstep(-0.85, -2.7, d_whole);
        let mut rim_a = 0.0f32;
        if edge_fade > 0.01 {
            for pid in 1..12 {
                if d_part[pid] >= 0.0 || d_part[pid] < -1.8 {
                    continue;
                }
                let ex_mask: u32 = if pid == 6 {
                    (1 << 6) | (1 << 7) | (1 << 8)
                } else if pid == 7 || pid == 8 {
                    (1 << pid) | (1 << 6)
                } else {
                    1 << pid
                };
                let mut bg_z = -1e8f32;
                for other in 0..12 {
                    if (ex_mask & (1 << other)) == 0 && d_part[other] < 0.8 {
                        bg_z = bg_z.max(z_part[other]);
                    }
                }
                if bg_z > -1e7 {
                    let (e_lo, e_hi) = if pid == 7 || pid == 8 { (5.5, 14.0) } else if pid == 6 { (1.2, 6.0) } else { (0.8, 4.0) };
                    let mut dz_w = smoothstep(e_lo, e_hi, z_part[pid] - bg_z) * edge_fade;
                    if pid == 7 || pid == 8 {
                        let (tx, ty) = if pid == 7 { (u.fx_head_proj[2], u.fx_head_proj[3]) } else { (u.fx_ear_r_proj[0], u.fx_ear_r_proj[1]) };
                        dz_w *= 1.0 - smoothstep(7.0, 15.0, (px - tx).hypot(py - ty));
                    }
                    if dz_w > 0.04 {
                        let w_rim = (0.65 * aa).max(0.62 * dz_w);
                        let cov = dz_w * smoothstep(-w_rim - aa * 0.5, -w_rim + aa * 0.5, d_part[pid]) * smoothstep(0.18, -0.32, d_part[pid]);
                        rim_a = rim_a.max(cov);
                    }
                }
            }
        }
        let raw_coat = u.coat_id & 0xFF;
        let rim_str = if raw_coat == 0 || u.animal_id == 0 { 0.55 } else if u.animal_id == 4 { 0.16 } else { 0.34 };
        fur = mix3(fur, rgb4(u.rim_col), rim_a * rim_str);
        let _ = surf_nxy;

        let mut face = Rgba::new(fur[0], fur[1], fur[2], 1.0);
        let eye_r = u.eye_params[1];
        let eye_w = u.eye_params[2];
        let dizzy = u.eye_state[3];

        // Eyes
        for eye in eyes {
            if u.render_opts[3] > 0.5 {
                break;
            }
            if !eye.active {
                continue;
            }
            if top_part != 6 && eye.dz_c + 1.2 < max_z {
                continue;
            }
            let dpx = px - eye.ec_x;
            let dpy = py - eye.ec_y;
            let lx = (dpx * eye.du_yy - dpy * eye.du_yx) / eye.det;
            let ly = (-dpx * eye.du_xy + dpy * eye.du_xx) / eye.det;
            if lx.hypot(ly) > eye_r + 3.5 {
                continue;
            }
            if dizzy > 0.5 {
                let mut d_sp = 1e5f32;
                let f_ph = u.eye_extra[0] * eye.side as f32;
                let vr = eye_r + 0.5;
                let mut prev = [f_ph.cos() * vr * 0.06 * eye.side as f32, f_ph.sin() * vr * 0.06];
                for si in 1..=32 {
                    let ua = si as f32 / 32.0;
                    let ang = ua * TAU * 2.15 + f_ph;
                    let nr = vr * (0.06 + 0.94 * ua);
                    let cur = [ang.cos() * nr * eye.side as f32, ang.sin() * nr];
                    d_sp = d_sp.min(sd_segment(lx, ly, prev[0], prev[1], cur[0], cur[1]));
                    prev = cur;
                }
                let hw_sp = (0.475 * aa).max(0.5 * eye_w * 0.92 * eye.w_mod);
                let sa = eye.b_vis * smoothstep(hw_sp + aa * 0.45, hw_sp - aa * 0.45, d_sp);
                face = face.over(Rgba::new(eye.stroke_c[0], eye.stroke_c[1], eye.stroke_c[2], sa));
            } else {
                let mut d_edge = 1e5f32;
                let mut winding = 0u32;
                for si in 0..26 {
                    let a = eye.pts[si];
                    let b = eye.pts[si + 1];
                    d_edge = d_edge.min(sd_segment(lx, ly, a[0], a[1], b[0], b[1]));
                    if (a[1] > ly) != (b[1] > ly) {
                        let x_int = a[0] + (b[0] - a[0]) * (ly - a[1]) / (b[1] - a[1]);
                        if lx < x_int {
                            winding ^= 1;
                        }
                    }
                }
                if eye.is_closed <= 0.5 {
                    let sd_in = if winding != 0 { -d_edge } else { d_edge };
                    let ia = eye.b_vis * smoothstep(aa * 0.45, -aa * 0.45, sd_in);
                    face = face.over(Rgba::new(u.eye_col[0], u.eye_col[1], u.eye_col[2], ia));
                    let pr_x = eye_r * 0.62;
                    let u_open = clamp(u.eye_params[3], 0.4, 1.15);
                    let u_y = mix(mix(1.2, 0.0, u.eye_params[3].min(1.0)), -2.0, u.eye_state[2]);
                    let pr_y = pr_x * mix(0.62, 1.0, u_open);
                    let d_pup = ((lx / pr_x.max(0.5)).hypot((ly - u_y * 0.25) / pr_y.max(0.5)) - 1.0) * pr_x.min(pr_y);
                    let p_cov = ia * smoothstep(aa * 0.45, -aa * 0.45, d_pup);
                    face = face.over(Rgba::new(u.pupil_col[0], u.pupil_col[1], u.pupil_col[2], p_cov));
                    let gl_r = (eye_r * 0.22).max(0.85);
                    let d_gl = (lx + eye_r * 0.28).hypot(ly - (-eye_r * 0.30 + u_y * 0.25)) - gl_r;
                    face = face.over(Rgba::new(1.0, 1.0, 1.0, ia * smoothstep(aa * 0.45, -aa * 0.45, d_gl)));
                }
                let happy = u.eye_state[2];
                let hw_st = (0.475 * aa).max(0.5 * eye_w * mix(1.0, 1.12, happy) * eye.w_mod);
                let sa = eye.b_vis * smoothstep(hw_st + aa * 0.45, hw_st - aa * 0.45, d_edge);
                face = face.over(Rgba::new(eye.stroke_c[0], eye.stroke_c[1], eye.stroke_c[2], sa));
            }
        }

        // Mouth & 3D Nose
        let m_op = u.eye_extra[1];
        if u.render_opts[3] < 0.5 && u.animal_id == 0 && m_op > 0.03 {
            let mdf = make_decal(u, 0.0, -0.3);
            let mv = smoothstep(0.14, 0.34, mdf.front_f);
            if mv > 0.01 {
                let (mcx, mcy, _) = decal_project(u, mdf, 0.0, 0.0);
                let (x1, y1, _) = decal_project(u, mdf, 1.0, 0.0);
                let (x2, y2, _) = decal_project(u, mdf, 0.0, 1.0);
                let dmx = [x1 - mcx, y1 - mcy];
                let dmy = [x2 - mcx, y2 - mcy];
                let det = dmx[0] * dmy[1] - dmx[1] * dmy[0];
                if det.abs() > 1e-5 {
                    let dp = [px - mcx, py - mcy];
                    let lx = (dp[0] * dmy[1] - dp[1] * dmy[0]) / det;
                    let ly = (-dp[0] * dmx[1] + dp[1] * dmx[0]) / det;
                    let mw = mix(2.8, 8.0, m_op.min(1.0).sqrt());
                    let mh = 12.5 * m_op;
                    let cy = 3.2 - 1.6 * m_op;
                    let u_v = (ly - cy) / mh.max(0.3);
                    let w_tap = mw * if ly < cy { (1.0 - 0.1 * u_v * u_v).max(0.55) } else { 1.0 };
                    let my_s = if ly - cy > 0.0 { 2.2 * m_op } else { mh };
                    let md = ((lx / w_tap).hypot((ly - cy) / my_s.max(0.3)) - 1.0) * w_tap.min(my_s.max(0.3));
                    if md < 1.0 {
                        let ma = mv * smoothstep(aa * 0.45, -aa * 0.45, md);
                        face = face.over(Rgba::new(u.mouth_col[0], u.mouth_col[1], u.mouth_col[2], ma));
                        let td = ((lx / (mw * 0.62)).hypot((ly - (cy - mh * 0.72)) / (mh * 0.25).max(0.3)) - 1.0) * (mw * 0.35);
                        let ta = ma * smoothstep(aa * 0.45, -aa * 0.45, td);
                        face = face.over(Rgba::new(u.tongue_col[0], u.tongue_col[1], u.tongue_col[2], ta));
                        if m_op > 0.35 {
                            let f_d = sd_triangle(lx, ly, [mw * 0.74, 3.2 - 0.5 * m_op], [mw * 0.34, 3.2 + 0.3 * m_op], [mw * 0.52, 3.2 - 4.2 * m_op])
                                .min(sd_triangle(lx, ly, [-mw * 0.74, 3.2 - 0.5 * m_op], [-mw * 0.34, 3.2 + 0.3 * m_op], [-mw * 0.52, 3.2 - 4.2 * m_op]));
                            let fa = mv * smoothstep(aa * 0.4, -aa * 0.4, f_d);
                            face = face.over(Rgba::new(1.0, 1.0, 1.0, fa));
                        }
                    }
                }
            }
        } else if u.animal_id == 4 || u.animal_id == 5 {
            let n_el = if u.animal_id == 4 { -0.20 } else { -0.17 };
            let mdf = make_decal(u, 0.0, n_el);
            let mv = smoothstep(0.14, 0.32, mdf.front_f);
            if mv > 0.01 {
                let (mcx, mcy, _) = decal_project(u, mdf, 0.0, 0.0);
                let (x1, y1, _) = decal_project(u, mdf, 1.0, 0.0);
                let (x2, y2, _) = decal_project(u, mdf, 0.0, 1.0);
                let dmx = [x1 - mcx, y1 - mcy];
                let dmy = [x2 - mcx, y2 - mcy];
                let det = dmx[0] * dmy[1] - dmx[1] * dmy[0];
                if det.abs() > 1e-5 {
                    let dp = [px - mcx, py - mcy];
                    let lx = (dp[0] * dmy[1] - dp[1] * dmy[0]) / det;
                    let ly = (-dp[0] * dmx[1] + dp[1] * dmx[0]) / det;
                    if u.animal_id == 4 && m_op > 0.03 {
                        let r = mix(2.0, 6.0, m_op.min(1.0).sqrt());
                        let mh = 10.5 * m_op;
                        let cy = -3.2;
                        let dy_m = (if ly > cy { 1.6 } else { mh }).max(0.3);
                        let md = ((lx / r).hypot((ly - cy) / dy_m) - 1.0) * r.min(mh);
                        let ma = mv * smoothstep(aa * 0.45, -aa * 0.45, md);
                        face = face.over(Rgba::new(u.mouth_col[0], u.mouth_col[1], u.mouth_col[2], ma));
                        let w_b = 3.4 * (m_op * 1.5).min(1.0);
                        let t_d = (lx.abs() - 2.15).max((ly - (cy + 1.4)).max((cy - w_b) - ly));
                        face = face.over(Rgba::new(1.0, 1.0, 1.0, ma * smoothstep(aa * 0.4, -aa * 0.4, t_d)));
                    }
                    let nw = u.fx_ear_r_proj[2];
                    let n_rx = if u.animal_id == 4 { 2.7 + 0.25 * nw } else { 2.8 + 0.3 * nw };
                    let n_cy = 0.65 * nw;
                    let ny_rel = ly - n_cy;
                    let n_rx_w = n_rx * if ny_rel < 0.0 { (1.0 + 0.45 * ny_rel / 2.2).max(0.55) } else { 1.0 };
                    let n_ry = if ny_rel > 0.0 { 1.5 } else { 2.2 };
                    let nd = ((lx / n_rx_w).hypot(ny_rel / n_ry) - 1.0) * n_rx_w.min(n_ry);
                    face = face.over(Rgba::new(u.nose_col[0], u.nose_col[1], u.nose_col[2], mv * smoothstep(aa * 0.45, -aa * 0.45, nd)));
                }
            }
        }

        // Forehead 8-spoke Loading Spinner
        let sp_a = u.eye_extra[2];
        let sp_cam = smoothstep(-0.5, -0.15, u.head_ax_z[1] * SIN_E + u.head_ax_z[2] * COS_E);
        let sp_alpha = sp_a * sp_cam;
        if sp_alpha > 0.01 {
            let sdf = make_decal(u, 0.0, u.spin_geom[0]);
            if sdf.valid {
                let (scx, scy, _) = decal_project(u, sdf, 0.0, 0.0);
                let (x1, y1, _) = decal_project(u, sdf, 1.0, 0.0);
                let (x2, y2, _) = decal_project(u, sdf, 0.0, 1.0);
                let dsx = [x1 - scx, y1 - scy];
                let dsy = [x2 - scx, y2 - scy];
                let det = dsx[0] * dsy[1] - dsx[1] * dsy[0];
                if det.abs() > 1e-5 {
                    let dp = [px - scx, py - scy];
                    let lx = (dp[0] * dsy[1] - dp[1] * dsy[0]) / det;
                    let ly = (-dp[0] * dsx[1] + dp[1] * dsx[0]) / det;
                    let sr = u.spin_geom[1];
                    if lx.hypot(ly) < sr + 5.0 {
                        let sp_ph = frac(u.eye_extra[3]);
                        let sf = sp_alpha * smoothstep(0.16, 0.42, sdf.front_f);
                        for k in 0..8 {
                            let ang = k as f32 / 8.0 * TAU;
                            let dx = -ang.sin();
                            let dy = ang.cos();
                            let sd = sd_segment(lx, ly, dx * (sr - 0.95), dy * (sr - 0.95), dx * (sr + 0.95), dy * (sr + 0.95)) - 1.75;
                            if sd < aa {
                                let kf = frac(sp_ph - k as f32 / 8.0);
                                let fade = smoothstep(0.12, 0.98, kf);
                                let sc = mix3(rgb4(u.spin_col0), rgb4(u.spin_col1), fade);
                                let cov = sf * smoothstep(aa * 0.5, -aa * 0.5, sd);
                                face = face.over(Rgba::new(sc[0], sc[1], sc[2], cov));
                            }
                        }
                    }
                }
            }
        }

        col = col.over(Rgba::new(face.r, face.g, face.b, fur_cov));
    }

    // 5. Front FX
    if u.fx_state[2] > 0.01 {
        let st_r = 24.0 * (0.7 + 0.3 * u.fx_state[2]);
        let st_y = u.head_center[1] + 40.0;
        for i in 0..5 {
            let ang = (i as f32 / 5.0 + fx_ph) * TAU;
            let spx3 = u.head_center[0] + ang.cos() * st_r;
            let spy3 = st_y + 1.5 * (ang * 2.0).sin();
            let spz3 = u.head_center[2] + ang.sin() * st_r;
            if spz3 < u.head_center[2] {
                continue;
            }
            let sp2x = spx3;
            let sp2y = spz3 * SIN_E - spy3 * COS_E;
            let m = 4.1 * (0.85 + 0.15 * (spz3 - u.head_center[2]) / st_r) * mix(0.4, 1.0, u.fx_state[2]);
            let d = sd_star5(px - sp2x, py - sp2y, m, 0.52);
            let sa = clamp(u.fx_state[2] * 1.5, 0.0, 1.0);
            col = col.over(Rgba::new(0.965, 0.965, 0.953, sa * smoothstep(1.3 + aa, 1.3 - aa, d)));
            col = col.over(Rgba::new(0.918, 0.718, 0.235, sa * smoothstep(aa, -aa, d)));
        }
    }

    if u.fx_state[0] > 0.01 {
        let hpx = u.fx_head_proj[0];
        let hpy = u.fx_head_proj[1];
        for i in 0..3 {
            let q = frac(fx_ph + i as f32 / 3.0);
            let a = smoothstep(0.0, 0.18, q) * (1.0 - smoothstep(0.72, 1.0, q)) * u.fx_state[0];
            if a < 0.02 {
                continue;
            }
            let sz = mix(2.4, 5.4, q);
            let zpx = hpx + 17.0 + q * 17.0 + (q * 7.0).sin() * 2.2;
            let zpy = hpy - 20.0 - q * 30.0;
            let rot = -0.14 + 0.1 * (q * 6.0).sin();
            let dx = px - zpx;
            let dy = py - zpy;
            let cr = rot.cos();
            let sr = rot.sin();
            let lpx = dx * cr + dy * sr;
            let lpy = -dx * sr + dy * cr;
            let zd = sd_segment(lpx, lpy, -sz * 0.8, -sz, sz * 0.8, -sz)
                .min(sd_segment(lpx, lpy, sz * 0.8, -sz, -sz * 0.8, sz))
                .min(sd_segment(lpx, lpy, -sz * 0.8, sz, sz * 0.8, sz));
            let lw = mix(1.5, 2.2, q) * 0.5;
            col = col.over(Rgba::new(0.965, 0.965, 0.953, a * smoothstep(lw + 0.85 + aa * 0.4, lw + 0.85 - aa * 0.4, zd)));
            col = col.over(Rgba::new(0.227, 0.227, 0.227, a * smoothstep(lw + aa * 0.45, lw - aa * 0.45, zd)));
        }
    }

    if u.fx_state[1] > 0.01 {
        let hpx = u.fx_head_proj[0];
        let hpy = u.fx_head_proj[1];
        for i in 0..3 {
            let q = frac(fx_ph + i as f32 / 3.0);
            let a = smoothstep(0.0, 0.15, q) * (1.0 - smoothstep(0.7, 1.0, q)) * u.fx_state[1];
            if a < 0.02 {
                continue;
            }
            let side = if i == 1 { -1.0 } else { 1.0 };
            let sz = mix(2.6, 4.8, smoothstep(0.0, 0.5, q));
            let hqx = hpx + side * (22.0 + 9.0 * q + 2.5 * (q * 9.0 + i as f32).sin());
            let hqy = hpy - 14.0 - q * 32.0;
            let rot = 0.16 * (q * 8.0 + i as f32).sin();
            let dx = px - hqx;
            let dy = py - hqy;
            let cr = rot.cos();
            let sr = rot.sin();
            let lpx = (dx * cr + dy * sr) / sz;
            let lpy = (-dx * sr + dy * cr) / sz;
            let hd = sd_heart(lpx * 1.15, lpy * 1.15) * sz / 1.15;
            col = col.over(Rgba::new(0.965, 0.965, 0.953, a * smoothstep(1.3 + aa, 1.3 - aa, hd)));
            col = col.over(Rgba::new(0.918, 0.718, 0.235, a * smoothstep(aa, -aa, hd)));
        }
    }

    // Paw impacts
    let imp_l = u.fx_impact[0];
    let imp_r = u.fx_impact[1];
    if imp_l > 0.01 || imp_r > 0.01 {
        let both = imp_l > 0.01 && imp_r > 0.01;
        for k in 0..(if both { 1 } else { 2 }) {
            let b = if both { imp_l.max(imp_r) } else if k == 0 { imp_l } else { imp_r };
            if b < 0.01 {
                continue;
            }
            let fpx = if both { mix(u.fx_pts[0], u.fx_pts[2], 0.5) } else if k == 0 { u.fx_pts[0] } else { u.fx_pts[2] };
            let fpy = if both { mix(u.fx_pts[1], u.fx_pts[3], 0.5) } else if k == 0 { u.fx_pts[1] } else { u.fx_pts[3] };
            let r0 = (if both { 17.0 } else { 11.0 }) + (1.0 - b) * 7.0;
            let r_len = (3.0 + 5.0 * b) * if both { 1.15 } else { 1.0 };
            let idir = u.fx_impact[2];
            let ia = clamp(b * 1.8, 0.0, 1.0);
            let mut d_imp = 1e5f32;
            for d_i in -2..=2 {
                let u_a = idir + d_i as f32 * 0.62;
                let sl = if (d_i & 1) != 0 { 0.6 } else { 1.0 };
                let p0x = fpx + u_a.sin() * r0;
                let p0y = fpy + u_a.cos() * r0 * SIN_E;
                let p1x = fpx + u_a.sin() * (r0 + r_len * sl);
                let p1y = fpy + u_a.cos() * (r0 + r_len * sl) * SIN_E;
                d_imp = d_imp.min(sd_segment(px, py, p0x, p0y, p1x, p1y));
            }
            col = col.over(Rgba::new(0.965, 0.965, 0.953, ia * smoothstep(2.2 + aa, 2.2 - aa, d_imp)));
            col = col.over(Rgba::new(0.169, 0.169, 0.169, ia * smoothstep(1.0 + aa, 1.0 - aa, d_imp)));
        }
    }

    // Speech bubble across all 37 species (decoded from u.speech_packed)
    let meow_v = u.fx_meow[0];
    if meow_v > 0.05 {
        let mut word_buf = [0u8; 8];
        for ci in 0..8usize {
            let raw = if ci < 4 { u.speech_packed[0] >> (ci * 8) } else { u.speech_packed[1] >> ((ci - 4) * 8) };
            word_buf[ci] = (raw & 0xFF) as u8;
        }
        let ch_w = |c: u8| -> f32 {
            match c {
                b'M' => 10.6, b'E' => 7.0, b'O' => 9.1, b'W' => 10.6, b'F' => 6.4,
                b'A' => 8.8, b'R' => 7.6, b'S' => 7.0, b'K' => 7.4, b'Q' => 10.2,
                b'U' => 8.4, b'T' => 8.0, b'H' => 8.2, b'P' => 7.0, b'!' => 2.2,
                b'B' => 8.0, b'C' => 8.2, b'D' => 8.4, b'G' => 8.4, b'I' => 5.2,
                b'J' => 6.2, b'L' => 6.8, b'N' => 8.6, b'V' => 8.6, b'X' => 8.4,
                b'Y' => 8.4, b'Z' => 8.2, _ => 8.0,
            }
        };
        let slen = (u.speech_packed[2] as usize).min(8);
        let word = &word_buf[..slen];
        let loud = u.fx_meow[1];
        let boil = u.fx_meow[2] * 31.0;
        let ba = smoothstep(0.05, 0.4, meow_v);
        let c_scl = mix(0.72, 1.0, loud) * mix(0.35, 1.0, meow_v);
        let hpx = u.fx_head_proj[0];
        let hpy = u.fx_head_proj[1];
        let facing_x = clamp(u.head_ax_z[0] / u.head_center[3].max(1e-4) * 1.5, -1.0, 1.0);
        let cnt = if loud > 0.5 { slen } else { slen.saturating_sub(1).max(1) };
        let mut word_w = -3.1f32;
        for &ch in &word[..cnt] {
            word_w += ch_w(ch) + 3.1;
        }
        let bw = (word_w * 0.5 + 10.5) * c_scl;
        let bh = 13.6 * c_scl;
        let b_off = if u.animal_id == 5 { 18.0 } else { 0.0 };
        let mut bcx = hpx + facing_x * 24.0;
        let mut bcy = hpy - 53.5 - 4.0 * loud - b_off;
        let min_bx = (-u.anchor_x) / u.scale + bw + 5.0;
        let max_bx = (u.viewport_w - u.anchor_x) / u.scale - bw - 5.0;
        let min_by = (-u.anchor_y) / u.scale + bh + 5.0;
        bcx = clamp(bcx, min_bx.min(max_bx), min_bx.max(max_bx));
        bcy = bcy.max(min_by);

        let ix = hpx + facing_x * 5.0;
        let t1_x = bcx + clamp((ix - bcx) * 0.55, -bw * 0.62, bw * 0.62);
        let ux = clamp(ix - t1_x, -8.0, 8.0) * c_scl;
        let sy = bh * (1.0 - ((t1_x - bcx) / bw).powi(2)).max(0.0).sqrt() + 1.2 * c_scl;
        let b1_c = [t1_x + ux * 0.35, bcy + sy + 4.6 * c_scl];
        let b2_c = [t1_x + ux, bcy + sy + 11.2 * c_scl];

        let oval_px = |dx: f32, dy: f32, rx: f32, ry: f32, mod_a: f32| -> f32 {
            let rrx = (rx * (1.0 + mod_a)).max(0.5);
            let rry = (ry * (1.0 + mod_a)).max(0.5);
            let f = (dx / rrx).hypot(dy / rry);
            let gx = dx / (rrx * rrx * f.max(1e-4));
            let gy = dy / (rry * rry * f.max(1e-4));
            (f - 1.0) / gx.hypot(gy).max(1e-4)
        };
        let dp1x = px - b1_c[0];
        let dp1y = py - b1_c[1];
        let a1 = dp1y.atan2(dp1x);
        let db1_px = oval_px(
            dp1x,
            dp1y,
            3.9 * c_scl,
            3.0 * c_scl,
            0.1 * ((2.0 * a1 + 1.3 + boil).sin() * 0.5
                + (3.0 * a1 + (1.3 + boil) * 1.7).sin() * 0.35
                + (5.0 * a1 + (1.3 + boil) * 2.3).sin() * 0.18),
        );
        let dp2x = px - b2_c[0];
        let dp2y = py - b2_c[1];
        let a2 = dp2y.atan2(dp2x);
        let db2_px = oval_px(
            dp2x,
            dp2y,
            2.2 * c_scl,
            1.8 * c_scl,
            0.1 * ((2.0 * a2 + 4.1 + boil).sin() * 0.5
                + (3.0 * a2 + (4.1 + boil) * 1.7).sin() * 0.35
                + (5.0 * a2 + (4.1 + boil) * 2.3).sin() * 0.18),
        );

        let dpmx = px - bcx;
        let dpmy = py - bcy;
        let am = dpmy.atan2(dpmx);
        let ph_m = 0.6 + boil * 0.4;
        let om = 1.0 + 0.045 * ((2.0 * am + ph_m).sin() * 0.5 + (3.0 * am + ph_m * 1.7).sin() * 0.35 + (5.0 * am + ph_m * 2.3).sin() * 0.18);
        let rrmx = (bw * om).max(1.0);
        let rrmy = (bh * om).max(1.0);
        let ax = (dpmx.abs() / rrmx).max(1e-5);
        let ay = (dpmy.abs() / rrmy).max(1e-5);
        let sp_exp = 1.0 / 0.86;
        let f_val = ax.powf(sp_exp).hypot(ay.powf(sp_exp));
        let gsx = sp_exp * ax.powf(2.0 * sp_exp - 1.0) / (rrmx * f_val.max(1e-4));
        let gsy = sp_exp * ay.powf(2.0 * sp_exp - 1.0) / (rrmy * f_val.max(1e-4));
        let dm_px = (f_val - 1.0) / gsx.hypot(gsy).max(1e-4);

        if dm_px.min(db1_px.min(db2_px)) < 5.0 {
            let db_small = db1_px.min(db2_px);
            col = col.over(Rgba::new(1.0, 1.0, 1.0, ba * smoothstep(2.4 * c_scl + aa * 0.5, 2.4 * c_scl - aa * 0.5, db_small)));
            let hw_b1 = (0.85 + 0.18 * (a1 * 5.0 + boil).sin()) * c_scl;
            let hw_b2 = (0.70 + 0.15 * (a2 * 5.0 + boil).sin()) * c_scl;
            let circ_a = ba * smoothstep(hw_b1 + aa * 0.45, hw_b1 - aa * 0.45, db1_px.abs())
                .max(smoothstep(hw_b2 + aa * 0.45, hw_b2 - aa * 0.45, db2_px.abs()));
            col = col.over(Rgba::new(0.02, 0.02, 0.02, circ_a));

            col = col.over(Rgba::new(1.0, 1.0, 1.0, ba * smoothstep(aa * 0.5, -aa * 0.5, dm_px)));
            let hw_m = 1.35 * c_scl * (0.82 + 0.25 * (am * 9.0 + ph_m).sin() * (am * 4.0 + 1.0).sin());
            col = col.over(Rgba::new(0.02, 0.02, 0.02, ba * smoothstep(hw_m + aa * 0.45, hw_m - aa * 0.45, dm_px.abs())));

            if dm_px < 0.0 {
                const TILTS: [f32; 5] = [-7.0, 4.0, -3.0, 6.0, 9.0];
                const YOFFS: [f32; 5] = [0.7, -0.8, 0.5, -0.3, -0.9];
                let mut cur_x = bcx - word_w * 0.5 * c_scl;
                let char_h = 9.8 * c_scl;
                let mut d_txt = 1e5f32;
                for (ci, &ch) in word[..cnt].iter().enumerate() {
                    let cw = ch_w(ch) * c_scl;
                    let ccx = cur_x + cw * 0.5;
                    let ccy = bcy + YOFFS[ci % 5] * c_scl;
                    let ang = (TILTS[ci % 5] + 1.6 * hash11(ci as f32 + boil)) * (PI / 180.0);
                    let ca = ang.cos();
                    let sa = ang.sin();
                    let rx = px - ccx;
                    let ry = py - ccy;
                    let rpx = rx * ca + ry * sa;
                    let rpy = -rx * sa + ry * ca;
                    let gpx = rpx / cw.max(2.0) + 0.5;
                    let gpy = rpy / char_h + 0.5;
                    if (-0.3..=1.3).contains(&gpx) && (-0.3..=1.3).contains(&gpy) {
                        d_txt = d_txt.min(sd_glyph(ch, gpx, gpy, ci as f32, boil) * cw);
                    }
                    cur_x += cw + 3.1 * c_scl;
                }
                let hw_t = 1.22 * c_scl;
                col = col.over(Rgba::new(0.02, 0.02, 0.02, ba * smoothstep(hw_t + aa * 0.45, hw_t - aa * 0.45, d_txt)));
            }
        }
    }

    // 6. Optional Skeleton Debug Bones Overlay
    if (u.coat_id & 0x100) != 0 {
        for dec in decals {
            if (dec.flags & 0x8000_0000) != 0 {
                let d = sd_segment(px, py, dec.p0[0], dec.p0[1], dec.p1[0], dec.p1[1]) - dec.r0 * 0.5;
                let a = smoothstep(aa * 0.5, -aa * 0.5, d);
                if a > 0.005 {
                    col = col.over(Rgba::new(dec.col[0], dec.col[1], dec.col[2], a));
                }
            }
        }
        for dec in decals {
            if (dec.flags & 0x4000_0000) != 0 {
                let d = (px - dec.p0[0]).hypot(py - dec.p0[1]) - dec.r0;
                if d < 1.5 {
                    let fa = smoothstep(aa * 0.45, -aa * 0.45, d);
                    let sa = smoothstep(dec.r1 + aa * 0.45, dec.r1 - aa * 0.45, d.abs());
                    if fa > 0.005 {
                        col = col.over(Rgba::new(1.0, 1.0, 1.0, fa));
                    }
                    if sa > 0.005 {
                        col = col.over(Rgba::new(dec.col[0], dec.col[1], dec.col[2], sa));
                    }
                }
            }
        }
    }

    col
}

fn eval_yarn_pixel(px: f32, py: f32, y: &GpuYarnUniforms) -> Rgba {
    let r = y.radius.max(1.0);
    let mut col = Rgba::default();

    let sh_cx = y.center_x + r * 0.5 + y.ball_y * 0.34;
    let sh_cy = y.ground_y + r * 0.1 + y.ball_y * 0.08;
    let sh_dx = (px - sh_cx) / (r * 1.15);
    let sh_dy = (py - sh_cy) / (r * 1.15 * SIN_E);
    let sh_v = 1.0 - smoothstep(0.45, 1.12, sh_dx.hypot(sh_dy));
    if sh_v > 0.001 {
        col = col.over(Rgba::new(0.0, 0.0, 0.0, 0.16 * sh_v));
    }

    let mut d_tail = 1e5f32;
    let mut prev_x = y.center_x;
    let mut prev_y = y.ground_y - 2.0;
    let tc = (y.tail_count as usize).min(15);
    for pt in &y.tail_pts[..tc] {
        d_tail = d_tail.min(sd_segment(px, py, prev_x, prev_y, pt[0], pt[1]));
        prev_x = pt[0];
        prev_y = pt[1];
    }
    let tail_r = r * 0.068;
    let bpx = px - y.center_x;
    let bpy = py - y.center_y;
    let d_ball = bpx.hypot(bpy) - r;
    let d_sticker = (d_tail - (tail_r + 2.5)).min(d_ball - 3.4);
    col = col.over(Rgba::new(0.965, 0.965, 0.953, smoothstep(0.55, -0.55, d_sticker)));
    col = col.over(Rgba::new(0.914, 0.710, 0.227, smoothstep(tail_r + 0.5, tail_r - 0.5, d_tail)));

    let ball_cov = smoothstep(0.55, -0.55, d_ball);
    if ball_cov > 0.001 {
        let mut bcol = [0.914f32, 0.710, 0.227];
        let nx = bpx / r;
        let ny = -bpy / r;
        let nz = (1.0 - (nx * nx + ny * ny)).max(0.0).sqrt();
        let nwx = nx;
        let nwy = ny * COS_E + nz * SIN_E;
        let nwz = -ny * SIN_E + nz * COS_E;
        let nl = [
            y.mat_row0[0] * nwx + y.mat_row1[0] * nwy + y.mat_row2[0] * nwz,
            y.mat_row0[1] * nwx + y.mat_row1[1] * nwy + y.mat_row2[1] * nwz,
            y.mat_row0[2] * nwx + y.mat_row1[2] * nwy + y.mat_row2[2] * nwz,
        ];
        let mut w_strand = 1e5f32;
        for &c_ax in &[nl[1], nl[2], nl[0]] {
            let band = (frac(c_ax * 3.7 + 0.5) - 0.5).abs() / 3.7;
            w_strand = w_strand.min(band);
        }
        let strand_mask = 1.0 - smoothstep(0.024, 0.058, w_strand);
        bcol = mix3(bcol, [0.725, 0.529, 0.090], strand_mask * 0.92);
        col = col.over(Rgba::new(bcol[0], bcol[1], bcol[2], ball_cov));
    }
    col
}

fn eval_dot_pixel(px: f32, py: f32, d: &GpuDotUniforms) -> Rgba {
    let cx = d.geom[0];
    let cy = d.geom[1];
    let rad = d.geom[2] * d.opts[1];
    let border = d.geom[3];
    let alpha = d.opts[0];
    let sh_a = d.opts[2];
    let dist = (px - cx).hypot(py - cy) - rad;
    let aa = 0.65f32;
    let sh_d = (px - cx).hypot(py - (cy + 1.2)) - rad;
    let sh = (1.0 - smoothstep(border - 0.5, border + 2.8, sh_d)) * sh_a;
    let mut col = Rgba::new(0.0, 0.0, 0.0, sh);
    col = col.over(Rgba::new(0.965, 0.965, 0.953, smoothstep(border + aa, border - aa, dist)));
    col = col.over(Rgba::new(0.03, 0.03, 0.03, smoothstep(aa, -aa, dist)));
    col.a *= alpha;
    col
}

#[inline]
fn blend_pixel_bgra(dst: &mut [u8], idx: usize, src: Rgba) {
    let sa = clamp(src.a, 0.0, 1.0);
    if sa <= 0.002 {
        return;
    }
    let db = dst[idx] as f32 / 255.0;
    let dg = dst[idx + 1] as f32 / 255.0;
    let dr = dst[idx + 2] as f32 / 255.0;
    let da = dst[idx + 3] as f32 / 255.0;
    let k = 1.0 - sa;
    let ob = src.b * sa + db * k;
    let og = src.g * sa + dg * k;
    let or = src.r * sa + dr * k;
    let oa = sa + da * k;
    dst[idx] = (clamp(ob, 0.0, 1.0) * 255.0).round() as u8;
    dst[idx + 1] = (clamp(og, 0.0, 1.0) * 255.0).round() as u8;
    dst[idx + 2] = (clamp(or, 0.0, 1.0) * 255.0).round() as u8;
    dst[idx + 3] = (clamp(oa, 0.0, 1.0) * 255.0).round() as u8;
}

/// Software rasterizer for premultiplied BGRA8 surfaces (Windows DIB & Linux X11/ARGB)
pub fn render_scene_bgra(
    buf: &mut [u8],
    stride_px: usize,
    vp_w: f32,
    vp_h: f32,
    dpi_scale: f32,
    clear: Option<[f32; 4]>,
    yarns: &[(&GpuYarnUniforms, [f32; 4])],
    pets: &[(&GpuFrame, [f32; 4])],
    dot: Option<&GpuDotUniforms>,
) {
    let w_px = ((vp_w * dpi_scale).round() as usize).min(stride_px);
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let max_h = ((vp_h * dpi_scale).round() as usize).min(h_px);

    if let Some(c) = clear {
        let b = (clamp(c[2] * c[3], 0.0, 1.0) * 255.0) as u8;
        let g = (clamp(c[1] * c[3], 0.0, 1.0) * 255.0) as u8;
        let r = (clamp(c[0] * c[3], 0.0, 1.0) * 255.0) as u8;
        let a = (clamp(c[3], 0.0, 1.0) * 255.0) as u8;
        if b == 0 && g == 0 && r == 0 && a == 0 {
            buf[..max_h * stride_px * 4].fill(0);
        } else {
            for y in 0..max_h {
                let row = &mut buf[(y * stride_px * 4)..(y * stride_px * 4 + w_px * 4)];
                for px in row.chunks_exact_mut(4) {
                    px[0] = b;
                    px[1] = g;
                    px[2] = r;
                    px[3] = a;
                }
            }
        }
    }

    let inv_dpi = 1.0 / dpi_scale.max(0.5);

    for &(yu, rect) in yarns {
        let x0 = ((rect[0] * dpi_scale).floor().max(0.0) as usize).min(w_px);
        let y0 = ((rect[1] * dpi_scale).floor().max(0.0) as usize).min(max_h);
        let x1 = ((rect[2] * dpi_scale).ceil().max(0.0) as usize).min(w_px);
        let y1 = ((rect[3] * dpi_scale).ceil().max(0.0) as usize).min(max_h);
        for py_i in y0..y1 {
            let py = (py_i as f32 + 0.5) * inv_dpi;
            for px_i in x0..x1 {
                let px = (px_i as f32 + 0.5) * inv_dpi;
                let c = eval_yarn_pixel(px, py, yu);
                if c.a > 0.002 {
                    blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
                }
            }
        }
    }

    for &(frame, rect) in pets {
        let u = &frame.uniforms;
        let ecnt = (u.count as usize).min(MAX_ELLIPSOIDS);
        let dcnt = (u.decal_count as usize).min(MAX_DECALS);
        let ell = &frame.ellipsoids[..ecnt];
        let decals = &frame.decals[..dcnt];
        let mut cov_s = [CovSqrt { sx: 1.0, sy: 0.0, sz: 1.0 }; MAX_ELLIPSOIDS];
        for (i, e) in ell.iter().enumerate() {
            cov_s[i] = cov_sqrt_from_inv(e.inv_xx, e.inv_xy, e.inv_yy);
        }
        let mut eyes = [PreparedEye::default(); 2];
        let eye_az = u.skull_r[3];
        let eye_el = u.eye_params[0];
        let eye_r = u.eye_params[1];
        let eye_open = u.eye_params[3];
        let look_x = u.eye_state[0] * 0.09;
        let look_y = u.eye_state[1] * 0.09;
        let happy = u.eye_state[2];
        let dizzy = u.eye_state[3];
        for (ei, side) in [-1i32, 1i32].into_iter().enumerate() {
            let df = make_decal(u, side as f32 * eye_az + look_x, eye_el + look_y);
            let b_vis_raw = smoothstep(0.18, 0.36, df.front_f);
            if b_vis_raw <= 0.01 {
                continue;
            }
            let (ec_x, ec_y, dz_c) = decal_project(u, df, 0.0, 0.0);
            let (x1, y1, _) = decal_project(u, df, 1.0, 0.0);
            let (x2, y2, _) = decal_project(u, df, 0.0, 1.0);
            let du_xx = x1 - ec_x;
            let du_xy = y1 - ec_y;
            let du_yx = x2 - ec_x;
            let du_yy = y2 - ec_y;
            let det = du_xx * du_yy - du_xy * du_yx;
            if det.abs() <= 0.14 {
                continue;
            }
            let b_vis = b_vis_raw * smoothstep(0.14, 0.32, det.abs());
            let is_closed = happy.max(1.0 - smoothstep(0.3, 0.55, eye_open));
            let stroke_c = if dizzy > 0.5 || is_closed > 0.5 { rgb4(u.lid_col) } else { rgb4(u.eye_col) };
            let w_mod = 0.45 + 0.55 * clamp(df.front_f * 1.15, 0.0, 1.0);
            let i_r = eye_r * mix(1.0, 0.75, dizzy * 2.0);
            let s_val = eye_open.min(1.0);
            let mut u_p = if s_val > 0.12 { mix(0.3, 1.0, (s_val - 0.12) / 0.88) } else { mix(-0.5, 0.3, s_val / 0.12) };
            let mut m_p = mix(-0.5, -1.0, (s_val / 0.3).min(1.0));
            let d_p = 0.16 * smoothstep(0.0, 0.3, s_val) * (1.0 - smoothstep(0.45, 0.95, s_val)) * (1.0 - happy) * side as f32;
            if eye_open > 1.0 {
                u_p = eye_open;
                m_p = -eye_open;
            }
            u_p = mix(u_p, 0.62, happy);
            m_p = mix(m_p, 0.62, happy);
            let u_y = mix(mix(1.2, 0.0, s_val), -2.0, happy);
            let x_r = i_r * mix(1.0, 1.04, happy.max(1.0 - s_val));
            let mut pts = [[0.0f32; 2]; 27];
            for si in 0..=26 {
                let f = (si % 26) as f32 / 26.0 * TAU;
                let sv = f.sin();
                let cv = f.cos();
                let yv = u_y + i_r * (if sv > 0.0 { u_p * sv - d_p * cv * sv } else { -m_p * sv });
                pts[si] = [cv * x_r, yv];
            }
            eyes[ei] = PreparedEye {
                active: true,
                side,
                b_vis,
                ec_x,
                ec_y,
                dz_c,
                du_xx,
                du_xy,
                du_yx,
                du_yy,
                det,
                is_closed,
                stroke_c,
                w_mod,
                pts,
            };
        }

        let x0 = ((rect[0] * dpi_scale).floor().max(0.0) as usize).min(w_px);
        let y0 = ((rect[1] * dpi_scale).floor().max(0.0) as usize).min(max_h);
        let x1 = ((rect[2] * dpi_scale).ceil().max(0.0) as usize).min(w_px);
        let y1 = ((rect[3] * dpi_scale).ceil().max(0.0) as usize).min(max_h);
        let inv_scale = 1.0 / u.scale.max(1e-4);
        let aa = 1.0 / u.scale.max(0.5);

        for py_i in y0..y1 {
            let py = ((py_i as f32 + 0.5) * inv_dpi - u.anchor_y) * inv_scale;
            if py < u.bbox[1] || py > u.bbox[3] {
                continue;
            }
            for px_i in x0..x1 {
                let px = ((px_i as f32 + 0.5) * inv_dpi - u.anchor_x) * inv_scale;
                if px < u.bbox[0] || px > u.bbox[2] {
                    continue;
                }
                let c = eval_pet_pixel(px, py, u, ell, &cov_s[..ecnt], decals, &eyes, aa);
                if c.a > 0.002 {
                    blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
                }
            }
        }
    }

    if let Some(d) = dot {
        if d.opts[0] > 0.004 {
            let rect = dot_tight_rect(d, vp_w, vp_h);
            let x0 = ((rect[0] * dpi_scale).floor().max(0.0) as usize).min(w_px);
            let y0 = ((rect[1] * dpi_scale).floor().max(0.0) as usize).min(max_h);
            let x1 = ((rect[2] * dpi_scale).ceil().max(0.0) as usize).min(w_px);
            let y1 = ((rect[3] * dpi_scale).ceil().max(0.0) as usize).min(max_h);
            for py_i in y0..y1 {
                let py = (py_i as f32 + 0.5) * inv_dpi;
                for px_i in x0..x1 {
                    let px = (px_i as f32 + 0.5) * inv_dpi;
                    let c = eval_dot_pixel(px, py, d);
                    if c.a > 0.002 {
                        blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
                    }
                }
            }
        }
    }
}

// ---------- Cross-platform BGRA Canvas Primitives for Native Studio UI (Windows & Linux) ----------

pub fn fill_rect_bgra(buf: &mut [u8], stride_px: usize, x: f32, y: f32, w: f32, h: f32, col: [f32; 4]) {
    if w <= 0.0 || h <= 0.0 || col[3] <= 0.001 {
        return;
    }
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let x0 = (x.floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = (y.floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((x + w).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((y + h).ceil() as isize).clamp(0, h_px as isize) as usize;
    let src = Rgba::new(col[0], col[1], col[2], col[3]);
    for py in y0..y1 {
        for px in x0..x1 {
            blend_pixel_bgra(buf, (py * stride_px + px) * 4, src);
        }
    }
}

pub fn draw_rrect_bgra(
    buf: &mut [u8],
    stride_px: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    fill: [f32; 4],
    border_w: f32,
    border: [f32; 4],
) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let pad = border_w.max(1.0) + 1.5;
    let x0 = ((x - pad).floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = ((y - pad).floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((x + w + pad).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((y + h + pad).ceil() as isize).clamp(0, h_px as isize) as usize;
    let cx = x + w * 0.5;
    let cy = y + h * 0.5;
    let bx = (w * 0.5 - r).max(0.0);
    let by = (h * 0.5 - r).max(0.0);
    for py_i in y0..y1 {
        let py = py_i as f32 + 0.5;
        let qy = (py - cy).abs() - by;
        for px_i in x0..x1 {
            let px = px_i as f32 + 0.5;
            let qx = (px - cx).abs() - bx;
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            let mut c = Rgba::default();
            if fill[3] > 0.002 {
                let a = fill[3] * smoothstep(0.65, -0.65, d);
                if a > 0.002 {
                    c = c.over(Rgba::new(fill[0], fill[1], fill[2], a));
                }
            }
            if border_w > 0.05 && border[3] > 0.002 {
                let hw = border_w * 0.5;
                let a = border[3] * smoothstep(hw + 0.65, hw - 0.65, (d + hw * 0.4).abs());
                if a > 0.002 {
                    c = c.over(Rgba::new(border[0], border[1], border[2], a));
                }
            }
            if c.a > 0.002 {
                blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
            }
        }
    }
}

pub fn draw_ellipse_bgra(
    buf: &mut [u8],
    stride_px: usize,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    fill: [f32; 4],
    border_w: f32,
    border: [f32; 4],
) {
    if rx <= 0.5 || ry <= 0.5 {
        return;
    }
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let pad = border_w + 2.0;
    let x0 = ((cx - rx - pad).floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = ((cy - ry - pad).floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((cx + rx + pad).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((cy + ry + pad).ceil() as isize).clamp(0, h_px as isize) as usize;
    let m_r = rx.min(ry);
    for py_i in y0..y1 {
        let dy = py_i as f32 + 0.5 - cy;
        for px_i in x0..x1 {
            let dx = px_i as f32 + 0.5 - cx;
            let d = ((dx / rx).hypot(dy / ry) - 1.0) * m_r;
            let mut c = Rgba::default();
            if fill[3] > 0.002 {
                let a = fill[3] * smoothstep(0.65, -0.65, d);
                if a > 0.002 {
                    c = c.over(Rgba::new(fill[0], fill[1], fill[2], a));
                }
            }
            if border_w > 0.05 && border[3] > 0.002 {
                let hw = border_w * 0.5;
                let a = border[3] * smoothstep(hw + 0.65, hw - 0.65, d.abs());
                if a > 0.002 {
                    c = c.over(Rgba::new(border[0], border[1], border[2], a));
                }
            }
            if c.a > 0.002 {
                blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
            }
        }
    }
}

pub fn blit_bgra(
    dst: &mut [u8],
    dst_stride: usize,
    dst_x: isize,
    dst_y: isize,
    src: &[u8],
    src_w: usize,
    src_h: usize,
) {
    let dst_h = if dst_stride > 0 { dst.len() / (dst_stride * 4) } else { 0 };
    for sy in 0..src_h {
        let dy = dst_y + sy as isize;
        if dy < 0 || dy >= dst_h as isize {
            continue;
        }
        let dyu = dy as usize;
        for sx in 0..src_w {
            let dx = dst_x + sx as isize;
            if dx < 0 || dx >= dst_stride as isize {
                continue;
            }
            let si = (sy * src_w + sx) * 4;
            if src[si + 3] == 0 {
                continue;
            }
            let di = (dyu * dst_stride + dx as usize) * 4;
            if src[si + 3] == 255 {
                dst[di..di + 4].copy_from_slice(&src[si..si + 4]);
            } else {
                let a = src[si + 3] as f32 / 255.0;
                let sb = src[si] as f32 / 255.0;
                let sg = src[si + 1] as f32 / 255.0;
                let sr = src[si + 2] as f32 / 255.0;
                let k = 1.0 - a;
                let db = dst[di] as f32 / 255.0;
                let dg = dst[di + 1] as f32 / 255.0;
                let dr = dst[di + 2] as f32 / 255.0;
                let da = dst[di + 3] as f32 / 255.0;
                dst[di] = (clamp(sb + db * k, 0.0, 1.0) * 255.0).round() as u8;
                dst[di + 1] = (clamp(sg + dg * k, 0.0, 1.0) * 255.0).round() as u8;
                dst[di + 2] = (clamp(sr + dr * k, 0.0, 1.0) * 255.0).round() as u8;
                dst[di + 3] = (clamp(a + da * k, 0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'H' => [0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'J' => [0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100],
        'K' => [0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'M' => [0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'P' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000],
        'Q' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'V' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'W' => [0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001],
        'X' => [0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001],
        'Y' => [0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100],
        'Z' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111],
        'a' => [0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111],
        'b' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b11110],
        'c' => [0b00000, 0b00000, 0b01110, 0b10001, 0b10000, 0b10001, 0b01110],
        'd' => [0b00001, 0b00001, 0b01111, 0b10001, 0b10001, 0b10001, 0b01111],
        'e' => [0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110],
        'f' => [0b00110, 0b01001, 0b01000, 0b11100, 0b01000, 0b01000, 0b01000],
        'g' => [0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        'h' => [0b10000, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        'i' => [0b00100, 0b00000, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        'j' => [0b00010, 0b00000, 0b00110, 0b00010, 0b00010, 0b10010, 0b01100],
        'k' => [0b10000, 0b10000, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010],
        'l' => [0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'm' => [0b00000, 0b00000, 0b11010, 0b10101, 0b10101, 0b10001, 0b10001],
        'n' => [0b00000, 0b00000, 0b11110, 0b10001, 0b10001, 0b10001, 0b10001],
        'o' => [0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        'p' => [0b00000, 0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000],
        'q' => [0b00000, 0b01111, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001],
        'r' => [0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000],
        's' => [0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110],
        't' => [0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110],
        'u' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b10011, 0b01101],
        'v' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100],
        'w' => [0b00000, 0b00000, 0b10001, 0b10001, 0b10101, 0b11011, 0b10001],
        'x' => [0b00000, 0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001],
        'y' => [0b00000, 0b10001, 0b10001, 0b10001, 0b01111, 0b00001, 0b01110],
        'z' => [0b00000, 0b00000, 0b11111, 0b00010, 0b00100, 0b01000, 0b11111],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        ',' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00110, 0b00100, 0b01000],
        ':' => [0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000],
        '-' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '/' => [0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '~' => [0b00000, 0b00000, 0b01001, 0b10110, 0b00000, 0b00000, 0b00000],
        '!' => [0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100],
        '%' => [0b11001, 0b11010, 0b00010, 0b00100, 0b01000, 0b01011, 0b10011],
        '·' => [0b00000, 0b00000, 0b00000, 0b00100, 0b00000, 0b00000, 0b00000],
        '‹' => [0b00010, 0b00100, 0b01000, 0b10000, 0b01000, 0b00100, 0b00010],
        '›' => [0b01000, 0b00100, 0b00010, 0b00001, 0b00010, 0b00100, 0b01000],
        '▶' => [0b01000, 0b01100, 0b01110, 0b01111, 0b01110, 0b01100, 0b01000],
        '⏸' => [0b11011, 0b11011, 0b11011, 0b11011, 0b11011, 0b11011, 0b11011],
        '↖' => [0b11110, 0b11000, 0b10100, 0b10010, 0b00001, 0b00000, 0b00000],
        '↑' => [0b00100, 0b01110, 0b10101, 0b00100, 0b00100, 0b00100, 0b00100],
        '↗' => [0b01111, 0b00011, 0b00101, 0b01001, 0b10000, 0b00000, 0b00000],
        '←' => [0b00000, 0b00100, 0b01000, 0b11111, 0b01000, 0b00100, 0b00000],
        '⟳' => [0b01110, 0b10001, 0b00011, 0b10000, 0b10001, 0b01110, 0b00000],
        '→' => [0b00000, 0b00100, 0b00010, 0b11111, 0b00010, 0b00100, 0b00000],
        '↙' => [0b00000, 0b00000, 0b00001, 0b10010, 0b10100, 0b11000, 0b11110],
        '↓' => [0b00100, 0b00100, 0b00100, 0b00100, 0b10101, 0b01110, 0b00100],
        '↘' => [0b00000, 0b00000, 0b10000, 0b01001, 0b00101, 0b00011, 0b01111],
        '✕' => [0b10001, 0b01010, 0b00100, 0b00100, 0b01010, 0b10001, 0b00000],
        '?' => [0b01110, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '✓' => [0b00000, 0b00001, 0b00010, 0b10100, 0b01000, 0b00000, 0b00000],
        _ => [0; 7],
    }
}

pub fn draw_text_bgra(
    buf: &mut [u8],
    stride_px: usize,
    text: &str,
    x: f32,
    y: f32,
    scale: f32,
    rgb: [f32; 3],
    align: u8, // 0=left, 1=center, 2=right
    box_w: f32,
) {
    let s = scale.max(1.0);
    let adv = 6.0 * s;
    let total_w = (text.chars().count() as f32 * adv - s).max(0.0);
    let mut cx = match align {
        1 => x + (box_w - total_w) * 0.5,
        2 => x + box_w - total_w,
        _ => x,
    };
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    for ch in text.chars() {
        let rows = glyph_5x7(ch);
        for (ry, &mask) in rows.iter().enumerate() {
            for rx in 0..5 {
                if (mask >> (4 - rx)) & 1 != 0 {
                    let gx0 = (cx + rx as f32 * s).floor() as isize;
                    let gy0 = (y + ry as f32 * s).floor() as isize;
                    let gx1 = (cx + (rx as f32 + 1.0) * s).ceil() as isize;
                    let gy1 = (y + (ry as f32 + 1.0) * s).ceil() as isize;
                    for py in gy0.max(0)..gy1.min(h_px as isize) {
                        for px in gx0.max(0)..gx1.min(stride_px as isize) {
                            blend_pixel_bgra(buf, (py as usize * stride_px + px as usize) * 4, Rgba::new(rgb[0], rgb[1], rgb[2], 1.0));
                        }
                    }
                }
            }
        }
        cx += adv;
    }
}

/// Renders the Buy Me a Coffee steaming takeaway cup icon (`#0D0C22` outline, transparent body).
pub fn draw_bmc_cup_bgra(buf: &mut [u8], stride_px: usize, x: f32, y: f32, h: f32) {
    let w = h * 0.70;
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let x0 = (x.floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = (y.floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((x + w).ceil() as isize + 1).clamp(0, stride_px as isize) as usize;
    let y1 = ((y + h).ceil() as isize + 1).clamp(0, h_px as isize) as usize;
    let ink = [0.051f32, 0.047, 0.133];
    let stroke = (1.35 / h.max(12.0)) * 1.45;
    let aa = 1.0 / h.max(12.0);

    let sd_trapezoid = |nx: f32, ny: f32, y_top: f32, y_bot: f32, hw_top: f32, hw_bot: f32| -> f32 {
        let bt = clamp((ny - y_top) / (y_bot - y_top).max(0.001), 0.0, 1.0);
        let hw = mix(hw_top, hw_bot, bt);
        let dx = (nx - 0.50).abs() - hw;
        let cy = 0.5 * (y_top + y_bot);
        let hh = 0.5 * (y_bot - y_top);
        let dy = (ny - cy).abs() - hh;
        dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0)
    };

    for py_i in y0..y1 {
        let ny = (py_i as f32 + 0.5 - y) / h;
        for px_i in x0..x1 {
            let nx = (px_i as f32 + 0.5 - x) / w;
            // Raised lid cap (0.10..0.20) + wider overhanging lid brim (0.20..0.30)
            let d_cap = sd_trapezoid(nx, ny, 0.10, 0.20, 0.28, 0.30);
            let d_brim = sd_trapezoid(nx, ny, 0.20, 0.30, 0.40, 0.40);
            // Tapered cup body (0.30..0.90)
            let d_cup = sd_trapezoid(nx, ny, 0.30, 0.90, 0.33, 0.22);
            // Inner coffee sleeve lines clipped cleanly inside cup walls
            let hw_s1 = mix(0.33, 0.22, (0.47 - 0.30) / 0.60);
            let hw_s2 = mix(0.33, 0.22, (0.72 - 0.30) / 0.60);
            let d_s1 = sd_segment(nx, ny, 0.50 - hw_s1, 0.47, 0.50 + hw_s1, 0.47);
            let d_s2 = sd_segment(nx, ny, 0.50 - hw_s2, 0.72, 0.50 + hw_s2, 0.72);

            let d_ink = d_cap
                .abs()
                .min(d_brim.abs())
                .min(d_cup.abs())
                .min(d_s1)
                .min(d_s2);
            let ia = smoothstep(stroke * 0.5 + aa, stroke * 0.5 - aa, d_ink);
            if ia > 0.002 {
                blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, Rgba::new(ink[0], ink[1], ink[2], ia));
            }
        }
    }
}

/// Crops an unclipped BGRA render to its non-transparent bounds and fits it cleanly
/// centered horizontally and bottom-aligned above `pad_bot`, preventing clipped ears or heads.
pub fn fit_bgra_bounds(
    src: &[u8],
    sw: usize,
    sh: usize,
    dst_w: usize,
    dst_h: usize,
    pad_x: f32,
    pad_top: f32,
    pad_bot: f32,
) -> Vec<u8> {
    let mut out = vec![0u8; dst_w * dst_h * 4];
    if sw == 0 || sh == 0 || dst_w == 0 || dst_h == 0 || src.len() < sw * sh * 4 {
        return out;
    }
    let mut min_x = sw;
    let mut max_x = 0usize;
    let mut min_y = sh;
    let mut max_y = 0usize;
    for y in 0..sh {
        for x in 0..sw {
            if src[(y * sw + x) * 4 + 3] > 8 {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }
    if min_x > max_x || min_y > max_y {
        return out;
    }

    let bw = (max_x - min_x + 1) as f32;
    let bh = (max_y - min_y + 1) as f32;
    let avail_w = (dst_w as f32 - pad_x * 2.0).max(1.0);
    let avail_h = (dst_h as f32 - pad_top - pad_bot).max(1.0);
    let scale = (avail_w / bw).min(avail_h / bh);

    let cx_src = min_x as f32 + bw * 0.5;
    let bot_src = max_y as f32 + 1.0;
    let cx_dst = dst_w as f32 * 0.5;
    let bot_dst = dst_h as f32 - pad_bot;

    for dy in 0..dst_h {
        let sy = bot_src - (bot_dst - (dy as f32 + 0.5)) / scale - 0.5;
        if sy < -0.5 || sy > (sh as f32 - 0.5) {
            continue;
        }
        let iy0 = (sy.floor() as isize).clamp(0, sh as isize - 1) as usize;
        let iy1 = (iy0 + 1).min(sh - 1);
        let fy = clamp(sy - iy0 as f32, 0.0, 1.0);

        for dx in 0..dst_w {
            let sx = cx_src + ((dx as f32 + 0.5) - cx_dst) / scale - 0.5;
            if sx < -0.5 || sx > (sw as f32 - 0.5) {
                continue;
            }
            let ix0 = (sx.floor() as isize).clamp(0, sw as isize - 1) as usize;
            let ix1 = (ix0 + 1).min(sw - 1);
            let fx = clamp(sx - ix0 as f32, 0.0, 1.0);

            let idx00 = (iy0 * sw + ix0) * 4;
            let idx10 = (iy0 * sw + ix1) * 4;
            let idx01 = (iy1 * sw + ix0) * 4;
            let idx11 = (iy1 * sw + ix1) * 4;

            let w00 = (1.0 - fx) * (1.0 - fy);
            let w10 = fx * (1.0 - fy);
            let w01 = (1.0 - fx) * fy;
            let w11 = fx * fy;

            let dst_idx = (dy * dst_w + dx) * 4;
            for c in 0..4 {
                let v = src[idx00 + c] as f32 * w00
                    + src[idx10 + c] as f32 * w10
                    + src[idx01 + c] as f32 * w01
                    + src[idx11 + c] as f32 * w11;
                out[dst_idx + c] = v.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// Renders a conic rainbow spectrum circular color wheel dot.
pub fn draw_rainbow_dot_bgra(buf: &mut [u8], stride_px: usize, cx: f32, cy: f32, r: f32) {
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let x0 = ((cx - r - 2.0).floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = ((cy - r - 2.0).floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((cx + r + 2.0).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((cy + r + 2.0).ceil() as isize).clamp(0, h_px as isize) as usize;
    for py_i in y0..y1 {
        let dy = py_i as f32 + 0.5 - cy;
        for px_i in x0..x1 {
            let dx = px_i as f32 + 0.5 - cx;
            let dist = dx.hypot(dy);
            let a = smoothstep(r + 0.8, r - 0.8, dist);
            if a <= 0.002 {
                continue;
            }
            let ang = dy.atan2(dx).rem_euclid(TAU) / TAU;
            let sat = clamp(dist / r.max(1.0) * 1.15, 0.22, 0.95);
            let rgb = crate::pose::hsb_to_rgb(ang, sat, 0.98);
            let mut c = Rgba::new(rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, a);
            let bd = (dist - r).abs();
            let ba = smoothstep(1.1, 0.2, bd) * 0.35;
            if ba > 0.002 {
                c = c.over(Rgba::new(0.15, 0.15, 0.15, ba));
            }
            blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, c);
        }
    }
}

/// Renders a horizontal rounded Hue slider bar with live indicator thumb.
pub fn draw_hue_bar_bgra(buf: &mut [u8], stride_px: usize, x: f32, y: f32, w: f32, h: f32, hue: f32) {
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let r = h * 0.5;
    let x0 = (x.floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = (y.floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((x + w).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((y + h).ceil() as isize).clamp(0, h_px as isize) as usize;
    let cy = y + h * 0.5;
    for py_i in y0..y1 {
        let qy = (py_i as f32 + 0.5 - cy).abs() - (h * 0.5 - r).max(0.0);
        for px_i in x0..x1 {
            let px = px_i as f32 + 0.5;
            let qx = (px - (x + w * 0.5)).abs() - (w * 0.5 - r).max(0.0);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            let a = smoothstep(0.7, -0.7, d);
            if a > 0.002 {
                let u = clamp((px - x) / w.max(1.0), 0.0, 1.0);
                let rgb = crate::pose::hsb_to_rgb(u, 0.88, 0.96);
                blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, Rgba::new(rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, a));
            }
        }
    }
    let kx = x + clamp(hue, 0.0, 1.0) * w;
    let sel = crate::pose::hsb_to_rgb(hue, 0.88, 0.96);
    draw_ellipse_bgra(buf, stride_px, kx, cy, r + 2.5, r + 2.5, [sel[0] as f32 / 255.0, sel[1] as f32 / 255.0, sel[2] as f32 / 255.0, 1.0], 2.2, [1.0, 1.0, 1.0, 1.0]);
}

/// Renders a horizontal Saturation-Brightness tone bar (`u = 0`: white -> `0.5`: rich hue -> `1.0`: deep shade).
pub fn draw_tone_bar_bgra(buf: &mut [u8], stride_px: usize, x: f32, y: f32, w: f32, h: f32, hue: f32, tone: f32) {
    let h_px = if stride_px > 0 { buf.len() / (stride_px * 4) } else { 0 };
    let r = h * 0.5;
    let x0 = (x.floor() as isize).clamp(0, stride_px as isize) as usize;
    let y0 = (y.floor() as isize).clamp(0, h_px as isize) as usize;
    let x1 = ((x + w).ceil() as isize).clamp(0, stride_px as isize) as usize;
    let y1 = ((y + h).ceil() as isize).clamp(0, h_px as isize) as usize;
    let cy = y + h * 0.5;
    for py_i in y0..y1 {
        let qy = (py_i as f32 + 0.5 - cy).abs() - (h * 0.5 - r).max(0.0);
        for px_i in x0..x1 {
            let px = px_i as f32 + 0.5;
            let qx = (px - (x + w * 0.5)).abs() - (w * 0.5 - r).max(0.0);
            let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            let a = smoothstep(0.7, -0.7, d);
            if a > 0.002 {
                let rgb = crate::pose::tone_sb_to_rgb(hue, (px - x) / w.max(1.0));
                blend_pixel_bgra(buf, (py_i * stride_px + px_i) * 4, Rgba::new(rgb[0] as f32 / 255.0, rgb[1] as f32 / 255.0, rgb[2] as f32 / 255.0, a));
            }
        }
    }
    let sel = crate::pose::tone_sb_to_rgb(hue, tone);
    let kx = x + clamp(tone, 0.0, 1.0) * w;
    draw_ellipse_bgra(buf, stride_px, kx, cy, r + 2.5, r + 2.5, [sel[0] as f32 / 255.0, sel[1] as f32 / 255.0, sel[2] as f32 / 255.0, 1.0], 2.2, [1.0, 1.0, 1.0, 1.0]);
}
