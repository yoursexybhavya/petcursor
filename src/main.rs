mod audio;
mod clips;
mod controller;
mod macos;
mod math;
mod pose;
mod rig;
mod yarn;

use crate::clips::{eval_clip, ClipId};
use crate::controller::{PetController, SwatSide};
use crate::macos::metal::MetalContext;
use crate::pose::CoatId;
use crate::rig::{pack_gpu_frame, pack_gpu_frame_opts, GpuFrame};
use crate::yarn::YarnBall;

fn run_bench() {
    let mut ctrl = PetController::new(CoatId::OrangeCat, 400.0, 400.0, 1.0, false);
    let mut yarn = YarnBall::new();
    yarn.set_bounds(0.0, 1440.0, 40.0, 860.0, 1.0, true);
    let mut frame = Box::new(GpuFrame::default());

    let t0 = std::time::Instant::now();
    let mut now_ms = 0.0f64;
    for i in 0..10_000 {
        now_ms += 8.333;
        let angle = i as f32 * 0.03;
        ctrl.pointer_move(600.0 + angle.cos() * 180.0, 420.0 + angle.sin() * 120.0, now_ms);
        if i == 500 {
            ctrl.press(SwatSide::Left, 650.0, 420.0, now_ms);
        }
        if i == 1200 {
            ctrl.scroll(0.0, 140.0, now_ms);
        }
        let out = ctrl.update(0.008333, Some(now_ms));
        yarn.step(0.008333, false);
        pack_gpu_frame(&mut frame, ctrl.coat(), &out.pose, out.scale, 260.0, 260.0, 130.0, 174.0, None);
    }
    let elapsed = t0.elapsed();
    println!(
        "10,000 frames (controller + IK + tail spline + GPU uniform pack): {:.2} ms total ({:.4} ms/frame, {:.0} FPS headroom), sizeof(GpuFrame)={} bytes",
        elapsed.as_secs_f64() * 1000.0,
        elapsed.as_secs_f64() * 1000.0 / 10_000.0,
        10_000.0 / elapsed.as_secs_f64(),
        std::mem::size_of::<GpuFrame>()
    );
}

fn blit_bgra_over_tile(
    canvas: &mut [u8],
    canvas_w: usize,
    tile_x: usize,
    tile_y: usize,
    tile_w: usize,
    tile_h: usize,
    bgra: &[u8],
    bg_rgb: [u8; 3],
) {
    for y in 0..tile_h {
        for x in 0..tile_w {
            let si = (y * tile_w + x) * 4;
            let b = bgra[si] as f32 / 255.0;
            let g = bgra[si + 1] as f32 / 255.0;
            let r = bgra[si + 2] as f32 / 255.0;
            let a = bgra[si + 3] as f32 / 255.0;
            let di = ((tile_y + y) * canvas_w + (tile_x + x)) * 3;
            canvas[di] = ((r + (bg_rgb[0] as f32 / 255.0) * (1.0 - a)).clamp(0.0, 1.0) * 255.0) as u8;
            canvas[di + 1] = ((g + (bg_rgb[1] as f32 / 255.0) * (1.0 - a)).clamp(0.0, 1.0) * 255.0) as u8;
            canvas[di + 2] = ((b + (bg_rgb[2] as f32 / 255.0) * (1.0 - a)).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
}

fn write_ppm(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) {
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    out.extend_from_slice(rgb);
    std::fs::write(path, out).expect("failed writing ppm sheet");
}

fn run_render_sheet(out_dir: &str) {
    std::fs::create_dir_all(out_dir).expect("mkdir out_dir");
    let metal = MetalContext::new().expect("Metal init");
    let mut frame = Box::new(GpuFrame::default());
    let tw = 420usize;
    let th = 460usize;
    let scale = 1.55f32;
    let vp_w = tw as f32;
    let vp_h = th as f32;
    let anchor_x = vp_w * 0.54;
    let anchor_y = vp_h * 0.72;
    let bg = [0xEAu8, 0xEA, 0xEA];

    // Sheet 1: All 7 pets + Yarn Ball (4x2)
    let mut s1 = vec![0xEAu8; (tw * 4) * (th * 2) * 3];
    for (i, &coat) in CoatId::ALL.iter().enumerate() {
        let mut pose = eval_clip(coat.animal(), ClipId::Walk, 0.25, -0.78);
        pose.root.yaw += -0.78;
        pack_gpu_frame_opts(&mut frame, coat, &pose, scale, vp_w, vp_h, anchor_x, anchor_y, None, false);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s1, tw * 4, (i % 4) * tw, (i / 4) * th, tw, th, &bgra, bg);
    }
    let mut yarn = YarnBall::new();
    yarn.set_bounds(0.0, vp_w, 0.0, vp_h, scale, true);
    let yu = yarn.pack_uniforms(vp_w, vp_h, 0.0, 0.0);
    let ybgra = metal.render_yarn_offscreen_bgra(vp_w, vp_h, &yu, tw, th);
    blit_bgra_over_tile(&mut s1, tw * 4, 3 * tw, th, tw, th, &ybgra, bg);
    write_ppm(&std::path::Path::new(out_dir).join("pets_grid.ppm"), tw * 4, th * 2, &s1);

    // Sheet 2: Actions, Eyes, Bubble, Fangs, Spinner, Dizzy, Sleep, Bones (4x3)
    let cases = [
        (CoatId::BlackCat, ClipId::Sit, 0.1f32, false),
        (CoatId::BlackCat, ClipId::Meow, 0.52, false),
        (CoatId::BlackCat, ClipId::Sleep, 0.30, false),
        (CoatId::BlackCat, ClipId::SpinFall, 0.55, false),
        (CoatId::BlackCat, ClipId::Purr360, 0.35, false),
        (CoatId::BlackCat, ClipId::Loading, 0.25, false),
        (CoatId::OrangeCat, ClipId::Meow, 0.35, false),
        (CoatId::OrangeCat, ClipId::Sleep, 0.30, false),
        (CoatId::OrangeCat, ClipId::Walk, 0.85, true),
        (CoatId::BrownDog, ClipId::Meow, 0.45, false),
        (CoatId::GoldenHamster, ClipId::Meow, 0.45, false),
        (CoatId::GreyRabbit, ClipId::Purr360, 0.45, false),
    ];
    let mut s2 = vec![0xEAu8; (tw * 4) * (th * 3) * 3];
    for (i, &(coat, clip, phase, bones)) in cases.iter().enumerate() {
        let mut pose = eval_clip(coat.animal(), clip, phase, -0.78);
        pose.root.yaw += -0.78;
        if clip == ClipId::Meow {
            pose.fx.loud = 1.0;
            pose.fx.boil = 1.0;
        }
        pack_gpu_frame_opts(&mut frame, coat, &pose, scale, vp_w, vp_h, anchor_x, vp_h * 0.74, None, bones);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s2, tw * 4, (i % 4) * tw, (i / 4) * th, tw, th, &bgra, bg);
    }
    write_ppm(&std::path::Path::new(out_dir).join("actions_grid.ppm"), tw * 4, th * 3, &s2);
    println!("Rendered verification sheets to {}", out_dir);
}

fn run_render_icon(out_png: &str) {
    let metal = MetalContext::new().expect("Metal init");
    let mut frame = Box::new(GpuFrame::default());
    let mut pose = eval_clip(CoatId::BlackCat.animal(), ClipId::Sit, 0.1, -0.58);
    pose.root.yaw += -0.58;
    pack_gpu_frame_opts(&mut frame, CoatId::BlackCat, &pose, 6.2, 1024.0, 1024.0, 492.0, 712.0, None, false);
    let cat_bgra = metal.render_pet_offscreen_bgra(&frame, 1024, 1024);

    // Rounded Apple squircle tile (#F6F6F3 with hairline border) composited under Black Cat
    let size = 1024usize;
    let mut out = vec![0u8; size * size * 4];
    let pad = 92.0f32;
    let half = size as f32 * 0.5;
    let inner = half - pad - 185.0;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - half).abs() - inner;
            let dy = (y as f32 + 0.5 - half).abs() - inner;
            let sd = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - 185.0;
            let tile_a = (0.7 - sd).clamp(0.0, 1.0);
            let bd = ((-sd).abs() < 3.5) as u8;
            let base_r = if bd == 1 { 0.85 } else { 0.965 };
            let base_g = if bd == 1 { 0.85 } else { 0.965 };
            let base_b = if bd == 1 { 0.83 } else { 0.953 };

            let idx = (y * size + x) * 4;
            let cb = cat_bgra[idx] as f32 / 255.0;
            let cg = cat_bgra[idx + 1] as f32 / 255.0;
            let cr = cat_bgra[idx + 2] as f32 / 255.0;
            let ca = cat_bgra[idx + 3] as f32 / 255.0;

            let a = (ca + tile_a * (1.0 - ca)).clamp(0.0, 1.0);
            let r = (cr + base_r * tile_a * (1.0 - ca)).clamp(0.0, 1.0);
            let g = (cg + base_g * tile_a * (1.0 - ca)).clamp(0.0, 1.0);
            let b = (cb + base_b * tile_a * (1.0 - ca)).clamp(0.0, 1.0);
            out[idx] = (b * 255.0) as u8;
            out[idx + 1] = (g * 255.0) as u8;
            out[idx + 2] = (r * 255.0) as u8;
            out[idx + 3] = (a * 255.0) as u8;
        }
    }
    let ok = unsafe { macos::objc::save_bgra_png(size, size, &out, out_png) };
    assert!(ok, "failed saving AppIcon png");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--bench") {
        run_bench();
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--render-icon") {
        let out = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("/tmp/cat_icon.ppm");
        run_render_icon(out);
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--render-sheet") {
        let dir = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("/tmp/cat_sheets");
        run_render_sheet(dir);
        return;
    }
    macos::app::run_app();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clips::{eval_clip, ClipId};
    use crate::pose::{AnimalKind, CoatId};
    use crate::rig::{GpuDecalSeg, GpuEllipsoid, GpuUniforms};
    use crate::yarn::GpuYarnUniforms;

    #[test]
    fn gpu_struct_alignment_matches_metal() {
        assert_eq!(std::mem::size_of::<GpuEllipsoid>(), 80);
        assert_eq!(std::mem::size_of::<GpuDecalSeg>(), 48);
        assert_eq!(std::mem::size_of::<GpuUniforms>() % 16, 0);
        assert_eq!(std::mem::size_of::<GpuYarnUniforms>() % 16, 0);
    }

    #[test]
    fn all_7_pets_and_16_clips_evaluate_cleanly() {
        assert_eq!(ClipId::Idle.meta().frames, 32);
        assert_eq!(ClipId::Wake.meta().frames, 42);
        assert_eq!(ClipId::SpinFall.meta().frames, 48);
        assert_eq!(ClipId::Meow.meta().frames, 28);
        assert_eq!(ClipId::Meow.sheet_label(AnimalKind::Dog), "Bark");
        assert_eq!(ClipId::Meow.sheet_label(AnimalKind::Hamster), "Squeak");
        assert_eq!(ClipId::Meow.sheet_label(AnimalKind::Rabbit), "Thump");
        let clips = ClipId::ALL;
        let mut frame = Box::new(GpuFrame::default());
        for &coat in &CoatId::ALL {
            for &clip in &clips {
                for step in [0.0f32, 0.37, 0.85] {
                    let pose = eval_clip(coat.animal(), clip, step, -0.78);
                    pack_gpu_frame(&mut frame, coat, &pose, 1.0, 260.0, 260.0, 130.0, 174.0, None);
                    assert!(frame.uniforms.count > 10 && frame.uniforms.count <= 160);
                    for c in pose.channels() {
                        assert!(c.is_finite(), "NaN/Inf in {:?} {:?}", coat, clip);
                    }
                }
            }
        }
    }

    #[test]
    fn shake_classifier_distinguishes_gentle_and_hard_shakes() {
        // Gentle shake -> Purr360
        let mut ctrl = PetController::new(CoatId::BlackCat, 500.0, 500.0, 1.0, false);
        let mut t = 0.0;
        let mut saw_purr = false;
        for i in 0..120 {
            t += 16.0;
            let x = 500.0 + if (i / 8) % 2 == 0 { 45.0 } else { -45.0 } * ((i % 8) as f32 / 8.0);
            ctrl.pointer_move(x, 500.0, t);
            let out = ctrl.update(0.016, Some(t));
            if out.state == crate::controller::PetState::Purr360 {
                saw_purr = true;
            }
        }
        assert!(saw_purr, "gentle back-and-forth shake should trigger Purr360");

        // Hard shake -> SpinFall
        let mut ctrl2 = PetController::new(CoatId::BlackCat, 500.0, 500.0, 1.0, false);
        let mut t2 = 0.0;
        let mut saw_spin = false;
        for i in 0..40 {
            t2 += 14.0;
            let x = 500.0 + if (i / 3) % 2 == 0 { 110.0 } else { -110.0 };
            ctrl2.pointer_move(x, 500.0, t2);
            let out = ctrl2.update(0.014, Some(t2));
            if out.state == crate::controller::PetState::SpinFall {
                saw_spin = true;
            }
        }
        assert!(saw_spin, "fast vigorous shake should trigger SpinFall");
    }

    #[test]
    fn click_swats_scroll_roll_and_sleep_progression() {
        let mut ctrl = PetController::new(CoatId::OrangeCat, 400.0, 400.0, 1.0, false);
        let mut t = 0.0;
        ctrl.press(SwatSide::Left, 400.0, 400.0, t);
        let mut saw_hit = false;
        for _ in 0..30 {
            t += 16.0;
            let out = ctrl.update(0.016, Some(t));
            if out.hit.is_some() {
                saw_hit = true;
            }
        }
        assert!(saw_hit, "left click should trigger paw swat hit");

        // Scroll -> Roll
        ctrl.scroll(0.0, 120.0, t);
        t += 16.0;
        let out_roll = ctrl.update(0.016, Some(t));
        assert_eq!(out_roll.state, crate::controller::PetState::Roll);

        // Sit -> LieDown -> Sleep after stillness
        let mut idle_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut ts = 0.0;
        let mut saw_sit = false;
        let mut saw_sleep = false;
        for _ in 0..500 {
            ts += 25.0;
            let out = idle_ctrl.update(0.025, Some(ts));
            if out.state == crate::controller::PetState::Sit {
                saw_sit = true;
            }
            if out.state == crate::controller::PetState::Sleep {
                saw_sleep = true;
                break;
            }
        }
        assert!(saw_sit && saw_sleep, "idle pet should progress through Sit to Sleep");
    }

    #[test]
    fn proportional_scroll_rotates_and_stops_without_looping() {
        use crate::controller::PetState;
        use crate::math::TAU;

        // 1) Small scroll (30 px -> 1/8 turn) rotates proportionally and settles to Idle
        let mut small_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut t = 0.0;
        let _ = small_ctrl.update(0.016, Some(t));
        small_ctrl.scroll(0.0, 30.0, t);
        let mut small_max_pitch = 0.0f32;
        let mut settled_at = None;
        for i in 0..80 {
            t += 16.0;
            let out = small_ctrl.update(0.016, Some(t));
            if out.state == PetState::Roll {
                small_max_pitch = small_max_pitch.max(out.pose.root.pitch);
            } else if i > 0 && settled_at.is_none() {
                settled_at = Some(i);
            }
            if settled_at.is_some() {
                assert_ne!(out.state, PetState::Roll, "must not re-enter Roll after settling");
            }
        }
        assert!(settled_at.is_some(), "small scroll should settle back to Idle");
        assert!(
            small_max_pitch > 0.3 && small_max_pitch < 0.35 * TAU,
            "30px scroll should rotate ~1/8 turn (got max_pitch={})",
            small_max_pitch
        );

        // 2) Full-revolution scroll (240 px -> ~1.0 turn) rotates proportionally further than 30px and stops
        let mut full_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut tf = 0.0;
        let _ = full_ctrl.update(0.016, Some(tf));
        full_ctrl.scroll(0.0, 240.0, tf);
        let mut full_max_pitch = 0.0f32;
        let mut full_settled = false;
        for _ in 0..100 {
            tf += 16.0;
            let out = full_ctrl.update(0.016, Some(tf));
            if out.state == PetState::Roll {
                full_max_pitch = full_max_pitch.max(out.pose.root.pitch);
            } else if full_max_pitch > 0.0 {
                full_settled = true;
            }
            if full_settled {
                assert_ne!(out.state, PetState::Roll, "must not keep spinning after full-turn scroll settles");
            }
        }
        assert!(full_settled, "240px scroll should settle cleanly");
        assert!(
            full_max_pitch > 0.75 * TAU,
            "240px scroll should sweep most of a full revolution (got max_pitch={})",
            full_max_pitch
        );

        // 3) Back-to-back scroll calls before update() accumulate cleanly
        let mut sum_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut ts = 0.0;
        let _ = sum_ctrl.update(0.016, Some(ts));
        sum_ctrl.scroll(0.0, 60.0, ts);
        sum_ctrl.scroll(0.0, 60.0, ts + 2.0);
        let mut sum_max_pitch = 0.0f32;
        let mut sum_settled = false;
        for _ in 0..80 {
            ts += 16.0;
            let out = sum_ctrl.update(0.016, Some(ts));
            if out.state == PetState::Roll {
                sum_max_pitch = sum_max_pitch.max(out.pose.root.pitch);
            } else if sum_max_pitch > 0.0 {
                sum_settled = true;
            }
        }
        assert!(sum_settled);
        assert!(
            sum_max_pitch > 0.38 * TAU && sum_max_pitch < 0.7 * TAU,
            "two 60px scrolls should sum to ~0.5 turn (got max_pitch={})",
            sum_max_pitch
        );

        // 4) Reduced motion exits Roll cleanly after roll.until
        let mut rm_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, true);
        let mut tr = 0.0;
        let _ = rm_ctrl.update(0.016, Some(tr));
        rm_ctrl.scroll(0.0, 120.0, tr);
        let mut saw_roll = false;
        let mut exited = false;
        for _ in 0..40 {
            tr += 16.0;
            let out = rm_ctrl.update(0.016, Some(tr));
            if out.state == PetState::Roll {
                saw_roll = true;
            } else if saw_roll {
                exited = true;
            }
        }
        assert!(saw_roll && exited, "reduced-motion scroll should enter Roll and exit cleanly");
    }

    #[test]
    fn grab_and_drop_drive_front_paw_carrying_pose() {
        use crate::clips::{stretch_at, REACH_Z};
        use crate::controller::PetState;

        let direct = stretch_at(AnimalKind::Cat, 0.0, 14.0);
        assert_eq!(direct.leg_fl.z, REACH_Z);
        assert_eq!(direct.leg_fr.z, REACH_Z);

        let mut ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut t = 0.0;
        let _ = ctrl.update(0.016, Some(t));
        assert!(ctrl.grab(14.0, 0.0, None));
        let mut carried = false;
        for _ in 0..25 {
            t += 16.0;
            let out = ctrl.update(0.016, Some(t));
            if out.state == PetState::Stretch && out.pose.leg_fl.z > 25.0 && out.pose.leg_fr.z > 25.0 {
                carried = true;
            }
        }
        assert!(carried, "grab() must produce Stretch state with both front paws extended forward");

        ctrl.drop();
        let mut released = false;
        for _ in 0..40 {
            t += 16.0;
            let out = ctrl.update(0.016, Some(t));
            if out.state == PetState::Idle {
                released = true;
                break;
            }
        }
        assert!(released, "drop() must release Stretch back to Idle");
    }

    #[test]
    fn single_press_emits_exactly_one_swat_hit() {
        let mut ctrl = PetController::new(CoatId::OrangeCat, 400.0, 400.0, 1.0, false);
        let mut t = 0.0;
        let _ = ctrl.update(0.016, Some(t));
        ctrl.press(SwatSide::Left, 400.0, 400.0, t);
        let mut hits = 0usize;
        for _ in 0..60 {
            t += 16.0;
            let out = ctrl.update(0.016, Some(t));
            if out.hit.is_some() {
                hits += 1;
            }
        }
        assert_eq!(hits, 1, "a single press() must emit exactly one hit event");
    }

    #[test]
    fn unbounded_bounds_allow_negative_multi_monitor_coordinates() {
        let mut ctrl = PetController::new(CoatId::BlackCat, 200.0, 200.0, 1.0, false);
        ctrl.set_bounds(0.0, 0.0);
        ctrl.pointer_move(-420.0, -180.0, 16.0);
        let out = ctrl.update(0.016, Some(32.0));
        assert_eq!(out.hotspot_x, -420.0);
        assert_eq!(out.hotspot_y, -180.0);

        ctrl.set_bounds(800.0, 600.0);
        let clamped = ctrl.update(0.016, Some(48.0));
        assert_eq!(clamped.hotspot_x, 0.0);
        assert_eq!(clamped.hotspot_y, 0.0);
    }
}
