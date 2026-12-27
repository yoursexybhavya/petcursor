#include <metal_stdlib>
using namespace metal;

constant float SIN_E = 0.37460659f;
constant float COS_E = 0.92718385f;
constant float PI = 3.14159265f;
constant float TAU = 6.28318530f;

struct GpuEllipsoid {
    float cx;
    float cy;
    float depth;
    float bound_r2;
    float inv_xx;
    float inv_xy;
    float inv_yy;
    float rad_approx;
    float grad_x;
    float grad_y;
    float thick_sq;
    uint  part_id;
    float sh_cx;
    float sh_cy;
    float sh_xx;
    float sh_xy;
    float sh_yy;
    float sh_r;
    float world_y;
    uint  rim_mode;
};

struct GpuDecalSeg {
    float2 p0;
    float2 p1;
    float  r0;
    float  r1;
    float  depth;
    uint   flags;
    float4 col;
};

struct GpuUniforms {
    float viewport_w;
    float viewport_h;
    float anchor_x;
    float anchor_y;
    float scale;
    uint  count;
    uint  animal_id;
    uint  coat_id;
    float outline_px;
    float ear_melt;
    float leg_melt;
    float shadow_alpha;
    float shadow_scale;
    float root_y;
    float root_z;
    uint  decal_count;

    float4 fur_col;
    float4 rim_col;
    float4 eye_col;
    float4 lid_col;
    float4 pupil_col;
    float4 accent_col;
    float4 ear_col;
    float4 nose_col;
    float4 mouth_col;
    float4 tongue_col;
    float4 spin_col0;
    float4 spin_col1;

    float4 head_center;
    float4 head_ax_x;
    float4 head_ax_y;
    float4 head_ax_z;
    float4 skull_r;
    float4 eye_params;
    float4 eye_state;
    float4 eye_extra;
    float4 spin_geom;

    float4 fx_state;
    float4 fx_meow;
    float4 fx_impact;
    float4 fx_pts;
    float4 fx_head_proj;
    float4 fx_ear_r_proj;
    float4 fx_ripple;

    float4 pelvis_proj;
    float4 chest_proj;
    float4 nose_proj;
    float4 bbox;
    float4 mark_col;
    float4 render_opts;
    uint4  speech_packed;
};

struct GpuYarnUniforms {
    float vp_w;
    float vp_h;
    float center_x;
    float center_y;
    float radius;
    float ground_y;
    float ball_y;
    uint  tail_count;
    float4 mat_row0;
    float4 mat_row1;
    float4 mat_row2;
    float4 tail_pts[15];
};

struct GpuRect {
    float4 rect; // x0, y0, x1, y1 in screen pts
    float4 vp;   // vp_w, vp_h, 0, 0
};

struct GpuDotUniforms {
    float4 geom; // cx, cy, radius, border
    float4 opts; // alpha, press_scale, shadow_a, 0
};

struct VSOut {
    float4 pos [[position]];
    float2 px;
};

vertex VSOut vs_rect(uint vid [[vertex_id]], constant GpuRect &r [[buffer(0)]]) {
    float u = (vid & 1u) ? 1.0f : 0.0f;
    float v = (vid & 2u) ? 1.0f : 0.0f;
    float2 px = float2(mix(r.rect.x, r.rect.z, u), mix(r.rect.y, r.rect.w, v));
    float2 ndc = float2((px.x / r.vp.x) * 2.0f - 1.0f, 1.0f - (px.y / r.vp.y) * 2.0f);
    VSOut out;
    out.pos = float4(ndc, 0.0f, 1.0f);
    out.px = px;
    return out;
}

inline float smin_quad(float a, float b, float k) {
    if (k <= 0.0f) return min(a, b);
    float h = max(k - abs(a - b), 0.0f) / k;
    return min(a, b) - h * h * k * 0.25f;
}

inline float sd_segment(float2 p, float2 a, float2 b) {
    float2 pa = p - a, ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-6f), 0.0f, 1.0f);
    return length(pa - ba * h);
}

inline float sd_capsule(float2 p, float2 a, float2 b, float r) {
    return sd_segment(p, a, b) - r;
}

inline float sd_heart(float2 p) {
    p.x = abs(p.x);
    p.y = -p.y + 0.5f;
    if (p.y + p.x > 1.0f) {
        return sqrt(dot(p - float2(0.25f, 0.75f), p - float2(0.25f, 0.75f))) - 0.35355339f;
    }
    return sqrt(min(
        dot(p - float2(0.0f, 1.0f), p - float2(0.0f, 1.0f)),
        dot(p - 0.5f * max(p.x + p.y, 0.0f), p - 0.5f * max(p.x + p.y, 0.0f))
    )) * sign(p.x - p.y);
}

inline float sd_star5(float2 p, float r, float rf) {
    const float2 k1 = float2(0.809016994375f, -0.587785252292f);
    const float2 k2 = float2(-k1.x, k1.y);
    p.y = -p.y;
    p.x = abs(p.x);
    p -= 2.0f * max(dot(k1, p), 0.0f) * k1;
    p -= 2.0f * max(dot(k2, p), 0.0f) * k2;
    p.x = abs(p.x);
    p.y -= r;
    float2 ba = rf * float2(-k1.y, k1.x) - float2(0.0f, 1.0f);
    float h = clamp(dot(p, ba) / dot(ba, ba), 0.0f, r);
    return length(p - ba * h) * sign(p.y * ba.x - p.x * ba.y);
}

inline float sd_triangle(float2 p, float2 p0, float2 p1, float2 p2) {
    float2 e0 = p1 - p0, e1 = p2 - p1, e2 = p0 - p2;
    float2 v0 = p - p0, v1 = p - p1, v2 = p - p2;
    float2 pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-6f), 0.0f, 1.0f);
    float2 pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-6f), 0.0f, 1.0f);
    float2 pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-6f), 0.0f, 1.0f);
    float s = sign(e0.x * e2.y - e0.y * e2.x);
    float2 d = min(min(float2(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x)),
                       float2(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x))),
                       float2(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x)));
    return -sqrt(d.x) * sign(d.y);
}

inline float4 blend_over(float4 dst, float4 src) {
    float a = src.a + dst.a * (1.0f - src.a);
    if (a < 1e-5f) return float4(0.0f);
    float3 rgb = (src.rgb * src.a + dst.rgb * dst.a * (1.0f - src.a)) / a;
    return float4(rgb, a);
}

inline float ellipse_sdf(float2 p, constant GpuEllipsoid &e, thread float &out_depth, thread float2 &out_nxy) {
    float2 d = p - float2(e.cx, e.cy);
    float q = d.x * d.x * e.inv_xx + 2.0f * d.x * d.y * e.inv_xy + d.y * d.y * e.inv_yy;
    float gx = e.inv_xx * d.x + e.inv_xy * d.y;
    float gy = e.inv_xy * d.x + e.inv_yy * d.y;
    float g = sqrt(gx * gx + gy * gy);
    if (q < 1.0f) {
        float cand = e.depth + e.grad_x * d.x + e.grad_y * d.y + sqrt(max(0.0f, (1.0f - q) * e.thick_sq));
        if (cand > out_depth) {
            out_depth = cand;
            float rf = sqrt(max(q, 0.0f));
            out_nxy = (g > 1e-5f) ? float2(gx / g, gy / g) * rf : float2(0.0f);
        }
    }
    float sq = sqrt(max(q, 1e-6f));
    return (q > 1e-5f) ? (sq - 1.0f) * sq / max(g, 1e-5f) : -e.rad_approx;
}

// Symmetric 2x2 square root S = sqrt(C) from inverse covariance inv(C)
inline float3 cov_sqrt_from_inv(float ixx, float ixy, float iyy) {
    float det_inv = max(ixx * iyy - ixy * ixy, 1e-12f);
    float3 cov = float3(iyy, -ixy, ixx) / det_inv;
    float det_c = max(cov.x * cov.z - cov.y * cov.y, 1e-10f);
    float sc = sqrt(det_c);
    float tr = sqrt(max(cov.x + cov.z + 2.0f * sc, 1e-6f));
    return float3(cov.x + sc, cov.y, cov.z + sc) / tr;
}

inline float eval_s_hull(
    float2 p,
    float2 c0, float2 c1,
    float3 S0, float3 S1,
    float t,
    thread float &out_q,
    thread float2 &out_d
) {
    float2 ct = mix(c0, c1, t);
    float3 St = mix(S0, S1, t);
    float detS = max(St.x * St.z - St.y * St.y, 1e-7f);
    float invS = 1.0f / detS;
    float2 d = p - ct;
    float2 u = float2(St.z * d.x - St.y * d.y, -St.y * d.x + St.x * d.y) * invS;
    float2 g = float2(St.z * u.x - St.y * u.y, -St.y * u.x + St.x * u.y) * invS;
    float q = dot(u, u);
    float sq = sqrt(max(q, 1e-6f));
    out_q = q;
    out_d = d;
    return (q > 1e-5f) ? (sq - 1.0f) * sq / max(length(g), 1e-5f) : -sqrt(detS);
}

// Convex-hull tapered capsule bridge between consecutive ellipsoids in a chain
inline float chain_hull_sdf(
    float2 p,
    constant GpuEllipsoid &e0,
    constant GpuEllipsoid &e1,
    thread float &out_depth,
    thread float2 &out_nxy
) {
    float2 c0 = float2(e0.cx, e0.cy);
    float2 c1 = float2(e1.cx, e1.cy);
    float2 dc = c1 - c0;
    float d2 = dot(dc, dc);
    if (d2 < 1e-4f) return 100.0f;

    float3 S0 = cov_sqrt_from_inv(e0.inv_xx, e0.inv_xy, e0.inv_yy);
    float3 S1 = cov_sqrt_from_inv(e1.inv_xx, e1.inv_xy, e1.inv_yy);

    float t0 = clamp(dot(p - c0, dc) / d2, 0.0f, 1.0f);
    float best_sd = 1e5f;
    float best_t = t0;
    float best_q = 2.0f;
    float2 best_d = float2(0.0f);

    for (int k = -2; k <= 2; ++k) {
        float tk = clamp(t0 + float(k) * 0.16f, 0.0f, 1.0f);
        float qk;
        float2 dk;
        float sdk = eval_s_hull(p, c0, c1, S0, S1, tk, qk, dk);
        if (sdk < best_sd) {
            best_sd = sdk;
            best_t = tk;
            best_q = qk;
            best_d = dk;
        }
    }
    // 1-step local bisection refinement for razor-straight ear/tail flanks
    for (float step = 0.07f; step >= 0.03f; step *= 0.5f) {
        for (int dir = -1; dir <= 1; dir += 2) {
            float tn = clamp(best_t + float(dir) * step, 0.0f, 1.0f);
            float qn;
            float2 dn;
            float sdn = eval_s_hull(p, c0, c1, S0, S1, tn, qn, dn);
            if (sdn < best_sd) {
                best_sd = sdn;
                best_t = tn;
                best_q = qn;
                best_d = dn;
            }
        }
    }

    if (best_q < 1.0f) {
        float z_t = mix(e0.depth, e1.depth, best_t);
        float gx_t = mix(e0.grad_x, e1.grad_x, best_t);
        float gy_t = mix(e0.grad_y, e1.grad_y, best_t);
        float th_t = mix(e0.thick_sq, e1.thick_sq, best_t);
        float cand = z_t + gx_t * best_d.x + gy_t * best_d.y + sqrt(max(0.0f, (1.0f - best_q) * th_t));
        if (cand > out_depth) {
            out_depth = cand;
            float3 St = mix(S0, S1, best_t);
            float invS = 1.0f / max(St.x * St.z - St.y * St.y, 1e-7f);
            float2 u_v = float2(St.z * best_d.x - St.y * best_d.y, -St.y * best_d.x + St.x * best_d.y) * invS;
            float2 g_v = float2(St.z * u_v.x - St.y * u_v.y, -St.y * u_v.x + St.x * u_v.y) * invS;
            float gl = length(g_v);
            float rf = sqrt(max(best_q, 0.0f));
            out_nxy = (gl > 1e-5f) ? (g_v / gl) * rf : float2(0.0f);
        }
    }
    return best_sd;
}

struct DecalFrame {
    float3 p0;
    float3 i1;
    float3 i2;
    float front_f;
    bool valid;
};

inline DecalFrame make_decal(constant GpuUniforms &u, float az, float el) {
    float3 r = u.skull_r.xyz;
    float3 hx = u.head_ax_x.xyz;
    float3 hy = u.head_ax_y.xyz;
    float3 hz = u.head_ax_z.xyz;
    float ca = cos(az), sa = sin(az);
    float ce = cos(el), se = sin(el);
    float3 dir = float3(sa * ce, se, ca * ce);
    float inv_n = rsqrt(dot(dir / r, dir / r));
    float3 p0 = dir * inv_n;

    float3 n_loc = normalize(p0 / (r * r));
    float3 i1 = normalize(float3(n_loc.z, 0.0f, -n_loc.x));
    if (length(float3(n_loc.z, 0.0f, -n_loc.x)) < 1e-4f) i1 = float3(1.0f, 0.0f, 0.0f);
    float3 i2 = cross(n_loc, i1);

    float fn_y = dot(float3(hx.y, hy.y, hz.y), n_loc);
    float fn_z = dot(float3(hx.z, hy.z, hz.z), n_loc);
    float front_f = (fn_y * SIN_E + fn_z * COS_E) / max(u.head_center.w, 1e-4f);

    DecalFrame df;
    df.p0 = p0;
    df.i1 = i1;
    df.i2 = i2;
    df.front_f = front_f;
    df.valid = front_f > 0.06f;
    return df;
}

inline float2 decal_project(constant GpuUniforms &u, DecalFrame df, float bx, float by, thread float &depth_out) {
    float3 r = u.skull_r.xyz;
    float3 q = df.p0 + df.i1 * bx + df.i2 * by;
    float inv = rsqrt(dot(q / r, q / r));
    q *= inv;
    float3 w = u.head_center.xyz + u.head_ax_x.xyz * q.x + u.head_ax_y.xyz * q.y + u.head_ax_z.xyz * q.z;
    depth_out = w.z * COS_E + w.y * SIN_E;
    return float2(w.x, w.z * SIN_E - w.y * COS_E);
}

inline float hash11(float n) {
    float f = sin(n * 127.1f + 3.7f) * 43758.5453f;
    return fract(f) * 2.0f - 1.0f;
}

// Hand-drawn bowed speech bubble glyph distance matching oV & Rq
inline float sd_glyph(char ch, float2 p, float idx, float boil) {
    float d = 1e5f;
    auto seg = [&](float2 a, float2 b, float k) {
        float2 jit = float2(hash11(idx * 40.0f + boil + k), hash11(idx * 40.0f + boil + k + 0.5f)) * 0.032f;
        float2 q0 = a + jit;
        float2 q1 = b - jit;
        return sd_segment(p, q0, q1);
    };
    if (ch == 'M') {
        d = min(d, seg(float2(0.04f, 1.0f), float2(0.14f, 0.02f), 1.0f));
        d = min(d, seg(float2(0.14f, 0.02f), float2(0.50f, 0.65f), 2.0f));
        d = min(d, seg(float2(0.50f, 0.65f), float2(0.86f, 0.0f), 3.0f));
        d = min(d, seg(float2(0.86f, 0.0f), float2(0.96f, 0.98f), 4.0f));
    } else if (ch == 'E') {
        d = min(d, seg(float2(0.90f, 0.05f), float2(0.12f, 0.06f), 1.0f));
        d = min(d, seg(float2(0.12f, 0.06f), float2(0.10f, 0.95f), 2.0f));
        d = min(d, seg(float2(0.10f, 0.95f), float2(0.92f, 0.93f), 3.0f));
        d = min(d, seg(float2(0.11f, 0.50f), float2(0.76f, 0.48f), 4.0f));
    } else if (ch == 'O') {
        float2 q = (p - 0.5f) / float2(0.43f, 0.48f);
        d = abs((length(q) - 1.0f) * 0.44f);
    } else if (ch == 'W') {
        d = min(d, seg(float2(0.04f, 0.04f), float2(0.24f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.24f, 0.98f), float2(0.50f, 0.28f), 2.0f));
        d = min(d, seg(float2(0.50f, 0.28f), float2(0.76f, 0.97f), 3.0f));
        d = min(d, seg(float2(0.76f, 0.97f), float2(0.96f, 0.02f), 4.0f));
    } else if (ch == '!') {
        d = min(d, seg(float2(0.51f, 0.02f), float2(0.49f, 0.56f), 1.0f));
        d = min(d, length(p - float2(0.49f, 0.94f)));
    } else if (ch == 'F') {
        d = min(d, seg(float2(0.88f, 0.05f), float2(0.15f, 0.05f), 1.0f));
        d = min(d, seg(float2(0.15f, 0.05f), float2(0.15f, 0.98f), 2.0f));
        d = min(d, seg(float2(0.15f, 0.50f), float2(0.75f, 0.50f), 3.0f));
    } else if (ch == 'A') {
        d = min(d, seg(float2(0.05f, 0.98f), float2(0.50f, 0.02f), 1.0f));
        d = min(d, seg(float2(0.50f, 0.02f), float2(0.95f, 0.98f), 2.0f));
        d = min(d, seg(float2(0.25f, 0.64f), float2(0.75f, 0.64f), 3.0f));
    } else if (ch == 'R') {
        d = min(d, seg(float2(0.15f, 0.98f), float2(0.15f, 0.02f), 1.0f));
        d = min(d, seg(float2(0.15f, 0.02f), float2(0.75f, 0.15f), 2.0f));
        d = min(d, seg(float2(0.75f, 0.15f), float2(0.75f, 0.45f), 3.0f));
        d = min(d, seg(float2(0.75f, 0.45f), float2(0.15f, 0.52f), 4.0f));
        d = min(d, seg(float2(0.42f, 0.52f), float2(0.90f, 0.98f), 5.0f));
    } else if (ch == 'S') {
        d = min(d, seg(float2(0.85f, 0.12f), float2(0.40f, 0.03f), 1.0f));
        d = min(d, seg(float2(0.40f, 0.03f), float2(0.15f, 0.28f), 2.0f));
        d = min(d, seg(float2(0.15f, 0.28f), float2(0.85f, 0.72f), 3.0f));
        d = min(d, seg(float2(0.85f, 0.72f), float2(0.55f, 0.97f), 4.0f));
        d = min(d, seg(float2(0.55f, 0.97f), float2(0.10f, 0.85f), 5.0f));
    } else if (ch == 'Q') {
        float2 q = (p - 0.5f) / float2(0.42f, 0.48f);
        d = abs((length(q) - 1.0f) * 0.44f);
        d = min(d, seg(float2(0.55f, 0.65f), float2(0.95f, 1.02f), 2.0f));
    } else if (ch == 'U') {
        d = min(d, seg(float2(0.12f, 0.02f), float2(0.18f, 0.85f), 1.0f));
        d = min(d, seg(float2(0.18f, 0.85f), float2(0.50f, 0.98f), 2.0f));
        d = min(d, seg(float2(0.50f, 0.98f), float2(0.82f, 0.85f), 3.0f));
        d = min(d, seg(float2(0.82f, 0.85f), float2(0.88f, 0.02f), 4.0f));
    } else if (ch == 'K') {
        d = min(d, seg(float2(0.15f, 0.02f), float2(0.15f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.88f, 0.02f), float2(0.18f, 0.54f), 2.0f));
        d = min(d, seg(float2(0.38f, 0.42f), float2(0.90f, 0.98f), 3.0f));
    } else if (ch == 'T') {
        d = min(d, seg(float2(0.05f, 0.05f), float2(0.95f, 0.05f), 1.0f));
        d = min(d, seg(float2(0.50f, 0.05f), float2(0.50f, 0.98f), 2.0f));
    } else if (ch == 'H') {
        d = min(d, seg(float2(0.15f, 0.02f), float2(0.15f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.85f, 0.02f), float2(0.85f, 0.98f), 2.0f));
        d = min(d, seg(float2(0.15f, 0.50f), float2(0.85f, 0.50f), 3.0f));
    } else if (ch == 'P') {
        d = min(d, seg(float2(0.15f, 0.98f), float2(0.15f, 0.02f), 1.0f));
        d = min(d, seg(float2(0.15f, 0.05f), float2(0.80f, 0.12f), 2.0f));
        d = min(d, seg(float2(0.80f, 0.12f), float2(0.80f, 0.45f), 3.0f));
        d = min(d, seg(float2(0.80f, 0.45f), float2(0.15f, 0.54f), 4.0f));
    } else if (ch == 'B') {
        d = min(d, seg(float2(0.16f, 0.02f), float2(0.16f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.16f, 0.04f), float2(0.76f, 0.14f), 2.0f));
        d = min(d, seg(float2(0.76f, 0.14f), float2(0.72f, 0.44f), 3.0f));
        d = min(d, seg(float2(0.72f, 0.44f), float2(0.16f, 0.48f), 4.0f));
        d = min(d, seg(float2(0.74f, 0.49f), float2(0.86f, 0.72f), 5.0f));
        d = min(d, seg(float2(0.86f, 0.72f), float2(0.76f, 0.96f), 6.0f));
        d = min(d, seg(float2(0.76f, 0.96f), float2(0.16f, 0.98f), 7.0f));
    } else if (ch == 'C') {
        d = min(d, seg(float2(0.86f, 0.14f), float2(0.48f, 0.03f), 1.0f));
        d = min(d, seg(float2(0.48f, 0.03f), float2(0.16f, 0.28f), 2.0f));
        d = min(d, seg(float2(0.16f, 0.28f), float2(0.16f, 0.74f), 3.0f));
        d = min(d, seg(float2(0.16f, 0.74f), float2(0.48f, 0.97f), 4.0f));
        d = min(d, seg(float2(0.48f, 0.97f), float2(0.86f, 0.86f), 5.0f));
    } else if (ch == 'D') {
        d = min(d, seg(float2(0.16f, 0.02f), float2(0.16f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.16f, 0.04f), float2(0.78f, 0.20f), 2.0f));
        d = min(d, seg(float2(0.78f, 0.20f), float2(0.84f, 0.50f), 3.0f));
        d = min(d, seg(float2(0.84f, 0.50f), float2(0.78f, 0.80f), 4.0f));
        d = min(d, seg(float2(0.78f, 0.80f), float2(0.16f, 0.96f), 5.0f));
    } else if (ch == 'G') {
        d = min(d, seg(float2(0.86f, 0.14f), float2(0.48f, 0.03f), 1.0f));
        d = min(d, seg(float2(0.48f, 0.03f), float2(0.16f, 0.30f), 2.0f));
        d = min(d, seg(float2(0.16f, 0.30f), float2(0.16f, 0.74f), 3.0f));
        d = min(d, seg(float2(0.16f, 0.74f), float2(0.52f, 0.97f), 4.0f));
        d = min(d, seg(float2(0.52f, 0.97f), float2(0.86f, 0.82f), 5.0f));
        d = min(d, seg(float2(0.86f, 0.82f), float2(0.86f, 0.52f), 6.0f));
        d = min(d, seg(float2(0.86f, 0.52f), float2(0.50f, 0.52f), 7.0f));
    } else if (ch == 'I') {
        d = min(d, seg(float2(0.24f, 0.05f), float2(0.76f, 0.05f), 1.0f));
        d = min(d, seg(float2(0.50f, 0.05f), float2(0.50f, 0.96f), 2.0f));
        d = min(d, seg(float2(0.24f, 0.96f), float2(0.76f, 0.96f), 3.0f));
    } else if (ch == 'J') {
        d = min(d, seg(float2(0.78f, 0.04f), float2(0.76f, 0.80f), 1.0f));
        d = min(d, seg(float2(0.76f, 0.80f), float2(0.46f, 0.97f), 2.0f));
        d = min(d, seg(float2(0.46f, 0.97f), float2(0.18f, 0.78f), 3.0f));
    } else if (ch == 'L') {
        d = min(d, seg(float2(0.18f, 0.02f), float2(0.18f, 0.96f), 1.0f));
        d = min(d, seg(float2(0.18f, 0.96f), float2(0.88f, 0.94f), 2.0f));
    } else if (ch == 'N') {
        d = min(d, seg(float2(0.14f, 0.98f), float2(0.14f, 0.02f), 1.0f));
        d = min(d, seg(float2(0.14f, 0.02f), float2(0.86f, 0.98f), 2.0f));
        d = min(d, seg(float2(0.86f, 0.98f), float2(0.86f, 0.02f), 3.0f));
    } else if (ch == 'V') {
        d = min(d, seg(float2(0.08f, 0.04f), float2(0.50f, 0.98f), 1.0f));
        d = min(d, seg(float2(0.50f, 0.98f), float2(0.92f, 0.04f), 2.0f));
    } else if (ch == 'X') {
        d = min(d, seg(float2(0.12f, 0.04f), float2(0.88f, 0.96f), 1.0f));
        d = min(d, seg(float2(0.88f, 0.04f), float2(0.12f, 0.96f), 2.0f));
    } else if (ch == 'Y') {
        d = min(d, seg(float2(0.08f, 0.04f), float2(0.50f, 0.50f), 1.0f));
        d = min(d, seg(float2(0.92f, 0.04f), float2(0.50f, 0.50f), 2.0f));
        d = min(d, seg(float2(0.50f, 0.50f), float2(0.50f, 0.98f), 3.0f));
    } else if (ch == 'Z') {
        d = min(d, seg(float2(0.12f, 0.05f), float2(0.88f, 0.05f), 1.0f));
        d = min(d, seg(float2(0.88f, 0.05f), float2(0.12f, 0.95f), 2.0f));
        d = min(d, seg(float2(0.12f, 0.95f), float2(0.88f, 0.95f), 3.0f));
    }
    return d;
}

fragment float4 fs_pet(
    VSOut in [[stage_in]],
    constant GpuUniforms &u [[buffer(0)]],
    constant GpuEllipsoid *ell [[buffer(1)]],
    constant GpuDecalSeg *decals [[buffer(2)]]
) {
    float2 p = (in.px - float2(u.anchor_x, u.anchor_y)) / max(u.scale, 1e-4f);
    if (p.x < u.bbox.x || p.x > u.bbox.z || p.y < u.bbox.y || p.y > u.bbox.w) {
        return float4(0.0f);
    }
    float aa = 1.0f / max(u.scale, 0.5f);
    float4 col = float4(0.0f);

    // 1. Soft Directional Contact Ground Shadow (continuous along chains matching oq)
    if (u.shadow_alpha > 0.002f) {
        float2 sp = float2(p.x, p.y / SIN_E);
        float sh_d = 1e5f;
        float sh_s = max(u.shadow_scale, 0.1f);
        for (uint i = 0; i < u.count; ++i) {
            constant GpuEllipsoid &e = ell[i];
            float2 sc = float2(e.sh_cx, e.sh_cy / SIN_E) * sh_s;
            uint nxt = (e.rim_mode >> 8) & 0xFFu;
            if (nxt > 0 && nxt - 1 < u.count) {
                constant GpuEllipsoid &e1 = ell[nxt - 1];
                float2 sc1 = float2(e1.sh_cx, e1.sh_cy / SIN_E) * sh_s;
                float r0 = max(e.sh_r, 1.0f) * sh_s;
                float r1 = max(e1.sh_r, 1.0f) * sh_s;
                float2 ab = sc1 - sc;
                float ab2 = dot(ab, ab);
                float t = (ab2 > 1e-5f) ? clamp(dot(sp - sc, ab) / ab2, 0.0f, 1.0f) : 0.0f;
                sh_d = min(sh_d, length(sp - mix(sc, sc1, t)) - mix(r0, r1, t));
            } else {
                float2 d = (sp - sc) / sh_s;
                if (dot(d, d) > (e.sh_r + 10.0f) * (e.sh_r + 10.0f)) continue;
                float q = d.x * d.x * e.sh_xx + 2.0f * d.x * d.y * e.sh_xy + d.y * d.y * e.sh_yy;
                float sd = (sqrt(max(q, 1e-6f)) - 1.0f) * max(e.sh_r, 1.0f) * sh_s;
                sh_d = min(sh_d, sd);
            }
        }
        float sh_soft = 1.0f - smoothstep(-4.2f, 5.0f, sh_d);
        if (sh_soft > 0.001f) {
            col = blend_over(col, float4(0.0f, 0.0f, 0.0f, u.shadow_alpha * sh_soft));
        }
    }

    // Click hit ground ripple (dual dark/light ring so it reads clearly on #EAEAEA and Dark Mode)
    if (u.fx_ripple.z > 0.001f && u.fx_ripple.z < 1.0f) {
        float rt = u.fx_ripple.z;
        float ease = 1.0f - pow(1.0f - rt, 3.0f);
        float rad = (8.0f + 36.0f * ease) * u.fx_impact.w;
        float2 rp = (p - u.fx_ripple.xy) * float2(1.0f, 1.0f / SIN_E);
        float rd = length(rp) - rad;
        float fade = 1.0f - rt;
        float fill_mask = 1.0f - smoothstep(-aa, aa, rd);
        float fill_a = 0.11f * fade * fill_mask;
        float ring_w = (2.8f * fade + 0.8f) * u.fx_impact.w;
        float half_w = ring_w * 0.5f;
        float dark_a = 0.28f * fade * (1.0f - smoothstep(half_w + 0.9f - aa, half_w + 0.9f + aa, abs(rd)));
        float bright_a = 0.86f * fade * (1.0f - smoothstep(half_w - aa, half_w + aa, abs(rd)));
        col = blend_over(col, float4(0.0f, 0.0f, 0.0f, fill_a));
        col = blend_over(col, float4(0.08f, 0.08f, 0.08f, dark_a));
        col = blend_over(col, float4(0.965f, 0.965f, 0.953f, bright_a));
    }

    // 2. Back FX (Purr waves & back stars)
    float fx_ph = fract(u.fx_meow.w);
    if (u.fx_state.w > 0.01f) {
        float2 pc = mix(u.chest_proj.xy, u.fx_head_proj.xy, 0.15f);
        for (int s = -1; s <= 1; s += 2) {
            for (int k = 0; k < 3; ++k) {
                float m = fract(fx_ph * 2.0f + float(k) / 3.0f);
                float a = smoothstep(0.0f, 0.25f, m) * (1.0f - smoothstep(0.55f, 1.0f, m)) * u.fx_state.w;
                if (a < 0.02f) continue;
                float r = 29.0f + m * 11.0f;
                float2 center = float2(pc.x + float(s) * 2.0f, pc.y);
                float2 dp = p - center;
                float ang = atan2(dp.y, dp.x);
                bool in_arc = (s > 0) ? (abs(ang) < 0.3f) : (abs(abs(ang) - PI) < 0.3f);
                if (in_arc) {
                    float d = abs(length(dp) - r);
                    float w = smoothstep(0.9f + aa, 0.9f - aa, d);
                    col = blend_over(col, float4(0.55f, 0.55f, 0.55f, a * w));
                }
            }
        }
    }

    if (u.fx_state.z > 0.01f) {
        float st_r = 24.0f * (0.7f + 0.3f * u.fx_state.z);
        float st_y = u.head_center.y + 40.0f;
        for (int i = 0; i < 5; ++i) {
            float ang = (float(i) / 5.0f + fx_ph) * TAU;
            float3 sp3 = float3(u.head_center.x + cos(ang) * st_r, st_y + 1.5f * sin(ang * 2.0f), u.head_center.z + sin(ang) * st_r);
            if (sp3.z >= u.head_center.z) continue;
            float2 sp2 = float2(sp3.x, sp3.z * SIN_E - sp3.y * COS_E);
            float m = 4.1f * (0.85f + 0.15f * (sp3.z - u.head_center.z) / st_r) * mix(0.4f, 1.0f, u.fx_state.z);
            float d = sd_star5(p - sp2, m, 0.52f);
            float sa = clamp(u.fx_state.z * 1.5f, 0.0f, 1.0f);
            col = blend_over(col, float4(0.965f, 0.965f, 0.953f, sa * smoothstep(1.3f + aa, 1.3f - aa, d)));
            col = blend_over(col, float4(0.918f, 0.718f, 0.235f, sa * smoothstep(aa, -aa, d)));
        }
    }

    // 3. Evaluate SDF per body part using continuous chain convex-hulls + depth
    float d_part[12];
    float z_part[12];
    for (int i = 0; i < 12; ++i) {
        d_part[i] = 100.0f;
        z_part[i] = -1e8f;
    }
    float d_accent_m = 100.0f, z_accent_m = -1e8f;
    float d_sock_m = 100.0f, z_sock_m = -1e8f;
    float d_nose_m = 100.0f, z_nose_m = -1e8f;
    float d_mark_m = 100.0f, z_mark_m = -1e8f;
    float d_ear_m = 100.0f, z_ear_m = -1e8f;
    float d_tongue_m = 100.0f, z_tongue_m = -1e8f;
    float surf_z = -1e8f;
    float2 nrm_acc = float2(0.0f);
    float nrm_w = 0.0f;
    auto acc_nrm = [&](float score, float2 tn) {
        if (score > surf_z) {
            float rescale = (surf_z > -1e7f) ? exp(surf_z - score) : 0.0f;
            nrm_acc = nrm_acc * rescale + tn;
            nrm_w = nrm_w * rescale + 1.0f;
            surf_z = score;
        } else if (score > surf_z - 7.0f) {
            float w = exp(score - surf_z);
            nrm_acc += tn * w;
            nrm_w += w;
        }
    };

    for (uint i = 0; i < u.count; ++i) {
        constant GpuEllipsoid &e = ell[i];
        uint pid = min(e.part_id & 0xFu, 11u);
        uint pflags = e.part_id;
        float k_intra = (pid == 6u && (pflags & (1u << 10)) == 0u) ? 1.6f : (pid == 11u) ? 2.0f : (pid == 0u) ? 1.2f : 0.0f;
        float2 d = p - float2(e.cx, e.cy);
        if (dot(d, d) <= e.bound_r2) {
            float tz = -1e8f;
            float2 tn = float2(0.0f);
            float sd = ellipse_sdf(p, e, tz, tn);
            d_part[pid] = (k_intra > 0.0f) ? smin_quad(d_part[pid], sd, k_intra) : min(d_part[pid], sd);
            z_part[pid] = max(z_part[pid], tz);
            if (sd < 1.8f) { acc_nrm(tz * 0.44f - max(sd, 0.0f) * 1.25f, tn); }
            if ((pflags & (1u << 8)) != 0u) { d_accent_m = (pid == 6u) ? smin_quad(d_accent_m, sd, 1.4f) : min(d_accent_m, sd); z_accent_m = max(z_accent_m, tz); }
            if ((pflags & (1u << 9)) != 0u) { d_sock_m = min(d_sock_m, sd); z_sock_m = max(z_sock_m, tz); }
            if ((pflags & (1u << 10)) != 0u) { d_nose_m = min(d_nose_m, sd); z_nose_m = max(z_nose_m, tz); }
            if ((pflags & (1u << 11)) != 0u) { d_mark_m = (pid == 6u || pid == 11u) ? smin_quad(d_mark_m, sd, 1.4f) : min(d_mark_m, sd); z_mark_m = max(z_mark_m, tz); }
            if ((pflags & (1u << 12)) != 0u) { d_ear_m = min(d_ear_m, sd); z_ear_m = max(z_ear_m, tz); }
            if ((pflags & (1u << 13)) != 0u) { d_tongue_m = min(d_tongue_m, sd); z_tongue_m = max(z_tongue_m, tz); }
        }
        uint nxt = (e.rim_mode >> 8) & 0xFFu;
        if (nxt > 0 && nxt - 1 < u.count) {
            constant GpuEllipsoid &e1 = ell[nxt - 1];
            float r_guard = sqrt(max(e.bound_r2, e1.bound_r2)) + 6.0f;
            if (sd_segment(p, float2(e.cx, e.cy), float2(e1.cx, e1.cy)) <= r_guard) {
                float tz = -1e8f;
                float2 tn = float2(0.0f);
                float csd = chain_hull_sdf(p, e, e1, tz, tn);
                float k_chain = (pid == 6u) ? 1.6f : (pid == 11u) ? 2.0f : (pid == 0u) ? 1.2f : 0.0f;
                d_part[pid] = (k_chain > 0.0f) ? smin_quad(d_part[pid], csd, k_chain) : min(d_part[pid], csd);
                z_part[pid] = max(z_part[pid], tz);
                if (csd < 1.8f) { acc_nrm(tz * 0.44f - max(csd, 0.0f) * 1.25f, tn); }
                uint both_f = pflags & e1.part_id;
                if ((both_f & (1u << 8)) != 0u) { d_accent_m = min(d_accent_m, csd); z_accent_m = max(z_accent_m, tz); }
                if ((both_f & (1u << 9)) != 0u) { d_sock_m = min(d_sock_m, csd); z_sock_m = max(z_sock_m, tz); }
                if ((both_f & (1u << 11)) != 0u) { d_mark_m = min(d_mark_m, csd); z_mark_m = max(z_mark_m, tz); }
                if ((both_f & (1u << 12)) != 0u) { d_ear_m = min(d_ear_m, csd); z_ear_m = max(z_ear_m, tz); }
                if ((both_f & (1u << 13)) != 0u) { d_tongue_m = min(d_tongue_m, csd); z_tongue_m = max(z_tongue_m, tz); }
            }
        }
    }
    float2 surf_nxy = (nrm_w > 1e-5f) ? (nrm_acc / nrm_w) : float2(0.0f, -0.25f);

    float d_legs = d_part[1];
    float d_legs_st = d_part[1];
    for (int i = 2; i <= 4; ++i) {
        d_legs = smin_quad(d_legs, d_part[i], 2.2f);
        d_legs_st = smin_quad(d_legs_st, d_part[i], 3.4f);
    }
    float d_body_head = smin_quad(d_part[0], d_part[6], 4.4f);
    float d_body_legs = smin_quad(d_part[0], d_legs, max(u.leg_melt, 2.4f));
    float d_torso = smin_quad(d_body_head, d_body_legs, 2.8f);
    float d_ears = min(d_part[7], d_part[8]);
    // Preserve pointed ear tips while smoothing concave ear-to-skull joins
    float ear_k = u.ear_melt;
    float d_tip_min = min(length(p - u.fx_head_proj.zw), length(p - u.fx_ear_r_proj.xy));
    if (u.animal_id == 0 || u.animal_id == 5) {
        ear_k *= smoothstep(3.5f, 11.0f, d_tip_min);
    }
    float d_head_ears = smin_quad(d_part[6], d_ears, ear_k);
    float d_whole = smin_quad(d_torso, d_head_ears, 2.2f);
    d_whole = smin_quad(d_whole, d_part[5], 5.2f);
    d_whole = smin_quad(d_whole, d_part[11], 2.0f);
    d_whole = smin_quad(d_whole, d_part[9], 1.2f);
    d_whole = smin_quad(d_whole, d_part[10], 1.0f);

    // Concave-smoothed outer sticker SDF approximating Xq(1.7px blur) + zq(6-pass smoothing)
    float d_bh_st = smin_quad(d_part[0], d_part[6], 6.8f);
    float d_bl_st = smin_quad(d_part[0], d_legs_st, max(u.leg_melt, 3.8f) + 2.6f);
    float d_torso_st = smin_quad(d_bh_st, d_bl_st, 5.2f);
    float ear_k_st = max(u.ear_melt + 1.8f, 3.2f);
    if (u.animal_id == 0 || u.animal_id == 5) {
        ear_k_st *= smoothstep(2.5f, 9.5f, d_tip_min);
    }
    float d_ears_st = smin_quad(d_part[7], d_part[8], 2.2f * smoothstep(3.0f, 10.0f, d_tip_min));
    float d_he_st = smin_quad(d_part[6], d_ears_st, ear_k_st);
    float d_sticker = smin_quad(d_torso_st, d_he_st, 4.6f);
    d_sticker = smin_quad(d_sticker, d_part[5], 7.0f);
    d_sticker = smin_quad(d_sticker, d_part[11], 3.2f);
    d_sticker = smin_quad(d_sticker, d_part[9], 2.4f);
    d_sticker = smin_quad(d_sticker, d_part[10], 2.2f);

    // 4. Sticker outline + Fur + Decals + Rim + Face
    float sticker_cov = smoothstep(u.outline_px + aa * 0.65f, u.outline_px - aa * 0.65f, d_sticker);
    if (sticker_cov > 0.001f) {
        col = blend_over(col, float4(0.965f, 0.965f, 0.953f, sticker_cov));
    }

    float fur_cov = smoothstep(aa * 0.60f, -aa * 0.60f, d_whole);
    if (fur_cov > 0.001f) {
        float3 fur = u.fur_col.rgb;

        int top_part = 0;
        float max_z = z_part[0];
        for (int pid = 1; pid < 12; ++pid) {
            if (d_part[pid] < 1.2f && z_part[pid] > max_z) {
                max_z = z_part[pid];
                top_part = pid;
            }
        }

        // Dogs have dark floppy ears filled cleanly + exact 3D snout/nose/sock fills
        if (u.animal_id >= 1 && u.animal_id <= 3) {
            if (top_part == 7 || top_part == 8) {
                fur = mix(fur, u.ear_col.rgb, 1.0f - smoothstep(-0.4f, 0.5f, d_ears));
            }
            if (top_part == 6 && d_accent_m < 0.8f && z_accent_m + 3.5f >= z_part[6]) {
                float halo_k = (u.animal_id == 3)
                    ? (1.0f - smoothstep(1.5f, 2.4f, d_accent_m)) * smoothstep(-0.2f, 0.6f, d_accent_m)
                    : 0.0f;
                if (u.animal_id == 3 && halo_k > 0.01f) {
                    fur = mix(fur, u.fur_col.rgb, halo_k);
                }
                float tan_cov = 1.0f - smoothstep(-aa * 0.55f, aa * 0.55f, d_accent_m);
                fur = mix(fur, u.accent_col.rgb, tan_cov);
            }
            if (u.animal_id == 3 && top_part >= 1 && top_part <= 4 && d_sock_m < 1.6f && z_sock_m + 0.5f >= z_part[top_part]) {
                float fur_ring = (1.0f - smoothstep(0.45f, 1.35f, d_sock_m)) * smoothstep(-0.2f, 0.5f, d_sock_m);
                fur = mix(fur, u.fur_col.rgb, fur_ring);
                fur = mix(fur, u.accent_col.rgb, 1.0f - smoothstep(-aa * 0.55f, aa * 0.55f, d_sock_m));
            }
            if (top_part == 6 && d_nose_m < 0.8f && z_nose_m + 4.0f >= z_part[6]) {
                fur = mix(fur, u.nose_col.rgb, 1.0f - smoothstep(-aa * 0.55f, aa * 0.55f, d_nose_m));
            }
        } else if (u.animal_id == 0 || u.animal_id >= 6) {
            // Depth-ordered multi-material surface flags for cats, big cats, wild mammals, birds, amphibians & arachnids
            float cur_mat_z = -1e7f;
            auto apply_mat = [&](float dm, float zm, float z_bias, float3 mc) {
                if (dm < 0.8f && zm + 3.2f >= max_z && (zm + z_bias) >= cur_mat_z) {
                    cur_mat_z = zm + z_bias;
                    fur = mix(fur, mc, 1.0f - smoothstep(-aa * 0.55f, aa * 0.55f, dm));
                }
            };
            apply_mat(d_accent_m, z_accent_m, 0.0f, u.accent_col.rgb);
            apply_mat(d_ear_m, z_ear_m, 0.0f, u.ear_col.rgb);
            apply_mat(d_mark_m, z_mark_m, 0.0f, u.mark_col.rgb);
            apply_mat(d_tongue_m, z_tongue_m, 0.8f, u.tongue_col.rgb);
            apply_mat(d_nose_m, z_nose_m, 0.9f, u.nose_col.rgb);
        }

        // Hamster & Rabbit crisp 3D surface petal face masks, rounded 3D belly patches, and Hamster pink paws
        if (u.animal_id == 4 || u.animal_id == 5) {
            if (u.animal_id == 4 && top_part >= 1 && top_part <= 4 && d_accent_m < 0.8f) {
                fur = mix(fur, u.ear_col.rgb, 1.0f - smoothstep(-aa * 0.55f, aa * 0.55f, d_accent_m));
            }
            if (top_part == 6) {
                // Exact camera-ray / 3D unit-ellipsoid intersection on skull+cheeks in head frame
                float3 cam_r = float3(1.0f, 0.0f, 0.0f);
                float3 cam_d = float3(0.0f, -COS_E, SIN_E);
                float3 cam_f = float3(0.0f, SIN_E, COS_E);
                float3 ax_u = normalize(u.head_ax_x.xyz);
                float3 ay_u = normalize(u.head_ax_y.xyz);
                float3 az_u = normalize(u.head_ax_z.xyz);
                float hs = max(u.head_center.w, 0.1f);
                float3 mask_mul = (u.animal_id == 4) ? float3(1.14f, 1.06f, 1.05f) : float3(1.08f, 1.06f, 1.05f);
                float3 sr = u.skull_r.xyz * hs * mask_mul;
                float2 d0 = p - u.fx_head_proj.xy;
                float3 O = float3(
                    dot(ax_u, cam_r) * d0.x + dot(ax_u, cam_d) * d0.y,
                    dot(ay_u, cam_r) * d0.x + dot(ay_u, cam_d) * d0.y,
                    dot(az_u, cam_r) * d0.x + dot(az_u, cam_d) * d0.y
                ) / sr;
                float3 D = float3(dot(ax_u, cam_f), dot(ay_u, cam_f), dot(az_u, cam_f)) / sr;
                float aa_r = max(dot(D, D), 1e-6f);
                float bb_r = dot(O, D);
                float cc_r = dot(O, O) - 1.0f;
                float disc = bb_r * bb_r - aa_r * cc_r;
                float s_hit = (disc >= 0.0f) ? (-bb_r + sqrt(disc)) / aa_r : -bb_r / aa_r;
                float3 qv = normalize(O + s_hit * D);
                float d_cap = (u.animal_id == 4)
                    ? max(dot(qv, normalize(float3(0.62f, -0.50f, 0.62f))) - 0.79f,
                      max(dot(qv, normalize(float3(-0.62f, -0.50f, 0.62f))) - 0.79f,
                          dot(qv, normalize(float3(0.0f, -0.60f, 1.0f))) - 0.82f))
                    : max(dot(qv, normalize(float3(0.30f, -0.52f, 0.85f))) - 0.86f,
                          dot(qv, normalize(float3(-0.30f, -0.52f, 0.85f))) - 0.86f);
                float mask_cov = smoothstep(-0.018f, 0.018f, d_cap);
                fur = mix(fur, u.accent_col.rgb, mask_cov);
            }
            if (top_part == 0) {
                // Exact 3D torso surface normal for crisp spherical-cap belly patch (tA in JS)
                float2 pel2 = u.pelvis_proj.xy;
                float2 che2 = u.chest_proj.xy;
                float3 pel3 = float3(pel2.x, -pel2.y * COS_E + u.pelvis_proj.z * SIN_E, pel2.y * SIN_E + u.pelvis_proj.z * COS_E);
                float3 che3 = float3(che2.x, -che2.y * COS_E + u.chest_proj.z * SIN_E, che2.y * SIN_E + u.chest_proj.z * COS_E);
                float3 mid3 = mix(pel3, che3, (u.animal_id == 4) ? 0.50f : 0.55f);
                float3 sp_dir = che3 - pel3;
                float sp_len = length(sp_dir);
                float3 b_v = (sp_len > 1e-3f) ? (sp_dir / sp_len) : float3(0.0f, 1.0f, 0.0f);
                float3 surf3 = float3(p.x, -p.y * COS_E + z_part[0] * SIN_E, p.y * SIN_E + z_part[0] * COS_E);
                float up_k = smoothstep(0.05f, 0.85f, b_v.y);
                float b_rad = (u.animal_id == 4) ? 18.5f : 17.5f;
                float3 d_surf = surf3 - mid3;
                float v_comp = dot(d_surf, b_v);
                float3 p_perp = d_surf - b_v * v_comp;
                float3 q_body = normalize(b_v * (v_comp / (sp_len * 0.5f + b_rad)) + p_perp / b_rad);
                if (u.animal_id == 4) {
                    float3 bel_dir = normalize(float3(0.0f, -1.0f, mix(0.35f, 0.10f, up_k)));
                    float bel_th = mix(0.56f, 0.42f, up_k);
                    float bel_cov = smoothstep(-0.025f, 0.025f, dot(q_body, bel_dir) - bel_th);
                    fur = mix(fur, u.accent_col.rgb, bel_cov);
                } else {
                    float3 bel_dir = normalize(float3(0.0f, -1.0f, 0.35f));
                    float bel_up = smoothstep(0.50f, 0.90f, up_k);
                    float bel_th = mix(0.95f, 0.50f, bel_up);
                    float bel_cov = smoothstep(-0.025f, 0.025f, dot(q_body, bel_dir) - bel_th);
                    fur = mix(fur, u.accent_col.rgb, bel_cov);
                }
            }
        }

        // Composite 3D-projected coat decals (tabby stripes, brows, pug swirl, rabbit inner ears & cotton tail)
        for (uint di = 0; di < u.decal_count; ++di) {
            constant GpuDecalSeg &dec = decals[di];
            if ((dec.flags & 0xC0000000u) != 0u) continue;
            uint pmask = dec.flags & 0xFFFu;
            if ((pmask & (1u << uint(top_part))) == 0u) continue;
            float tol = float((dec.flags >> 12) & 0x3Fu) * 0.25f;
            if (dec.depth + tol < max_z) continue;

            float2 ab = dec.p1 - dec.p0;
            float ab2 = dot(ab, ab);
            float t = (ab2 > 1e-4f) ? clamp(dot(p - dec.p0, ab) / ab2, 0.0f, 1.0f) : 0.0f;
            float r_t = mix(dec.r0, dec.r1, t);
            float dc = length(p - mix(dec.p0, dec.p1, t)) - r_t;
            float soft = aa * 0.55f;
            if (dc < soft) {
                float cov = dec.col.a * smoothstep(soft, -soft, dc);
                fur = mix(fur, dec.col.rgb, cov);
            }
        }

        // Subtle depth-tested interior crescent rim highlights (matching dq in playground_pretty.js)
        float edge_fade = smoothstep(-0.85f, -2.7f, d_whole);
        float rim_a = 0.0f;
        if (edge_fade > 0.01f) {
            for (int pid = 1; pid < 12; ++pid) {
                if (d_part[pid] >= 0.0f || d_part[pid] < -1.8f) continue;
                uint ex_mask = (pid == 6) ? ((1u << 6) | (1u << 7) | (1u << 8))
                             : (pid == 7 || pid == 8) ? ((1u << uint(pid)) | (1u << 6))
                                          : (1u << uint(pid));
                float bg_z = -1e8f;
                for (int other = 0; other < 12; ++other) {
                    if ((ex_mask & (1u << uint(other))) == 0u && d_part[other] < 0.8f) {
                        bg_z = max(bg_z, z_part[other]);
                    }
                }
                if (bg_z > -1e7f) {
                    float e_lo = (pid == 7 || pid == 8) ? 5.5f : (pid == 6) ? 1.2f : 0.8f;
                    float e_hi = (pid == 7 || pid == 8) ? 14.0f : (pid == 6) ? 6.0f : 4.0f;
                    float dz_w = smoothstep(e_lo, e_hi, z_part[pid] - bg_z) * edge_fade;
                    if (pid == 7 || pid == 8) {
                        float dt = length(p - ((pid == 7) ? u.fx_head_proj.zw : u.fx_ear_r_proj.xy));
                        dz_w *= 1.0f - smoothstep(7.0f, 15.0f, dt);
                    }
                    if (dz_w > 0.04f) {
                        float w_rim = max(0.65f * aa, 0.62f * dz_w);
                        float cov = dz_w
                            * smoothstep(-w_rim - aa * 0.50f, -w_rim + aa * 0.50f, d_part[pid])
                            * smoothstep(0.18f, -0.32f, d_part[pid]);
                        rim_a = max(rim_a, cov);
                    }
                }
            }
        }
        uint raw_coat = u.coat_id & 0xFFu;
        float rim_str = (raw_coat == 0u || u.animal_id == 0u) ? 0.50f : (u.animal_id == 4u) ? 0.16f : 0.34f;
        fur = mix(fur, u.rim_col.rgb, rim_a * rim_str);

        // Smooth volumetric plush lighting always enabled (no seam-crevice ring artifacts)
        {
            float3 s_nrm = normalize(float3(surf_nxy, sqrt(max(1.0f - dot(surf_nxy, surf_nxy), 0.08f))));
            float ndotl = dot(s_nrm, normalize(float3(-0.36f, -0.58f, 0.72f)));
            float diff = clamp(ndotl * 0.40f + 0.68f, 0.0f, 1.0f);
            float chin_ao = 1.0f;
            if (top_part != 6 && top_part != 7 && top_part != 8 && u.render_opts.w < 0.5f && d_part[6] < 13.0f && p.y > u.fx_head_proj.y - 2.0f) {
                float head_prox = 1.0f - smoothstep(-1.0f, 11.0f, d_part[6]);
                chin_ao = 1.0f - 0.16f * head_prox * smoothstep(0.0f, 8.0f, p.y - u.fx_head_proj.y);
            }
            float shade = clamp(diff * chin_ao, 0.24f, 1.0f);
            float max_c = max(fur.r, max(fur.g, fur.b));
            float light_k = smoothstep(0.70f, 0.94f, max_c);
            float3 shadow_tint = mix(fur * float3(0.76f, 0.73f, 0.79f), fur * float3(0.85f, 0.83f, 0.89f), light_k);
            float shadow_k = smoothstep(0.64f, 0.24f, shade) * mix(1.0f, 0.72f, light_k);
            float key_k = smoothstep(0.72f, 0.98f, shade);
            fur = mix(fur, shadow_tint, shadow_k);
            fur = mix(fur, min(float3(1.0f), fur + float3(0.10f, 0.10f, 0.11f)), key_k * smoothstep(0.35f, 0.02f, max_c));
            fur = mix(fur, mix(fur, float3(1.0f), 0.12f), key_k * smoothstep(0.12f, 0.55f, max_c) * (1.0f - 0.5f * light_k));
        }

        float4 face_col = float4(fur, 1.0f);

        // Unified 3D Surface Eyes (matching mV parametric eye curve + dizzy spiral)
        float eye_az = u.skull_r.w;
        float eye_el = u.eye_params.x;
        float eye_r = u.eye_params.y;
        float eye_w = u.eye_params.z;
        float eye_open = u.eye_params.w;
        float look_x = u.eye_state.x * 0.09f;
        float look_y = u.eye_state.y * 0.09f;
        float happy = u.eye_state.z;
        float dizzy = u.eye_state.w;

        for (int side = -1; side <= 1; side += 2) {
            if (u.render_opts.w > 0.5f) break;
            DecalFrame df = make_decal(u, float(side) * eye_az + look_x, eye_el + look_y);
            float b_vis_raw = smoothstep(0.18f, 0.36f, df.front_f);
            if (b_vis_raw <= 0.01f) continue;

            float dz_c;
            float2 ec = decal_project(u, df, 0.0f, 0.0f, dz_c);
            if (top_part != 6 && dz_c + 1.2f < max_z) continue;

            float2 du_x = decal_project(u, df, 1.0f, 0.0f, dz_c) - ec;
            float2 du_y = decal_project(u, df, 0.0f, 1.0f, dz_c) - ec;
            float det = du_x.x * du_y.y - du_x.y * du_y.x;
            if (abs(det) <= 0.14f) continue;
            float b_vis = b_vis_raw * smoothstep(0.14f, 0.32f, abs(det));
            float2 dp = p - ec;
            float lx = ( dp.x * du_y.y - dp.y * du_y.x) / det;
            float ly = (-dp.x * du_x.y + dp.y * du_x.x) / det;
            float2 lp_e = float2(lx, ly);

            if (length(lp_e) > eye_r + 3.5f) continue;

            float is_closed = max(happy, 1.0f - smoothstep(0.3f, 0.55f, eye_open));
            float4 stroke_c = (dizzy > 0.5f || is_closed > 0.5f) ? u.lid_col : u.eye_col;
            float w_mod = 0.45f + 0.55f * clamp(df.front_f * 1.15f, 0.0f, 1.0f);

            if (dizzy > 0.5f) {
                float d_sp = 1e5f;
                float f_ph = u.eye_extra.x * float(side);
                float vr = eye_r + 0.5f;
                float2 prev_sp = float2(cos(f_ph) * vr * 0.06f * float(side), sin(f_ph) * vr * 0.06f);
                for (int si = 1; si <= 32; ++si) {
                    float ua = float(si) / 32.0f;
                    float ang = ua * TAU * 2.15f + f_ph;
                    float nr = vr * (0.06f + 0.94f * ua);
                    float2 cur_sp = float2(cos(ang) * nr * float(side), sin(ang) * nr);
                    d_sp = min(d_sp, sd_segment(lp_e, prev_sp, cur_sp));
                    prev_sp = cur_sp;
                }
                float hw_sp = max(0.475f * aa, 0.5f * eye_w * 0.92f * w_mod);
                float sa = b_vis * smoothstep(hw_sp + aa * 0.45f, hw_sp - aa * 0.45f, d_sp);
                face_col = blend_over(face_col, float4(stroke_c.rgb, sa));
            } else {
                float I = eye_r * mix(1.0f, 0.75f, dizzy * 2.0f);
                float S = min(eye_open, 1.0f);
                float U = (S > 0.12f) ? mix(0.3f, 1.0f, (S - 0.12f) / 0.88f) : mix(-0.5f, 0.3f, S / 0.12f);
                float m = mix(-0.5f, -1.0f, min(1.0f, S / 0.3f));
                float D = 0.16f * smoothstep(0.0f, 0.3f, S) * (1.0f - smoothstep(0.45f, 0.95f, S)) * (1.0f - happy) * float(side);
                if (eye_open > 1.0f) { U = eye_open; m = -eye_open; }
                U = mix(U, 0.62f, happy);
                m = mix(m, 0.62f, happy);
                float u_y = mix(mix(1.2f, 0.0f, S), -2.0f, happy);
                float x_r = I * mix(1.0f, 1.04f, max(happy, 1.0f - S));

                float d_edge = 1e5f;
                int winding = 0;
                const int N_SEG = 26;
                float2 p_prev;
                for (int si = 0; si <= N_SEG; ++si) {
                    float f = float(si % N_SEG) / float(N_SEG) * TAU;
                    float sv = sin(f), cv = cos(f);
                    float y_val = u_y + I * ((sv > 0.0f ? U * sv : -m * sv) - (sv > 0.0f ? D * cv * sv : 0.0f));
                    float2 cur = float2(cv * x_r, y_val);
                    if (si > 0) {
                        d_edge = min(d_edge, sd_segment(lp_e, p_prev, cur));
                        bool cond = (p_prev.y > lp_e.y) != (cur.y > lp_e.y);
                        if (cond) {
                            float x_int = p_prev.x + (cur.x - p_prev.x) * (lp_e.y - p_prev.y) / (cur.y - p_prev.y);
                            if (lp_e.x < x_int) winding ^= 1;
                        }
                    }
                    p_prev = cur;
                }
                if (is_closed <= 0.5f) {
                    float sd_in = winding ? -d_edge : d_edge;
                    float ia = b_vis * smoothstep(aa * 0.45f, -aa * 0.45f, sd_in);
                    face_col = blend_over(face_col, float4(u.eye_col.rgb, ia));
                    float pr_x = eye_r * 0.62f;
                    float pr_y = pr_x * mix(0.62f, 1.0f, clamp(U, 0.4f, 1.15f));
                    float d_pup = (length(float2(lp_e.x / max(pr_x, 0.5f), (lp_e.y - u_y * 0.25f) / max(pr_y, 0.5f))) - 1.0f) * min(pr_x, pr_y);
                    float p_cov = ia * smoothstep(aa * 0.45f, -aa * 0.45f, d_pup);
                    face_col = blend_over(face_col, float4(u.pupil_col.rgb, p_cov));
                    float gl_r = max(0.85f, eye_r * 0.22f);
                    float d_gl = length(lp_e - float2(-eye_r * 0.28f, -eye_r * 0.30f + u_y * 0.25f)) - gl_r;
                    face_col = blend_over(face_col, float4(1.0f, 1.0f, 1.0f, ia * smoothstep(aa * 0.45f, -aa * 0.45f, d_gl)));
                }
                float hw_st = max(0.475f * aa, 0.5f * eye_w * mix(1.0f, 1.12f, happy) * w_mod);
                float sa = b_vis * smoothstep(hw_st + aa * 0.45f, hw_st - aa * 0.45f, d_edge);
                face_col = blend_over(face_col, float4(stroke_c.rgb, sa));
            }
        }

        // 3D Surface Mouth (Cats: cavity + tongue + 2 white fangs; Hamster/Rabbit: heart nose + mouth/buck teeth)
        float m_op = u.eye_extra.y;
        if (u.render_opts.w < 0.5f && u.animal_id == 0 && m_op > 0.03f) {
            DecalFrame mdf = make_decal(u, 0.0f, -0.3f);
            float mv = smoothstep(0.06f, 0.24f, mdf.front_f);
            if (mv > 0.01f) {
                float dz_m;
                float2 mc = decal_project(u, mdf, 0.0f, 0.0f, dz_m);
                float2 dmx = decal_project(u, mdf, 1.0f, 0.0f, dz_m) - mc;
                float2 dmy = decal_project(u, mdf, 0.0f, 1.0f, dz_m) - mc;
                float det = dmx.x * dmy.y - dmx.y * dmy.x;
                if (abs(det) > 1e-5f) {
                    float2 dp = p - mc;
                    float lx = ( dp.x * dmy.y - dp.y * dmy.x) / det;
                    float ly = (-dp.x * dmx.y + dp.y * dmx.x) / det;
                    float mw = mix(2.8f, 8.0f, sqrt(min(1.0f, m_op)));
                    float mh = 12.5f * m_op;
                    float cy = 3.2f - 1.6f * m_op;
                    float u_v = (ly - cy) / max(mh, 0.3f);
                    float w_tap = mw * (ly < cy ? max(0.55f, 1.0f - 0.1f * u_v * u_v) : 1.0f);
                    float my_s = (ly - cy > 0.0f) ? 2.2f * m_op : mh;
                    float md = (length(float2(lx / w_tap, (ly - cy) / max(my_s, 0.3f))) - 1.0f) * min(w_tap, max(my_s, 0.3f));
                    if (md < 1.0f) {
                        float ma = mv * smoothstep(aa * 0.45f, -aa * 0.45f, md);
                        face_col = blend_over(face_col, float4(u.mouth_col.rgb, ma));
                        // Tongue
                        float td = (length(float2(lx / (mw * 0.62f), (ly - (cy - mh * 0.72f)) / max(mh * 0.25f, 0.3f))) - 1.0f) * (mw * 0.35f);
                        float ta = ma * smoothstep(aa * 0.45f, -aa * 0.45f, td);
                        face_col = blend_over(face_col, float4(u.tongue_col.rgb, ta));
                        // Two sharp white canine fangs when mouth opens wide
                        if (m_op > 0.35f) {
                            float f_d = min(
                                sd_triangle(float2(lx, ly), float2(mw * 0.74f, 3.2f - 0.5f * m_op), float2(mw * 0.34f, 3.2f + 0.3f * m_op), float2(mw * 0.52f, 3.2f - 4.2f * m_op)),
                                sd_triangle(float2(lx, ly), float2(-mw * 0.74f, 3.2f - 0.5f * m_op), float2(-mw * 0.34f, 3.2f + 0.3f * m_op), float2(-mw * 0.52f, 3.2f - 4.2f * m_op))
                            );
                            float fa = mv * smoothstep(aa * 0.4f, -aa * 0.4f, f_d);
                            face_col = blend_over(face_col, float4(1.0f, 1.0f, 1.0f, fa));
                        }
                    }
                }
            }
        } else if (u.animal_id == 4 || u.animal_id == 5) {
            // Hamster & Rabbit 3D heart-shaped nose + mouth & buck teeth (uV & SA)
            float n_el = (u.animal_id == 4) ? -0.20f : -0.17f;
            DecalFrame mdf = make_decal(u, 0.0f, n_el);
            float mv = smoothstep(0.05f, 0.22f, mdf.front_f);
            if (mv > 0.01f) {
                float dz_m;
                float2 mc = decal_project(u, mdf, 0.0f, 0.0f, dz_m);
                float2 dmx = decal_project(u, mdf, 1.0f, 0.0f, dz_m) - mc;
                float2 dmy = decal_project(u, mdf, 0.0f, 1.0f, dz_m) - mc;
                float det = dmx.x * dmy.y - dmx.y * dmy.x;
                if (abs(det) > 1e-5f) {
                    float2 dp = p - mc;
                    float lx = ( dp.x * dmy.y - dp.y * dmy.x) / det;
                    float ly = (-dp.x * dmx.y + dp.y * dmx.x) / det;
                    if (u.animal_id == 4 && m_op > 0.03f) {
                        float r = mix(2.0f, 6.0f, sqrt(min(1.0f, m_op)));
                        float mh = 10.5f * m_op;
                        float cy = -3.2f;
                        float md = (length(float2(lx / r, (ly - cy) / max(ly > cy ? 1.6f : mh, 0.3f))) - 1.0f) * min(r, mh);
                        float ma = mv * smoothstep(aa * 0.45f, -aa * 0.45f, md);
                        face_col = blend_over(face_col, float4(u.mouth_col.rgb, ma));
                        float w_b = 3.4f * min(1.0f, m_op * 1.5f);
                        float t_d = max(abs(lx) - 2.15f, max(ly - (cy + 1.4f), (cy - w_b) - ly));
                        face_col = blend_over(face_col, float4(1.0f, 1.0f, 1.0f, ma * smoothstep(aa * 0.4f, -aa * 0.4f, t_d)));
                    }
                    float nw = u.fx_ear_r_proj.z;
                    float n_rx = (u.animal_id == 4) ? (2.7f + 0.25f * nw) : (2.8f + 0.3f * nw);
                    float n_cy = 0.65f * nw;
                    float ny_rel = ly - n_cy;
                    float n_rx_w = n_rx * (ny_rel < 0.0f ? max(0.55f, 1.0f + 0.45f * ny_rel / 2.2f) : 1.0f);
                    float n_ry = (ny_rel > 0.0f) ? 1.5f : 2.2f;
                    float nd = (length(float2(lx / n_rx_w, ny_rel / n_ry)) - 1.0f) * min(n_rx_w, n_ry);
                    face_col = blend_over(face_col, float4(u.nose_col.rgb, mv * smoothstep(aa * 0.45f, -aa * 0.45f, nd)));
                }
            }
        }

        // Forehead 8-spoke Loading Spinner
        float sp_a = u.eye_extra.z;
        float sp_cam = smoothstep(-0.5f, -0.15f, u.head_ax_z.y * SIN_E + u.head_ax_z.z * COS_E);
        float sp_alpha = sp_a * sp_cam;
        if (sp_alpha > 0.01f) {
            DecalFrame sdf = make_decal(u, 0.0f, u.spin_geom.x);
            if (sdf.valid) {
                float dz_s;
                float2 sc = decal_project(u, sdf, 0.0f, 0.0f, dz_s);
                float2 dsx = decal_project(u, sdf, 1.0f, 0.0f, dz_s) - sc;
                float2 dsy = decal_project(u, sdf, 0.0f, 1.0f, dz_s) - sc;
                float det = dsx.x * dsy.y - dsx.y * dsy.x;
                if (abs(det) > 1e-5f) {
                    float2 dp = p - sc;
                    float lx = ( dp.x * dsy.y - dp.y * dsy.x) / det;
                    float ly = (-dp.x * dsx.y + dp.y * dsx.x) / det;
                    float sr = u.spin_geom.y;
                    if (length(float2(lx, ly)) < sr + 5.0f) {
                        float sp_ph = fract(u.eye_extra.w);
                        for (int k = 0; k < 8; ++k) {
                            float ang = float(k) / 8.0f * TAU;
                            float2 dir = float2(-sin(ang), cos(ang));
                            float2 a = dir * (sr - 0.95f);
                            float2 b = dir * (sr + 0.95f);
                            float sd = sd_capsule(float2(lx, ly), a, b, 1.75f);
                            if (sd < aa) {
                                float kf = fract(sp_ph - float(k) / 8.0f);
                                float fade = smoothstep(0.12f, 0.98f, kf);
                                float3 sc_rgb = mix(u.spin_col0.rgb, u.spin_col1.rgb, fade);
                                float cov = sp_alpha * smoothstep(0.16f, 0.42f, sdf.front_f) * smoothstep(aa * 0.5f, -aa * 0.5f, sd);
                                face_col = blend_over(face_col, float4(sc_rgb, cov));
                            }
                        }
                    }
                }
            }
        }

        col = blend_over(col, float4(face_col.rgb, fur_cov));
    }

    // 5. Front FX (Front stars, Zzz, Hearts, Paw impacts, Boiled Speech Bubble)
    if (u.fx_state.z > 0.01f) {
        float st_r = 24.0f * (0.7f + 0.3f * u.fx_state.z);
        float st_y = u.head_center.y + 40.0f;
        for (int i = 0; i < 5; ++i) {
            float ang = (float(i) / 5.0f + fx_ph) * TAU;
            float3 sp3 = float3(u.head_center.x + cos(ang) * st_r, st_y + 1.5f * sin(ang * 2.0f), u.head_center.z + sin(ang) * st_r);
            if (sp3.z < u.head_center.z) continue;
            float2 sp2 = float2(sp3.x, sp3.z * SIN_E - sp3.y * COS_E);
            float m = 4.1f * (0.85f + 0.15f * (sp3.z - u.head_center.z) / st_r) * mix(0.4f, 1.0f, u.fx_state.z);
            float d = sd_star5(p - sp2, m, 0.52f);
            float sa = clamp(u.fx_state.z * 1.5f, 0.0f, 1.0f);
            col = blend_over(col, float4(0.965f, 0.965f, 0.953f, sa * smoothstep(1.3f + aa, 1.3f - aa, d)));
            col = blend_over(col, float4(0.918f, 0.718f, 0.235f, sa * smoothstep(aa, -aa, d)));
        }
    }

    // Crisp Sleep Zzz matching VV (step_435_shot_2.png)
    if (u.fx_state.x > 0.01f) {
        float2 hp = u.fx_head_proj.xy;
        for (int i = 0; i < 3; ++i) {
            float q = fract(fx_ph + float(i) / 3.0f);
            float a = smoothstep(0.0f, 0.18f, q) * (1.0f - smoothstep(0.72f, 1.0f, q)) * u.fx_state.x;
            if (a < 0.02f) continue;
            float sz = mix(2.4f, 5.4f, q);
            float2 zp = float2(hp.x + 17.0f + q * 17.0f + sin(q * 7.0f) * 2.2f, hp.y - 20.0f - q * 30.0f);
            float rot = -0.14f + 0.1f * sin(q * 6.0f);
            float2 d = p - zp;
            float2 lp = float2(d.x * cos(rot) + d.y * sin(rot), -d.x * sin(rot) + d.y * cos(rot));
            float zd = min(
                sd_segment(lp, float2(-sz * 0.8f, -sz), float2(sz * 0.8f, -sz)),
                min(
                    sd_segment(lp, float2(sz * 0.8f, -sz), float2(-sz * 0.8f, sz)),
                    sd_segment(lp, float2(-sz * 0.8f, sz), float2(sz * 0.8f, sz))
                )
            );
            float lw = mix(1.5f, 2.2f, q) * 0.5f;
            col = blend_over(col, float4(0.965f, 0.965f, 0.953f, a * smoothstep(lw + 0.85f + aa * 0.4f, lw + 0.85f - aa * 0.4f, zd)));
            col = blend_over(col, float4(0.227f, 0.227f, 0.227f, a * smoothstep(lw + aa * 0.45f, lw - aa * 0.45f, zd)));
        }
    }

    if (u.fx_state.y > 0.01f) {
        float2 hp = u.fx_head_proj.xy;
        for (int i = 0; i < 3; ++i) {
            float q = fract(fx_ph + float(i) / 3.0f);
            float a = smoothstep(0.0f, 0.15f, q) * (1.0f - smoothstep(0.7f, 1.0f, q)) * u.fx_state.y;
            if (a < 0.02f) continue;
            float side = (i == 1) ? -1.0f : 1.0f;
            float sz = mix(2.6f, 4.8f, smoothstep(0.0f, 0.5f, q));
            float2 hpos = float2(hp.x + side * (22.0f + 9.0f * q + 2.5f * sin(q * 9.0f + float(i))), hp.y - 14.0f - q * 32.0f);
            float rot = 0.16f * sin(q * 8.0f + float(i));
            float2 d = p - hpos;
            float2 lp = float2(d.x * cos(rot) + d.y * sin(rot), -d.x * sin(rot) + d.y * cos(rot)) / sz;
            float hd = sd_heart(lp * 1.15f) * sz / 1.15f;
            col = blend_over(col, float4(0.965f, 0.965f, 0.953f, a * smoothstep(1.3f + aa, 1.3f - aa, hd)));
            col = blend_over(col, float4(0.918f, 0.718f, 0.235f, a * smoothstep(aa, -aa, hd)));
        }
    }

    // Paw Impact radial marks
    float imp_l = u.fx_impact.x;
    float imp_r = u.fx_impact.y;
    if (imp_l > 0.01f || imp_r > 0.01f) {
        bool both = imp_l > 0.01f && imp_r > 0.01f;
        for (int k = 0; k < (both ? 1 : 2); ++k) {
            float b = both ? max(imp_l, imp_r) : (k == 0 ? imp_l : imp_r);
            if (b < 0.01f) continue;
            float2 fp = both ? mix(u.fx_pts.xy, u.fx_pts.zw, 0.5f) : (k == 0 ? u.fx_pts.xy : u.fx_pts.zw);
            float r0 = (both ? 17.0f : 11.0f) + (1.0f - b) * 7.0f;
            float r_len = (3.0f + 5.0f * b) * (both ? 1.15f : 1.0f);
            float idir = u.fx_impact.z;
            float ia = clamp(b * 1.8f, 0.0f, 1.0f);
            float d_imp = 1e5f;
            for (int d_i = -2; d_i <= 2; ++d_i) {
                float u_a = idir + float(d_i) * 0.62f;
                float sl = (d_i & 1) ? 0.6f : 1.0f;
                float2 p0 = float2(fp.x + sin(u_a) * r0, fp.y + (cos(u_a) * r0) * SIN_E);
                float2 p1 = float2(fp.x + sin(u_a) * (r0 + r_len * sl), fp.y + (cos(u_a) * (r0 + r_len * sl)) * SIN_E);
                d_imp = min(d_imp, sd_segment(p, p0, p1));
            }
            col = blend_over(col, float4(0.965f, 0.965f, 0.953f, ia * smoothstep(2.2f + aa, 2.2f - aa, d_imp)));
            col = blend_over(col, float4(0.169f, 0.169f, 0.169f, ia * smoothstep(1.0f + aa, 1.0f - aa, d_imp)));
        }
    }

    // Organic Boiled Speech Bubble across all 37 species (decoded from u.speech_packed)
    float meow_v = u.fx_meow.x;
    if (meow_v > 0.05f) {
        char word_buf[8];
        for (int ci = 0; ci < 8; ++ci) {
            uint raw = (ci < 4) ? (u.speech_packed.x >> (ci * 8)) : (u.speech_packed.y >> ((ci - 4) * 8));
            word_buf[ci] = char(raw & 0xFFu);
        }
        auto ch_w = [&](char c) -> float {
            const char alpha[27] = {'M','E','O','W','F','A','R','S','K','Q','U','T','H','P','!','B','C','D','G','I','J','L','N','V','X','Y','Z'};
            const float widths[27] = {10.6f,7.0f,9.1f,10.6f,6.4f,8.8f,7.6f,7.0f,7.4f,10.2f,8.4f,8.0f,8.2f,7.0f,2.2f,8.0f,8.2f,8.4f,8.4f,5.2f,6.2f,6.8f,8.6f,8.6f,8.4f,8.4f,8.2f};
            for (int k = 0; k < 27; ++k) if (alpha[k] == c) return widths[k];
            return 8.0f;
        };
        float loud = u.fx_meow.y;
        float boil = u.fx_meow.z * 31.0f;
        float ba = smoothstep(0.05f, 0.4f, meow_v);
        float c_scl = mix(0.72f, 1.0f, loud) * mix(0.35f, 1.0f, meow_v);
        float2 hp = u.fx_head_proj.xy;
        float facing_x = clamp(u.head_ax_z.x / max(u.head_center.w, 1e-4f) * 1.5f, -1.0f, 1.0f);
        int slen = int(min(u.speech_packed.z, 8u));
        int cnt = (loud > 0.5f) ? slen : max(1, slen - 1);
        float word_w = -3.1f;
        for (int ci = 0; ci < cnt; ++ci) word_w += ch_w(word_buf[ci]) + 3.1f;
        float bw = (word_w * 0.5f + 10.5f) * c_scl;
        float bh = 13.6f * c_scl;
        float b_off = (u.animal_id == 5) ? 18.0f : 0.0f;
        float2 bc = float2(hp.x + facing_x * 24.0f, hp.y - 53.5f - 4.0f * loud - b_off);

        float min_bx = (-u.anchor_x) / u.scale + bw + 5.0f;
        float max_bx = (u.viewport_w - u.anchor_x) / u.scale - bw - 5.0f;
        float min_by = (-u.anchor_y) / u.scale + bh + 5.0f;
        bc.x = clamp(bc.x, min(min_bx, max_bx), max(min_bx, max_bx));
        bc.y = max(bc.y, min_by);

        float I_x = hp.x + facing_x * 5.0f;
        float t1_x = bc.x + clamp((I_x - bc.x) * 0.55f, -bw * 0.62f, bw * 0.62f);
        float ux = clamp(I_x - t1_x, -8.0f, 8.0f) * c_scl;
        float sy = bh * sqrt(max(0.0f, 1.0f - pow((t1_x - bc.x) / bw, 2.0f))) + 1.2f * c_scl;
        float2 b1_c = float2(t1_x + ux * 0.35f, bc.y + sy + 4.6f * c_scl);
        float2 b2_c = float2(t1_x + ux, bc.y + sy + 11.2f * c_scl);

        auto oval_px = [&](float2 d_in, float2 r_in, float mod_a) -> float {
            float2 rr = r_in * (1.0f + mod_a);
            float2 q = d_in / max(rr, float2(0.5f));
            float f = length(q);
            float2 grad = d_in / (rr * rr * max(f, 1e-4f));
            return (f - 1.0f) / max(length(grad), 1e-4f);
        };

        float2 dp1 = p - b1_c;
        float a1 = atan2(dp1.y, dp1.x);
        float db1_px = oval_px(dp1, float2(3.9f, 3.0f) * c_scl, 0.1f * (sin(2.0f * a1 + 1.3f + boil) * 0.5f + sin(3.0f * a1 + (1.3f + boil) * 1.7f) * 0.35f + sin(5.0f * a1 + (1.3f + boil) * 2.3f) * 0.18f));

        float2 dp2 = p - b2_c;
        float a2 = atan2(dp2.y, dp2.x);
        float db2_px = oval_px(dp2, float2(2.2f, 1.8f) * c_scl, 0.1f * (sin(2.0f * a2 + 4.1f + boil) * 0.5f + sin(3.0f * a2 + (4.1f + boil) * 1.7f) * 0.35f + sin(5.0f * a2 + (4.1f + boil) * 2.3f) * 0.18f));

        float2 dpm = p - bc;
        float am = atan2(dpm.y, dpm.x);
        float ph_m = 0.6f + boil * 0.4f;
        float om = 1.0f + 0.045f * (sin(2.0f * am + ph_m) * 0.5f + sin(3.0f * am + ph_m * 1.7f) * 0.35f + sin(5.0f * am + ph_m * 2.3f) * 0.18f);
        float2 rr_m = float2(bw, bh) * om;
        float2 ax = abs(dpm) / max(rr_m, float2(1.0f));
        float sp_exp = 1.0f / 0.86f;
        float f_val = length(pow(max(ax, float2(1e-5f)), sp_exp));
        float2 g_s = sp_exp * pow(max(ax, float2(1e-5f)), 2.0f * sp_exp - 1.0f) / (rr_m * max(f_val, 1e-4f));
        float dm_px = (f_val - 1.0f) / max(length(g_s), 1e-4f);

        if (min(dm_px, min(db1_px, db2_px)) < 5.0f) {
            // Thought circles outer white halo + ink border
            float db_small = min(db1_px, db2_px);
            col = blend_over(col, float4(1.0f, 1.0f, 1.0f, ba * smoothstep(2.4f * c_scl + aa * 0.5f, 2.4f * c_scl - aa * 0.5f, db_small)));
            float hw_b1 = (0.85f + 0.18f * sin(a1 * 5.0f + boil)) * c_scl;
            float hw_b2 = (0.70f + 0.15f * sin(a2 * 5.0f + boil)) * c_scl;
            col = blend_over(col, float4(0.02f, 0.02f, 0.02f, ba * max(
                smoothstep(hw_b1 + aa * 0.45f, hw_b1 - aa * 0.45f, abs(db1_px)),
                smoothstep(hw_b2 + aa * 0.45f, hw_b2 - aa * 0.45f, abs(db2_px))
            )));

            // Main boiled bubble fill & tapered hand-drawn ink outline (~2.7px total)
            col = blend_over(col, float4(1.0f, 1.0f, 1.0f, ba * smoothstep(aa * 0.5f, -aa * 0.5f, dm_px)));
            float hw_m = 1.35f * c_scl * (0.82f + 0.25f * sin(am * 9.0f + ph_m) * sin(am * 4.0f + 1.0f));
            col = blend_over(col, float4(0.02f, 0.02f, 0.02f, ba * smoothstep(hw_m + aa * 0.45f, hw_m - aa * 0.45f, abs(dm_px))));

            // Bowed hand-drawn tilted uppercase word inside main bubble
            if (dm_px < 0.0f) {
                const float tilts[5] = {-7.0f, 4.0f, -3.0f, 6.0f, 9.0f};
                const float yoffs[5] = {0.7f, -0.8f, 0.5f, -0.3f, -0.9f};
                float cur_x = bc.x - word_w * 0.5f * c_scl;
                float char_h = 9.8f * c_scl;
                float d_txt = 1e5f;
                for (int ci = 0; ci < cnt; ++ci) {
                    char ch = word_buf[ci];
                    float cw = ch_w(ch) * c_scl;
                    float ccx = cur_x + cw * 0.5f;
                    float ccy = bc.y + yoffs[ci % 5] * c_scl;
                    float ang = (tilts[ci % 5] + 1.6f * hash11(float(ci) + boil)) * (PI / 180.0f);
                    float ca = cos(ang), sa = sin(ang);
                    float2 rel = p - float2(ccx, ccy);
                    float2 rot_p = float2(rel.x * ca + rel.y * sa, -rel.x * sa + rel.y * ca);
                    float2 gp = float2(rot_p.x / max(cw, 2.0f) + 0.5f, rot_p.y / char_h + 0.5f);
                    if (gp.x >= -0.3f && gp.x <= 1.3f && gp.y >= -0.3f && gp.y <= 1.3f) {
                        d_txt = min(d_txt, sd_glyph(ch, gp, float(ci), boil) * cw);
                    }
                    cur_x += cw + 3.1f * c_scl;
                }
                float hw_t = 1.22f * c_scl;
                float ta = ba * smoothstep(hw_t + aa * 0.45f, hw_t - aa * 0.45f, d_txt);
                col = blend_over(col, float4(0.02f, 0.02f, 0.02f, ta));
            }
        }
    }

    // 6. Optional Skeleton Debug Bones Overlay (Show bones mode - xV)
    if ((u.coat_id & 0x100u) != 0u) {
        for (uint di = 0; di < u.decal_count; ++di) {
            constant GpuDecalSeg &dec = decals[di];
            if ((dec.flags & 0x80000000u) != 0u) {
                float d = sd_segment(p, dec.p0, dec.p1) - dec.r0 * 0.5f;
                float a = smoothstep(aa * 0.5f, -aa * 0.5f, d);
                if (a > 0.005f) col = blend_over(col, float4(dec.col.rgb, a));
            }
        }
        for (uint di = 0; di < u.decal_count; ++di) {
            constant GpuDecalSeg &dec = decals[di];
            if ((dec.flags & 0x40000000u) != 0u) {
                float d = length(p - dec.p0) - dec.r0;
                if (d < 1.5f) {
                    float f_a = smoothstep(aa * 0.45f, -aa * 0.45f, d);
                    float s_a = smoothstep(dec.r1 + aa * 0.45f, dec.r1 - aa * 0.45f, abs(d));
                    if (f_a > 0.005f) col = blend_over(col, float4(1.0f, 1.0f, 1.0f, f_a));
                    if (s_a > 0.005f) col = blend_over(col, float4(dec.col.rgb, s_a));
                }
            }
        }
    }

    return float4(col.rgb * col.a, col.a);
}

fragment float4 fs_yarn(
    VSOut in [[stage_in]],
    constant GpuYarnUniforms &u [[buffer(0)]]
) {
    float2 p = in.px;
    float r = u.radius;
    float4 col = float4(0.0f);

    // Contact Shadow
    float2 sh_c = float2(u.center_x + r * 0.5f + u.ball_y * 0.34f, u.ground_y + r * 0.1f + u.ball_y * 0.08f);
    float2 sh_d = (p - sh_c) / float2(r * 1.15f, r * 1.15f * SIN_E);
    float sh_v = 1.0f - smoothstep(0.45f, 1.12f, length(sh_d));
    if (sh_v > 0.001f) {
        col = blend_over(col, float4(0.0f, 0.0f, 0.0f, 0.16f * sh_v));
    }

    // Trailing tail string with crisp sticker outline matching oA
    float d_tail = 1e5f;
    float2 prev = float2(u.center_x, u.ground_y - 2.0f);
    for (uint i = 0; i < u.tail_count; ++i) {
        float2 cur = u.tail_pts[i].xy;
        d_tail = min(d_tail, sd_segment(p, prev, cur));
        prev = cur;
    }
    float tail_r = r * 0.068f;
    float2 bp = p - float2(u.center_x, u.center_y);
    float d_ball = length(bp) - r;
    // Unified sticker contour behind both tail + ball
    float d_sticker = min(d_tail - (tail_r + 2.5f), d_ball - 3.4f);
    col = blend_over(col, float4(0.965f, 0.965f, 0.953f, smoothstep(0.55f, -0.55f, d_sticker)));
    col = blend_over(col, float4(0.914f, 0.710f, 0.227f, smoothstep(tail_r + 0.5f, tail_r - 0.5f, d_tail)));

    // Yarn Ball Sphere
    float ball_cov = smoothstep(0.55f, -0.55f, d_ball);
    if (ball_cov > 0.001f) {
        float3 bcol = float3(0.914f, 0.710f, 0.227f);
        float2 n2 = bp / r;
        float nz_cam = sqrt(max(0.0f, 1.0f - dot(n2, n2)));
        float3 n_view = float3(n2.x, -n2.y, nz_cam);
        float3 n_world = float3(n_view.x, n_view.y * COS_E + n_view.z * SIN_E, -n_view.y * SIN_E + n_view.z * COS_E);
        float3 nl = float3(
            u.mat_row0.x * n_world.x + u.mat_row1.x * n_world.y + u.mat_row2.x * n_world.z,
            u.mat_row0.y * n_world.x + u.mat_row1.y * n_world.y + u.mat_row2.y * n_world.z,
            u.mat_row0.z * n_world.x + u.mat_row1.z * n_world.y + u.mat_row2.z * n_world.z
        );
        float w_strand = 1e5f;
        for (int axis = 0; axis < 3; ++axis) {
            float c_ax = (axis == 0) ? nl.y : (axis == 1) ? nl.z : nl.x;
            float band = abs(fract(c_ax * 3.7f + 0.5f) - 0.5f) / 3.7f;
            w_strand = min(w_strand, band);
        }
        float strand_mask = 1.0f - smoothstep(0.024f, 0.058f, w_strand);
        bcol = mix(bcol, float3(0.725f, 0.529f, 0.090f), strand_mask * 0.92f);
        col = blend_over(col, float4(bcol, ball_cov));
    }

    return float4(col.rgb * col.a, col.a);
}

fragment float4 fs_dot(VSOut in [[stage_in]], constant GpuDotUniforms &d [[buffer(0)]]) {
    float2 c = d.geom.xy;
    float rad = d.geom.z * d.opts.y;
    float border = d.geom.w;
    float alpha = d.opts.x;
    float sh_a = d.opts.z;
    float dist = length(in.px - c) - rad;
    float aa = 0.65f;
    float sh = (1.0f - smoothstep(border - 0.5f, border + 2.8f, length(in.px - (c + float2(0.0f, 1.2f))) - rad)) * sh_a;
    float4 col = float4(0.0f, 0.0f, 0.0f, sh);
    float b_cov = smoothstep(border + aa, border - aa, dist);
    col = blend_over(col, float4(0.965f, 0.965f, 0.953f, b_cov));
    float in_cov = smoothstep(aa, -aa, dist);
    col = blend_over(col, float4(0.03f, 0.03f, 0.03f, in_cov));
    return float4(col.rgb * (col.a * alpha), col.a * alpha);
}
