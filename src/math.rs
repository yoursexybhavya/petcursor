use std::f32::consts::PI;

pub const TAU: f32 = PI * 2.0;
pub const DEG: f32 = PI / 180.0;
pub const SIN_E: f32 = 0.37460659; // sin(22 deg)
pub const COS_E: f32 = 0.92718385; // cos(22 deg)

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Projected {
    pub x: f32,
    pub y: f32,
    pub depth: f32,
}

impl Vec3 {
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    #[inline]
    pub fn add_scaled(self, o: Self, s: f32) -> Self {
        Self::new(self.x + o.x * s, self.y + o.y * s, self.z + o.z * s)
    }
    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    #[inline]
    pub fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    pub fn len_sq(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    pub fn len(self) -> f32 {
        self.len_sq().sqrt()
    }
    #[inline]
    pub fn nrm(self, fallback: Self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self.scale(1.0 / l)
        } else {
            fallback
        }
    }
    #[inline]
    pub fn lerp(self, o: Self, t: f32) -> Self {
        Self::new(mix(self.x, o.x, t), mix(self.y, o.y, t), mix(self.z, o.z, t))
    }
    #[inline]
    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
}

#[inline]
pub fn clamp(x: f32, lo: f32, hi: f32) -> f32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn frac(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
pub fn wrap_angle(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

#[inline]
pub fn bump(t: f32, center: f32, width: f32) -> f32 {
    let d = (t - center).abs() / width;
    if d >= 1.0 {
        0.0
    } else {
        0.5 * (1.0 + (d * PI).cos())
    }
}

#[inline]
pub fn win(t: f32, t0: f32, t1: f32, fade: f32) -> f32 {
    smoothstep(t0, t0 + fade, t) * (1.0 - smoothstep(t1 - fade, t1, t))
}

#[inline]
pub fn qbez(a: Vec3, b: Vec3, c: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    a.scale(u * u)
        .add(b.scale(2.0 * u * t))
        .add(c.scale(t * t))
}

/// Rodrigues rotation around unit axis `k` by `angle` radians.
#[inline]
pub fn rot_axis(v: Vec3, k: Vec3, angle: f32) -> Vec3 {
    let c = angle.cos();
    let s = angle.sin();
    let kv = k.dot(v) * (1.0 - c);
    let cross = k.cross(v);
    Vec3::new(
        v.x * c + cross.x * s + k.x * kv,
        v.y * c + cross.y * s + k.y * kv,
        v.z * c + cross.z * s + k.z * kv,
    )
}

/// Elevated 22-deg orthographic projection: screen Y increases downward.
#[inline]
pub fn project(p: Vec3) -> Projected {
    Projected {
        x: p.x,
        y: p.z * SIN_E - p.y * COS_E,
        depth: p.z * COS_E + p.y * SIN_E,
    }
}

#[inline]
pub fn quintic_hermite(dur: f32, t: f32) -> (f32, f32) {
    let u = (t / dur).min(1.0);
    let u3 = u * u * u;
    let u4 = u3 * u;
    let u5 = u4 * u;
    (
        1.0 - 10.0 * u3 + 15.0 * u4 - 6.0 * u5,
        (u - 6.0 * u3 + 8.0 * u4 - 3.0 * u5) * dur,
    )
}

#[inline]
pub fn soft_cap(x: f32, limit: f32) -> f32 {
    limit * (x / limit).tanh()
}
