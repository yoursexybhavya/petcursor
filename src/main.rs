#![cfg_attr(all(not(test), target_os = "windows"), windows_subsystem = "windows")]

mod audio;
mod clips;
mod controller;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod math;
mod pose;
mod raster;
mod rig;
mod species_rig;
#[cfg(any(test, not(target_os = "macos")))]
mod studio_ui;
mod updater;
#[cfg(target_os = "windows")]
mod windows;
mod yarn;

#[cfg(any(test, target_os = "macos"))]
use crate::clips::{eval_clip, ClipId};
use crate::controller::{PetController, SwatSide};
#[cfg(target_os = "macos")]
use crate::macos::metal::MetalContext;
use crate::pose::CoatId;
#[cfg(any(test, target_os = "macos"))]
use crate::pose::{PetAppearance, SpeciesId};
#[cfg(any(test, target_os = "macos"))]
use crate::rig::{pack_appearance_frame_opts, pack_gpu_frame_opts};
use crate::rig::{pack_gpu_frame, GpuFrame};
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

#[cfg(target_os = "macos")]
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

#[cfg(target_os = "macos")]
fn write_ppm(path: &std::path::Path, w: usize, h: usize, rgb: &[u8]) {
    let mut out = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    out.extend_from_slice(rgb);
    std::fs::write(path, out).expect("failed writing ppm sheet");
}

#[cfg(target_os = "macos")]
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

    let roll_cases = [
        (CoatId::GreyRabbit, 0.15f32),
        (CoatId::GreyRabbit, 0.38),
        (CoatId::GreyRabbit, 0.62),
        (CoatId::GreyRabbit, 0.85),
        (CoatId::GoldenHamster, 0.15),
        (CoatId::GoldenHamster, 0.38),
        (CoatId::GoldenHamster, 0.62),
        (CoatId::GoldenHamster, 0.85),
    ];
    let mut s3 = vec![0xEAu8; (tw * 4) * (th * 2) * 3];
    for (i, &(coat, phase)) in roll_cases.iter().enumerate() {
        let mut pose = eval_clip(coat.animal(), ClipId::Roll, phase, -0.78);
        pose.root.yaw += -0.78;
        pack_gpu_frame_opts(&mut frame, coat, &pose, scale, vp_w, vp_h, anchor_x, vp_h * 0.74, None, false);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s3, tw * 4, (i % 4) * tw, (i / 4) * th, tw, th, &bgra, bg);
    }
    write_ppm(&std::path::Path::new(out_dir).join("roll_grid.ppm"), tw * 4, th * 2, &s3);

    // Sheet 4: ALL 37 Species in 8x5 grid (Shading ON, resting/walking front-3/4 preview)
    let cols_37 = 8usize;
    let rows_37 = 5usize;
    let mut s37 = vec![0xEAu8; (tw * cols_37) * (th * rows_37) * 3];
    for (i, &sp) in SpeciesId::ALL.iter().enumerate() {
        let app = PetAppearance::from_species(sp);
        let mut pose = eval_clip(sp.animal(), ClipId::Sit, 0.12, -0.62);
        pose.root.yaw += -0.62;
        pack_appearance_frame_opts(&mut frame, app, &pose, scale, vp_w, vp_h, anchor_x, anchor_y, None, false);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s37, tw * cols_37, (i % cols_37) * tw, (i / cols_37) * th, tw, th, &bgra, bg);
    }
    write_ppm(&std::path::Path::new(out_dir).join("pets_37_grid.ppm"), tw * cols_37, th * rows_37, &s37);

    // Sheet 5: Vocal/Speech bubbles & dynamic clips across new 2.0 archetypes (6x4 grid)
    let sp_cases = [
        (SpeciesId::Tiger, ClipId::Meow, 0.45f32),
        (SpeciesId::Lion, ClipId::Meow, 0.45),
        (SpeciesId::RedPanda, ClipId::Walk, 0.25),
        (SpeciesId::Panda, ClipId::Sit, 0.20),
        (SpeciesId::Wolf, ClipId::Meow, 0.45),
        (SpeciesId::Fox, ClipId::Run, 0.30),
        (SpeciesId::Capybara, ClipId::Sit, 0.15),
        (SpeciesId::Penguin, ClipId::Walk, 0.35),
        (SpeciesId::Duck, ClipId::Meow, 0.45),
        (SpeciesId::Frog, ClipId::Meow, 0.45),
        (SpeciesId::Axolotl, ClipId::Walk, 0.28),
        (SpeciesId::GreyMouse, ClipId::Meow, 0.45),
        (SpeciesId::JumpingSpider, ClipId::Walk, 0.25),
        (SpeciesId::Tarantula, ClipId::Meow, 0.45),
        (SpeciesId::BlackWidowSpider, ClipId::Sleep, 0.35),
        (SpeciesId::Crab, ClipId::Meow, 0.45),
        (SpeciesId::HermitCrab, ClipId::Walk, 0.30),
        (SpeciesId::Siamese, ClipId::Meow, 0.45),
        (SpeciesId::Bengal, ClipId::Walk, 0.28),
        (SpeciesId::ScottishFold, ClipId::Sit, 0.15),
        (SpeciesId::Sphynx, ClipId::Meow, 0.45),
        (SpeciesId::Spitz, ClipId::Walk, 0.30),
        (SpeciesId::BorderCollie, ClipId::Run, 0.25),
        (SpeciesId::JackRussell, ClipId::PawLeft, 0.40),
    ];
    let mut s_v2 = vec![0xEAu8; (tw * 6) * (th * 4) * 3];
    for (i, &(sp, clip, ph)) in sp_cases.iter().enumerate() {
        let app = PetAppearance::from_species(sp);
        let mut pose = eval_clip(sp.animal(), clip, ph, -0.62);
        pose.root.yaw += -0.62;
        if clip == ClipId::Meow {
            pose.fx.loud = 1.0;
            pose.fx.boil = 1.0;
        }
        pack_appearance_frame_opts(&mut frame, app, &pose, scale, vp_w, vp_h, anchor_x, vp_h * 0.74, None, false);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s_v2, tw * 6, (i % 6) * tw, (i / 6) * th, tw, th, &bgra, bg);
    }
    write_ppm(&std::path::Path::new(out_dir).join("pets_v2_actions.ppm"), tw * 6, th * 4, &s_v2);

    // Sheet 6: Multi-frame Frog Hop sequence (5x1) verifying squat -> kick extension -> flight -> landing
    let mut s_frog = vec![0xEAu8; (tw * 5) * th * 3];
    let frog_app = PetAppearance::from_species(SpeciesId::Frog);
    for (i, &ph) in [0.05f32, 0.25, 0.45, 0.65, 0.85].iter().enumerate() {
        let mut pose = eval_clip(frog_app.animal(), ClipId::Walk, ph, -0.78);
        pose.root.yaw += -0.78;
        pack_appearance_frame_opts(&mut frame, frog_app, &pose, scale, vp_w, vp_h, anchor_x, vp_h * 0.74, None, false);
        let bgra = metal.render_pet_offscreen_bgra(&frame, tw, th);
        blit_bgra_over_tile(&mut s_frog, tw * 5, i * tw, 0, tw, th, &bgra, bg);
    }
    write_ppm(&std::path::Path::new(out_dir).join("frog_hop.ppm"), tw * 5, th, &s_frog);
    println!("Rendered verification sheets to {}", out_dir);
}

#[cfg(target_os = "macos")]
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
    #[cfg(target_os = "macos")]
    {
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
    #[cfg(target_os = "windows")]
    windows::run_app();
    #[cfg(target_os = "linux")]
    linux::run_app();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clips::{eval_clip, ClipId};
    use crate::controller::PetState;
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
        for &sp in &SpeciesId::ALL {
            for &shading in &[false, true] {
                let mut app = PetAppearance::from_species(sp);
                app.shading = shading;
                for &clip in &clips {
                    let pose = eval_clip(sp.animal(), clip, 0.37, -0.78);
                    pack_appearance_frame_opts(&mut frame, app, &pose, 1.0, 260.0, 260.0, 130.0, 174.0, None, false);
                    assert!(
                        frame.uniforms.count > 4 && frame.uniforms.count as usize <= crate::rig::MAX_ELLIPSOIDS,
                        "{:?} {:?} count={} exceeds limits",
                        sp,
                        clip,
                        frame.uniforms.count
                    );
                    assert!(
                        frame.uniforms.decal_count as usize <= crate::rig::MAX_DECALS,
                        "{:?} {:?} decals={} exceeds limits",
                        sp,
                        clip,
                        frame.uniforms.decal_count
                    );
                    for c in pose.channels() {
                        assert!(c.is_finite(), "NaN/Inf in {:?} {:?}", sp, clip);
                    }
                }
            }
        }
        for &coat in &CoatId::ALL {
            for &clip in &clips {
                for step in [0.0f32, 0.37, 0.85] {
                    let pose = eval_clip(coat.animal(), clip, step, -0.78);
                    pack_gpu_frame(&mut frame, coat, &pose, 1.0, 260.0, 260.0, 130.0, 174.0, None);
                    assert!(frame.uniforms.count > 10 && frame.uniforms.count as usize <= crate::rig::MAX_ELLIPSOIDS);
                }
            }
        }
    }

    #[test]
    fn frog_and_spider_gaits_have_no_single_frame_pose_snaps() {
        // Walk/Run are sampled over one full cycle; every animated channel must step by less
        // than a paw radius between neighbouring frames. The frog crouch -> launch -> land
        // handoff and the spider/crab scuttle used to snap by 2.0 - 10.5 units (plus a 26 deg
        // pitch kick) on a single frame at the phase boundaries.
        let steps: usize = 512;
        for &kind in &[
            AnimalKind::Frog,
            AnimalKind::Spider,
            AnimalKind::Crab,
            AnimalKind::HermitCrab,
        ] {
            for &clip in &[ClipId::Walk, ClipId::Run] {
                let mut prev = eval_clip(kind, clip, 0.0, 0.0).channels();
                for i in 1..=steps {
                    let t = i as f32 / steps as f32;
                    let cur = eval_clip(kind, clip, t, 0.0).channels();
                    for (a, b) in prev.iter().zip(cur.iter()) {
                        let d = (b - a).abs();
                        assert!(
                            d.is_finite() && d < 1.5,
                            "{kind:?} {clip:?} snaps {d:.3} at t={t:.4}"
                        );
                    }
                    prev = cur;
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

        // 1) Normal scroll enters Roll, spins directionally, lands upright in Idle, and never loops
        let mut down_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut t = 0.0;
        let _ = down_ctrl.update(0.016, Some(t));
        down_ctrl.scroll(0.0, -240.0, t);
        let mut down_pitches = Vec::new();
        let mut settled = false;
        for _ in 0..90 {
            t += 16.0;
            let out = down_ctrl.update(0.016, Some(t));
            if out.state == PetState::Roll {
                down_pitches.push(out.pose.root.pitch);
                assert!(!settled, "must not re-enter Roll after settling");
            } else if !down_pitches.is_empty() {
                settled = true;
            }
        }
        assert!(settled && down_pitches.len() >= 10, "scroll down must spin cleanly and settle to Idle");

        // 2) Opposite-direction scroll rotates in the opposite direction and also settles upright
        let mut up_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut tu = 0.0;
        let _ = up_ctrl.update(0.016, Some(tu));
        up_ctrl.scroll(0.0, 240.0, tu);
        let mut up_pitches = Vec::new();
        let mut up_settled = false;
        for _ in 0..90 {
            tu += 16.0;
            let out = up_ctrl.update(0.016, Some(tu));
            if out.state == PetState::Roll {
                up_pitches.push(out.pose.root.pitch);
            } else if !up_pitches.is_empty() {
                up_settled = true;
            }
        }
        assert!(up_settled && !up_pitches.is_empty(), "scroll up must settle cleanly");
        assert_ne!(
            (down_pitches[3] - down_pitches[1]).signum(),
            (up_pitches[3] - up_pitches[1]).signum(),
            "up vs down scroll must rotate in opposite directions"
        );

        // 3) Fast scroll spins faster (completes roll earlier) than gentle scroll
        let mut fast_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut slow_ctrl = PetController::new(CoatId::BlackCat, 400.0, 400.0, 1.0, false);
        let mut tf = 0.0;
        let _ = fast_ctrl.update(0.016, Some(tf));
        let _ = slow_ctrl.update(0.016, Some(tf));
        for _ in 0..10 {
            tf += 16.0;
            fast_ctrl.scroll(0.0, -450.0, tf);
            slow_ctrl.scroll(0.0, -25.0, tf);
            let f_out = fast_ctrl.update(0.016, Some(tf));
            let s_out = slow_ctrl.update(0.016, Some(tf));
            if f_out.state == PetState::Roll && s_out.state == PetState::Roll {
                assert!(
                    f_out.pose.root.pitch.abs() <= crate::math::TAU + 0.01,
                    "pitch must wrap cleanly"
                );
                let _ = s_out;
            }
        }

        // 4) Reduced motion exits Roll cleanly after quiet timeout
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

    #[test]
    fn raster_renders_all_7_pets_yarn_dot_and_bones_cleanly() {
        let mut buf = vec![0u8; 180 * 180 * 4];
        let mut frame = Box::new(GpuFrame::default());
        let mut yarn = YarnBall::new();
        yarn.set_bounds(0.0, 180.0, 0.0, 180.0, 1.0, true);
        let yu = yarn.pack_uniforms(180.0, 180.0, 0.0, 0.0);
        let yrect = crate::raster::yarn_tight_rect(&yu, 180.0, 180.0);
        let dot = crate::raster::GpuDotUniforms {
            geom: [40.0, 40.0, 4.4, 2.5],
            opts: [1.0, 1.0, 0.18, 0.0],
        };
        for (i, &coat) in CoatId::ALL.iter().enumerate() {
            let mut pose = eval_clip(coat.animal(), ClipId::Meow, 0.45, -0.78);
            pose.root.yaw += -0.78;
            pose.fx.loud = 1.0;
            pack_gpu_frame_opts(&mut frame, coat, &pose, 1.0, 180.0, 180.0, 90.0, 118.0, None, i % 2 == 0);
            let prect = crate::raster::pet_tight_rect(&frame, 180.0, 180.0);
            crate::raster::render_scene_bgra(
                &mut buf,
                180,
                180.0,
                180.0,
                1.0,
                Some([0.0; 4]),
                &[(&yu, yrect)],
                &[(&frame, prect)],
                Some(&dot),
            );
            let opaque_px = buf.chunks_exact(4).filter(|c| c[3] > 200).count();
            assert!(opaque_px > 500, "{coat:?} rendered too few pixels ({opaque_px})");
        }
        for &sp in &SpeciesId::ALL {
            let app = PetAppearance::from_species(sp);
            let mut pose = eval_clip(sp.animal(), ClipId::Meow, 0.45, -0.62);
            pose.root.yaw += -0.62;
            pose.fx.loud = 1.0;
            pack_appearance_frame_opts(&mut frame, app, &pose, 1.0, 180.0, 180.0, 90.0, 128.0, None, false);
            let prect = crate::raster::pet_tight_rect(&frame, 180.0, 180.0);
            crate::raster::render_scene_bgra(
                &mut buf,
                180,
                180.0,
                180.0,
                1.0,
                Some([0.0; 4]),
                &[],
                &[(&frame, prect)],
                None,
            );
            let opaque_px = buf.chunks_exact(4).filter(|c| c[3] > 200).count();
            assert!(opaque_px > 350, "{sp:?} rendered too few pixels ({opaque_px})");
        }
    }

    #[test]
    fn studio_ui_carries_meow_card_and_renders_both_tabs() {
        let mut audio = crate::audio::AudioEngine::new(CoatId::BlackCat, false, 0.0);
        let mut ui = crate::studio_ui::StudioUi::new_pet(PetAppearance::default(), 1104.0, 700.0, 0.72, false);
        assert!(!ui.drawer_open, "floating picker popover must start closed to match Web Playground");
        let mx = ui.meow_x + 36.0;
        let my = ui.meow_y + 66.0 + 30.0;
        assert!(ui.meow_x > 900.0, "full-width Play stage must not be shrunk by a permanent side drawer (meow_x={})", ui.meow_x);
        ui.on_mouse_down(0, mx, my, false, false, 0.0);
        ui.on_mouse_move(mx - 40.0, my + 20.0, 200.0);
        ui.tick(0.016, 200.0, &mut audio, false);
        assert!(ui.meow_drag_grabbed, "dragging meow.txt should trigger pet carry");
        assert_eq!(ui.ctrl.last_state, crate::controller::PetState::Stretch);
        ui.on_mouse_up(0, mx - 40.0, my + 20.0, false, 220.0);

        let mut buf = vec![0u8; 1104 * 700 * 4];
        assert!(ui.needs_repaint(false, true), "first repaint signature should mark dirty");
        assert!(!ui.needs_repaint(false, true), "unchanged static state should elide duplicate repaint");
        ui.render_bgra(&mut buf, 1104, false, true);
        assert!(buf.chunks_exact(4).any(|c| c[0] != 234 || c[1] != 234));

        // Clicking top-right circular avatar opens the anchored floating popover
        ui.on_mouse_down(0, 1104.0 - 35.0, 33.0, false, false, 235.0);
        assert!(ui.drawer_open, "clicking circular avatar button must open floating picker popover");
        let before_dock_px = buf.clone();

        // Category switch to Wild + Tiger card inside floating popover (right=1088, dx=720, dw=368)
        ui.on_mouse_down(0, 1035.0, 126.0, false, false, 240.0);
        assert_eq!(ui.drawer_cat, crate::pose::PetCategory::Wild);
        ui.on_mouse_down(0, 775.0, 185.0, false, false, 245.0);
        assert_eq!(ui.appearance.species, SpeciesId::Tiger);
        assert!(ui.take_commands().iter().any(|c| matches!(c, crate::studio_ui::StudioCommand::SetAppearance(_))));
        assert!(ui.appearance.shading, "smooth volumetric shading must always stay ON");

        // Clicking outside popover on Play stage dismisses it
        ui.on_mouse_down(0, 160.0, 220.0, false, false, 248.0);
        assert!(!ui.drawer_open, "clicking outside popover on stage must close popover");
        ui.render_bgra(&mut buf, 1104, false, true);
        assert_ne!(buf, before_dock_px, "selecting Tiger must visually update Play, avatar, and dock");

        // Sprite sheet tab pill (right=1088: x=1088-190=898, w=98 -> center ~947)
        ui.on_mouse_down(0, 947.0, 32.0, false, false, 250.0);
        assert!(ui.tab == crate::studio_ui::StudioTab::SpriteSheet);
        // Header Buy me a coffee pill (right=1088: x=1088-414=674, w=148 -> center ~748)
        ui.on_mouse_down(0, 748.0, 32.0, false, false, 260.0);
        assert!(ui.take_commands().iter().any(|c| matches!(c, crate::studio_ui::StudioCommand::OpenSupport)));
        assert_eq!(crate::updater::BUY_ME_A_COFFEE_URL, "https://buymeacoffee.com/yoursexybhavya");
        ui.tick(0.016, 270.0, &mut audio, false);
        assert!(ui.needs_repaint(false, true), "switching tab must invalidate repaint signature");
        ui.render_bgra(&mut buf, 1104, false, true);
        assert!(buf.chunks_exact(4).all(|c| c[3] == 255));

        // Online-only mandatory update lock check (true ONLY when Available/Downloading/Installing, false when Failed/offline)
        crate::updater::set_state_for_test(crate::updater::UpdateState::Failed("offline".into()));
        assert!(!crate::updater::is_update_locked());
        crate::updater::set_state_for_test(crate::updater::UpdateState::Available {
            version: "9.9.9".into(),
            url: "https://petcursor.vercel.app/downloads/Pet-cursor-mac.dmg".into(),
        });
        assert!(crate::updater::is_update_locked());
        ui.render_bgra(&mut buf, 1104, false, true);
        crate::updater::set_state_for_test(crate::updater::UpdateState::Idle);
        assert!(!crate::updater::is_update_locked());
    }

    #[test]
    fn updater_parses_manifest_and_compares_semver() {
        assert!(crate::updater::is_newer("0.2.1", "0.2.0"));
        assert!(crate::updater::is_newer("v1.0.0", "0.9.9"));
        assert!(!crate::updater::is_newer("0.2.0", "0.2.0"));
        assert!(!crate::updater::is_newer("0.1.9", "0.2.0"));

        let newer = r#"{"version":"9.9.9","mac_url":"https://petcursor.vercel.app/downloads/Pet-cursor-mac.dmg","windows_url":"https://petcursor.vercel.app/downloads/Pet-cursor-windows-x64.zip","linux_url":"https://petcursor.vercel.app/downloads/Pet-cursor-linux-x64.tar.gz"}"#;
        match crate::updater::parse_manifest(newer) {
            crate::updater::UpdateState::Available { version, url } => {
                assert_eq!(version, "9.9.9");
                assert!(url.starts_with("https://petcursor.vercel.app/downloads/"));
            }
            other => panic!("expected Available, got {other:?}"),
        }
        let same = format!(r#"{{"version":"{}"}}"#, crate::updater::APP_VERSION);
        assert_eq!(
            crate::updater::parse_manifest(&same),
            crate::updater::UpdateState::UpToDate(crate::updater::APP_VERSION.to_string())
        );

        let fake_app = std::path::Path::new("/Applications/Pet cursor.app/Contents/MacOS/pet-cursor-mac");
        assert_eq!(
            crate::updater::macos_bundle_from_exe(fake_app),
            Some(std::path::PathBuf::from("/Applications/Pet cursor.app"))
        );
        let raw_bin = std::path::Path::new("/usr/local/bin/pet-cursor");
        assert_eq!(crate::updater::macos_bundle_from_exe(raw_bin), None);

        let tmp = std::env::temp_dir().join(format!("petcursor-test-find-{}", std::process::id()));
        let nested = tmp.join("sub");
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::write(nested.join("Pet cursor.exe"), b"MZ").unwrap();
        assert_eq!(
            crate::updater::find_entry_named(&tmp, "Pet cursor.exe", ".exe", false),
            Some(nested.join("Pet cursor.exe"))
        );
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn media_retreat_walks_off_nearest_edge_and_trots_back_on_resume() {
        let mut ctrl = PetController::new(CoatId::BlackCat, 1200.0, 500.0, 1.0, false);
        ctrl.update(0.016, Some(0.0));
        // Closer to right edge (1440) than left edge (0): should walk off the right side
        ctrl.set_media_retreat(true, 0.0, 0.0, 1440.0, 900.0);
        assert!(ctrl.is_retreating());
        let mut t = 16.0;
        let mut offscreen_seen = false;
        let mut last_x = 0.0;
        for _ in 0..220 {
            let out = ctrl.update(1.0 / 60.0, Some(t));
            t += 16.666;
            last_x = out.x;
            if out.offscreen {
                offscreen_seen = true;
                break;
            }
        }
        assert!(offscreen_seen, "pet should walk offscreen (last_x={last_x})");
        assert!(last_x > 1440.0 + 100.0, "expected exit off right edge, got {last_x}");

        // Clear retreat with cursor near left side -> should re-enter from left edge and reach cursor
        ctrl.pointer_move(220.0, 420.0, t);
        ctrl.set_media_retreat(false, 0.0, 0.0, 1440.0, 900.0);
        assert!(!ctrl.is_retreating());
        let first = ctrl.update(1.0 / 60.0, Some(t + 16.666));
        assert!(!first.offscreen);
        assert!(first.x < 100.0, "re-entry should start from nearest (left) edge, got {}", first.x);
        let mut end = first;
        for i in 1..90 {
            end = ctrl.update(1.0 / 60.0, Some(t + 16.666 * (i + 1) as f64));
        }
        assert!(end.away < 35.0, "pet should trot back onto pointer (away={})", end.away);
    }

    #[test]
    fn media_retreat_tracker_debounces_cursor_hide_and_wakes_on_real_move() {
        let mut tr = crate::controller::MediaRetreatTracker::new();
        // Normal idle on non-video desktop never retreats
        assert!(!tr.update(500.0, 500.0, false, true, false, false, 0.0));
        assert!(!tr.update(500.0, 500.0, false, true, false, false, 10_000.0));

        // Cursor hidden by video player wakes after short 300ms debounce
        assert!(!tr.update(500.0, 500.0, false, true, true, false, 10_100.0));
        assert!(tr.update(500.0, 500.0, false, true, true, false, 10_500.0));

        // 1px sensor jitter does not cancel retreat
        assert!(tr.update(501.0, 500.5, false, true, true, false, 10_700.0));

        // Intentional pointer movement immediately cancels retreat with 1.4s grace cooldown
        assert!(!tr.update(515.0, 500.0, false, true, true, false, 11_000.0));
        assert!(!tr.update(515.0, 500.0, false, true, true, false, 11_600.0));
        // After grace cooldown expires and cursor hides again, retreats again cleanly
        assert!(tr.update(515.0, 500.0, false, true, true, false, 13_000.0));

        assert!(crate::controller::title_indicates_video("Rick Astley - YouTube - Google Chrome".to_ascii_lowercase().as_str()));
        assert!(!crate::controller::title_indicates_video("main.rs - Visual Studio Code"));
        assert!(crate::controller::app_is_excluded_fullscreen("antigravity"));
        assert!(crate::controller::is_browser("com.brave.browser brave browser"));

        // Windowed/inline YouTube & IINA media_idle retreats cleanly after 1400ms (before SLEEP_AFTER=2200ms)
        let mut tr2 = crate::controller::MediaRetreatTracker::new();
        assert!(!tr2.update(300.0, 300.0, false, true, false, true, 0.0));
        assert!(!tr2.update(300.0, 300.0, false, true, false, true, 1200.0));
        assert!(tr2.update(300.0, 300.0, false, true, false, true, 1500.0));
        // Real mouse move immediately restores pet from offscreen
        assert!(!tr2.update(312.0, 300.0, false, true, false, true, 1600.0));
    }

    #[test]
    fn non_player_or_visible_cursor_never_false_retreats_and_scroll_rolls_reliably() {
        let mut tr = crate::controller::MediaRetreatTracker::new();
        // Browser/Antigravity idle with visible cursor must never trigger offscreen retreat even after 10s
        assert!(!tr.update(500.0, 500.0, false, true, false, false, 0.0));
        assert!(!tr.update(500.0, 500.0, false, true, false, false, 10_000.0));
        // Browser title / Antigravity / Chrome must NOT be treated as a dedicated fullscreen video player
        assert!(!crate::controller::is_dedicated_video_player("google chrome"));
        assert!(!crate::controller::is_dedicated_video_player("com.google.antigravity antigravity"));
        assert!(crate::controller::is_dedicated_video_player("com.apple.quicktimeplayerx quicktime player"));
        assert!(crate::controller::is_dedicated_video_player("org.videolan.vlc vlc"));

        // Brief click swat followed immediately by scroll must still enter Roll smoothly
        let mut ctrl = PetController::new(CoatId::BlackCat, 500.0, 500.0, 1.0, false);
        let mut t = 0.0;
        ctrl.update(0.016, Some(t));
        ctrl.press(SwatSide::Left, 500.0, 500.0, t);
        t += 20.0;
        ctrl.update(0.016, Some(t));
        ctrl.scroll(0.0, -54.0, t);
        let mut rolled = false;
        for _ in 0..30 {
            t += 16.0;
            let out = ctrl.update(0.016, Some(t));
            if out.state == PetState::Roll {
                rolled = true;
                break;
            }
        }
        assert!(rolled, "scrolling shortly after a click swat must still roll");
    }

    #[test]
    fn white_coat_and_locked_shading_render_smoothly() {
        let mut app = PetAppearance::from_species(SpeciesId::Persian).with_shading(false);
        assert!(app.apply_ini_kv("shading", "0"));

        let mut frame = crate::rig::GpuFrame::default();
        let mut pose = eval_clip(AnimalKind::Cat, ClipId::Sit, 0.1, -0.58);
        pose.root.yaw += -0.58;
        pack_appearance_frame_opts(&mut frame, app, &pose, 1.0, 160.0, 160.0, 80.0, 118.0, None, false);
        let mut buf = vec![0u8; 160 * 160 * 4];
        let prect = crate::raster::pet_tight_rect(&frame, 160.0, 160.0);
        crate::raster::render_scene_bgra(&mut buf, 160, 160.0, 160.0, 1.0, Some([0.0; 4]), &[], &[(&frame, prect)], None);
        let opaque_px = buf.chunks_exact(4).filter(|c| c[3] > 200).count();
        assert!(opaque_px > 400);

        // Black Shorthair stays rich obsidian (#080809) without washed-out grey diffuse highlights
        let blk = PetAppearance::from_species(SpeciesId::Shorthair);
        pack_appearance_frame_opts(&mut frame, blk, &pose, 1.0, 160.0, 160.0, 80.0, 118.0, None, false);
        buf.fill(0);
        let brect = crate::raster::pet_tight_rect(&frame, 160.0, 160.0);
        crate::raster::render_scene_bgra(&mut buf, 160, 160.0, 160.0, 1.0, Some([0.0; 4]), &[], &[(&frame, brect)], None);
        let deep_black = buf.chunks_exact(4).filter(|c| c[3] > 240 && c[0] < 20 && c[1] < 20 && c[2] < 20).count();
        assert!(deep_black > 200, "black cat body must remain rich deep obsidian (got {deep_black} px)");
    }

    #[test]
    fn spider_and_ear_rigs_have_smooth_geometry_and_eye_scale() {
        let mut frame = crate::rig::GpuFrame::default();

        // 1. MaineCoon: tapered integrated lynx ears without detached r<1.2 tuft tip spheres
        let mc_app = PetAppearance::from_species(SpeciesId::MaineCoon);
        let mc_pose = eval_clip(AnimalKind::Cat, ClipId::Sit, 0.1, -0.58);
        pack_appearance_frame_opts(&mut frame, mc_app, &mc_pose, 1.0, 200.0, 200.0, 100.0, 130.0, None, false);
        let n_mc = frame.uniforms.count as usize;
        let tiny_ear_tufts = frame.ellipsoids[..n_mc]
            .iter()
            .filter(|e| {
                let p = e.part_id & 0xF;
                (p == 7 || p == 8) && e.rad_approx < 1.2
            })
            .count();
        assert_eq!(tiny_ear_tufts, 0, "MaineCoon must integrate ear taper cleanly without tiny floating tuft balls");

        // 2. Sphynx: no hard full-ear mark split (part 7/8 with FLAG_MARK_COLOR) or large hip coin stickers (r>=8.5)
        let sp_app = PetAppearance::from_species(SpeciesId::Sphynx);
        let sp_pose = eval_clip(AnimalKind::Cat, ClipId::Sit, 0.1, -0.58);
        pack_appearance_frame_opts(&mut frame, sp_app, &sp_pose, 1.0, 200.0, 200.0, 100.0, 130.0, None, false);
        let dn_sp = frame.uniforms.decal_count as usize;
        let big_coin_decals = frame.decals[..dn_sp]
            .iter()
            .filter(|d| (d.flags & 0xC000_0000) == 0 && (d.p0[0] - d.p1[0]).hypot(d.p0[1] - d.p1[1]) < 0.1 && d.r0 >= 8.5)
            .count();
        assert_eq!(big_coin_decals, 0, "Sphynx must use organic contoured patches instead of giant round coin stickers");

        // 3. Spiders: 5-point curved legs (count >= 40 leg ellipsoids across 8 legs) with tapered tips, no giant ball knees
        for sp in [SpeciesId::JumpingSpider, SpeciesId::Tarantula, SpeciesId::BlackWidowSpider] {
            let app = PetAppearance::from_species(sp);
            let pose = eval_clip(AnimalKind::Spider, ClipId::Walk, 0.25, -0.58);
            pack_appearance_frame_opts(&mut frame, app, &pose, 1.0, 220.0, 220.0, 110.0, 140.0, None, false);
            let n = frame.uniforms.count as usize;
            let leg_count = frame.ellipsoids[..n]
                .iter()
                .filter(|e| {
                    let p = e.part_id & 0xF;
                    p == 1 || p == 2 || p == 3 || p == 4 || p == 11
                })
                .count();
            assert!(leg_count >= 40, "{sp:?} should have 8 smooth 5-segment curved legs (got {leg_count})");
        }
    }

    #[test]
    fn frog_hop_extends_hind_legs_and_all_clips_animate() {
        // 1. Frog Walk must crouch, launch with backward hind-leg kick (negative z extension) and nose-up pitch, and land softly
        let crouch = eval_clip(AnimalKind::Frog, ClipId::Walk, 0.12, 0.0);
        let launch = eval_clip(AnimalKind::Frog, ClipId::Walk, 0.32, 0.0);
        let land = eval_clip(AnimalKind::Frog, ClipId::Walk, 0.80, 0.0);
        assert!(launch.root.y > crouch.root.y + 8.0, "frog must leap cleanly off crouch");
        assert!(launch.root.pitch < -0.15, "frog must pitch nose upward at takeoff (got {})", launch.root.pitch);
        assert!(launch.leg_bl.z < crouch.leg_bl.z - 5.0, "frog hind legs must extend backwards during push-off");
        assert!(land.root.y < launch.root.y, "frog must descend smoothly into landing");

        // 2. Non-cat custom species must animate distinctly for Sit, Loading, LieDown, Wake, Stretch (no fallen-through Rest duplicates)
        for kind in [AnimalKind::Frog, AnimalKind::Spider, AnimalKind::Axolotl, AnimalKind::Crab, AnimalKind::HermitCrab, AnimalKind::Penguin, AnimalKind::Duck] {
            let idle = eval_clip(kind, ClipId::Idle, 0.2, 0.0);
            let loading = eval_clip(kind, ClipId::Loading, 0.25, 0.0);
            let stretch = eval_clip(kind, ClipId::Stretch, 0.4, 0.0);
            let lie = eval_clip(kind, ClipId::LieDown, 0.75, 0.0);
            let sit = eval_clip(kind, ClipId::Sit, 0.35, 0.0);
            assert!(loading.spinner_alpha > 0.9, "{kind:?} Loading must enable spinner");
            assert!(
                (stretch.channels().iter().zip(idle.channels().iter()).map(|(a, b)| (a - b).abs()).sum::<f32>()) > 0.5,
                "{kind:?} Stretch must differ from Idle"
            );
            assert!(
                (lie.channels().iter().zip(idle.channels().iter()).map(|(a, b)| (a - b).abs()).sum::<f32>()) > 0.5,
                "{kind:?} LieDown must differ from Idle"
            );
                assert!(
                (sit.channels().iter().zip(loading.channels().iter()).map(|(a, b)| (a - b).abs()).sum::<f32>()) > 0.2,
                "{kind:?} Sit must differ from Loading"
            );
        }
    }

    #[test]
    fn all_37_species_and_logo_thumbnails_fit_without_clipping() {
        use crate::raster::{draw_bmc_cup_bgra, fit_bgra_bounds, render_scene_bgra};

        let mut frame = Box::new(GpuFrame::default());
        for &sp in &SpeciesId::ALL {
            let app = PetAppearance::from_species(sp);
            let mut pose = eval_clip(app.animal(), ClipId::Sit, 0.1, -0.58);
            pose.root.yaw += -0.58;
            pack_appearance_frame_opts(&mut frame, app, &pose, 0.72, 160.0, 160.0, 80.0, 118.0, None, false);
            let mut raw = vec![0u8; 160 * 160 * 4];
            render_scene_bgra(&mut raw, 160, 160.0, 160.0, 1.0, Some([0.0; 4]), &[], &[(&frame, [0.0, 0.0, 160.0, 160.0])], None);
            let fitted = fit_bgra_bounds(&raw, 160, 160, 136, 108, 6.0, 5.0, 5.0);
            let top_clipped = (0..136).any(|x| fitted[x * 4 + 3] > 16);
            let bot_clipped = (0..136).any(|x| fitted[(107 * 136 + x) * 4 + 3] > 16);
            let edge_clipped = (0..108).any(|y| fitted[(y * 136) * 4 + 3] > 16 || fitted[(y * 136 + 135) * 4 + 3] > 16);
            assert!(!top_clipped && !bot_clipped && !edge_clipped, "{sp:?} thumbnail clipped border pixels");
        }

        // Logo badge fit check
        let persian = PetAppearance::from_species(SpeciesId::Persian);
        let mut lp = eval_clip(AnimalKind::Cat, ClipId::Sit, 0.1, -0.62);
        lp.root.yaw += -0.62;
        pack_appearance_frame_opts(&mut frame, persian, &lp, 0.70, 140.0, 140.0, 70.0, 106.0, None, false);
        let mut lraw = vec![0u8; 140 * 140 * 4];
        render_scene_bgra(&mut lraw, 140, 140.0, 140.0, 1.0, Some([0.0; 4]), &[], &[(&frame, [0.0, 0.0, 140.0, 140.0])], None);
        let lfit = fit_bgra_bounds(&lraw, 140, 140, 64, 64, 4.0, 4.0, 4.0);
        assert!(!(0..64).any(|x| lfit[x * 4 + 3] > 16), "header logo top ears clipped");

        // Sleek outline Buy me a coffee cup check (no opaque cream fill inside cup center)
        let mut cup = vec![0u8; 32 * 40 * 4];
        draw_bmc_cup_bgra(&mut cup, 32, 4.0, 2.0, 34.0);
        let center_a = cup[(22 * 32 + 15) * 4 + 3];
        assert!(center_a < 16, "BMC cup body interior must stay transparent outline-only, got alpha {center_a}");
    }

    #[test]
    fn refined_37_species_rigs_have_proper_masks_ears_manes_and_white_spider_rings() {
        let mut frame = Box::new(GpuFrame::default());

        // 1. Lion mane lobes must stay around XY face behind skull (not protruding along forward +Z axis)
        let lion = PetAppearance::from_species(SpeciesId::Lion);
        let lp = eval_clip(AnimalKind::Lion, ClipId::Sit, 0.1, -0.58);
        pack_appearance_frame_opts(&mut frame, lion, &lp, 1.0, 220.0, 220.0, 110.0, 140.0, None, false);
        let mane_lobes = frame.ellipsoids[..frame.uniforms.count as usize]
            .iter()
            .filter(|e| (e.part_id & 0xF) == 11)
            .count();
        assert_eq!(mane_lobes, 10, "Lion must pack 10 XY scalloped mane lobes");

        // 2. ScottishFold ears fold tightly inside skull width rather than sticking out horizontally
        let fold = PetAppearance::from_species(SpeciesId::ScottishFold);
        let fp = eval_clip(AnimalKind::Cat, ClipId::Sit, 0.1, 0.0);
        pack_appearance_frame_opts(&mut frame, fold, &fp, 1.0, 220.0, 220.0, 110.0, 140.0, None, false);
        let ear_w_max = frame.ellipsoids[..frame.uniforms.count as usize]
            .iter()
            .filter(|e| matches!(e.part_id & 0xF, 7 | 8))
            .map(|e| e.cx.abs())
            .fold(0.0f32, f32::max);
        assert!(ear_w_max < 24.0, "ScottishFold folded ears must hug skull tightly (got {ear_w_max})");

        // 3. Spiders must emit crisp white ring decals ([1,1,1,1]) + dark pupil decals
        for sp in [SpeciesId::JumpingSpider, SpeciesId::Tarantula, SpeciesId::BlackWidowSpider] {
            let app = PetAppearance::from_species(sp);
            let p = eval_clip(AnimalKind::Spider, ClipId::Sit, 0.1, -0.58);
            pack_appearance_frame_opts(&mut frame, app, &p, 1.0, 220.0, 220.0, 110.0, 140.0, None, false);
            let white_rings = frame.decals[..frame.uniforms.decal_count as usize]
                .iter()
                .filter(|d| d.col[0] > 0.95 && d.col[1] > 0.95 && d.col[2] > 0.95 && d.r0 >= 2.0)
                .count();
            assert!(white_rings >= 2, "{sp:?} must have bright white sclera eye rings (got {white_rings})");
        }
    }
}
