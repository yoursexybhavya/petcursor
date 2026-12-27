#![allow(dead_code)]

use crate::audio::AudioEngine;
use crate::clips::{eval_clip, ClipId};
use crate::controller::{
    app_is_excluded_fullscreen, is_browser, is_dedicated_video_player, title_indicates_video,
    MediaRetreatTracker, PetController, PetState, SwatSide,
};
use crate::pose::PetAppearance;
use crate::raster::{dot_tight_rect, pet_tight_rect, render_scene_bgra, yarn_tight_rect, GpuDotUniforms};
use crate::rig::{pack_appearance_frame_opts, GpuFrame};
use crate::studio_ui::{StudioCommand, StudioUi};
use crate::updater::{
    check_for_updates_async, current_state, is_update_locked, maybe_recheck_updates, UpdateState,
};
use crate::yarn::YarnBall;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

mod x11;
use x11::{DisplayConn, XEvent};

const OVERLAY_SZ: usize = 440;
const YARN_SZ: usize = 260;
const DOT_SZ: usize = 36;

static QUIT_REQ: AtomicBool = AtomicBool::new(false);
static SHOW_STUDIO_REQ: AtomicBool = AtomicBool::new(false);

extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    fn flock(fd: i32, op: i32) -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
}

extern "C" fn on_sig(sig: i32) {
    if sig == 10 {
        SHOW_STUDIO_REQ.store(true, Ordering::SeqCst);
    } else {
        QUIT_REQ.store(true, Ordering::SeqCst);
    }
}

fn acquire_single_instance_lock() -> Option<File> {
    let dir = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let lock_path = dir.join("pet-cursor.lock");
    let mut file = OpenOptions::new().read(true).write(true).create(true).open(&lock_path).ok()?;
    unsafe {
        if flock(file.as_raw_fd(), 2 | 4) != 0 {
            let mut s = String::new();
            let _ = file.read_to_string(&mut s);
            if let Ok(pid) = s.trim().parse::<i32>() {
                if pid > 0 {
                    kill(pid, 10);
                }
            }
            return None;
        }
    }
    let _ = file.set_len(0);
    let _ = file.seek(SeekFrom::Start(0));
    let _ = writeln!(file, "{}", std::process::id());
    Some(file)
}

#[derive(Clone)]
struct Prefs {
    appearance: PetAppearance,
    scale: f32,
    volume: f32,
    sound: bool,
    cursor_replace: bool,
    yarn: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            appearance: PetAppearance::default(),
            scale: 1.25,
            volume: 0.72,
            sound: true,
            cursor_replace: true,
            yarn: true,
        }
    }
}

fn linux_audio_output_running() -> bool {
    let Ok(cards) = fs::read_dir("/proc/asound") else {
        return false;
    };
    for card in cards.flatten() {
        let name = card.file_name();
        if !name.to_string_lossy().starts_with("card") {
            continue;
        }
        let Ok(pcms) = fs::read_dir(card.path()) else {
            continue;
        };
        for pcm in pcms.flatten() {
            if !pcm.file_name().to_string_lossy().starts_with("pcm") {
                continue;
            }
            let Ok(subs) = fs::read_dir(pcm.path()) else {
                continue;
            };
            for sub in subs.flatten() {
                if !sub.file_name().to_string_lossy().starts_with("sub") {
                    continue;
                }
                if let Ok(st) = fs::read_to_string(sub.path().join("status")) {
                    if st.contains("RUNNING") {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn prefs_path() -> PathBuf {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("PetCursor").join("prefs.ini")
}

impl Prefs {
    fn load() -> Self {
        let mut p = Self::default();
        let Ok(txt) = fs::read_to_string(prefs_path()) else {
            return p;
        };
        for line in txt.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let (k, v) = (k.trim(), v.trim());
            if p.appearance.apply_ini_kv(k, v) {
                continue;
            }
            match k {
                "scale" => p.scale = v.parse().unwrap_or(p.scale).clamp(0.7, 2.0),
                "volume" => p.volume = v.parse().unwrap_or(p.volume).clamp(0.0, 1.0),
                "sound" => p.sound = v != "false" && v != "0",
                "cursor_replace" => p.cursor_replace = v != "false" && v != "0",
                "yarn" => p.yarn = v != "false" && v != "0",
                _ => {}
            }
        }
        p
    }

    fn save(&self) {
        let path = prefs_path();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let body = format!(
            "{}\nscale={:.3}\nvolume={:.3}\nsound={}\ncursor_replace={}\nyarn={}\n",
            self.appearance.format_ini(),
            self.scale,
            self.volume,
            self.sound,
            self.cursor_replace,
            self.yarn,
        );
        let _ = fs::write(path, body);
    }
}

fn build_icon_argb() -> [u32; 32 * 32] {
    let mut frame = Box::new(GpuFrame::default());
    let app = PetAppearance::default();
    let mut pose = eval_clip(app.animal(), ClipId::Sit, 0.1, -0.58);
    pose.root.yaw += -0.58;
    pack_appearance_frame_opts(&mut frame, app, &pose, 0.56, 32.0, 32.0, 16.0, 24.0, None, false);
    let mut bgra = vec![0u8; 32 * 32 * 4];
    render_scene_bgra(&mut bgra, 32, 32.0, 32.0, 1.0, Some([0.0; 4]), &[], &[(&frame, [0.0, 0.0, 32.0, 32.0])], None);
    let mut out = [0u32; 32 * 32];
    for (i, ch) in bgra.chunks_exact(4).enumerate() {
        out[i] = u32::from_le_bytes([ch[0], ch[1], ch[2], ch[3]]);
    }
    out
}

pub fn run_app() {
    let Some(_lock_file) = acquire_single_instance_lock() else {
        return;
    };
    check_for_updates_async();
    unsafe {
        signal(2, on_sig);
        signal(10, on_sig);
        signal(15, on_sig);
    }
    let mut dpy = match DisplayConn::connect() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Pet cursor Linux requires X11 or XWayland ($DISPLAY): {e}");
            return;
        }
    };

    let mut prefs = Prefs::load();
    let icon = build_icon_argb();
    let mut st_w = 1104usize;
    let mut st_h = 700usize;
    let Ok((st_win, st_gc, st_depth)) = dpy.create_studio_window(100, 80, st_w as u16, st_h as u16, "Pet cursor", &icon) else {
        return;
    };
    let Ok((ov_win, ov_gc, ov_depth)) = dpy.create_argb_overlay(0, 0, OVERLAY_SZ as u16, OVERLAY_SZ as u16) else {
        return;
    };
    let Ok((yarn_win, yarn_gc, yarn_depth)) = dpy.create_argb_overlay(0, 0, YARN_SZ as u16, YARN_SZ as u16) else {
        return;
    };
    let Ok((dot_win, dot_gc, dot_depth)) = dpy.create_argb_overlay(0, 0, DOT_SZ as u16, DOT_SZ as u16) else {
        return;
    };

    let _ = dpy.set_input_passthrough(ov_win, true, OVERLAY_SZ as u16, OVERLAY_SZ as u16);
    let _ = dpy.set_input_passthrough(dot_win, true, DOT_SZ as u16, DOT_SZ as u16);
    let _ = dpy.set_input_passthrough(yarn_win, true, YARN_SZ as u16, YARN_SZ as u16);
    let _ = dpy.map_window(st_win);

    let (gx0, gy0, _, _, mask0) = dpy.query_pointer(dpy.root).unwrap_or((400, 300, 400, 300, 0));
    let mut ctrl = PetController::new_pet(prefs.appearance, gx0 as f32, gy0 as f32, prefs.scale, false);
    ctrl.set_bounds(0.0, 0.0);
    let mut yarn = YarnBall::new();
    yarn.set_bounds(0.0, dpy.screen_w.max(800) as f32, 38.0, dpy.screen_h.max(600) as f32 - 28.0, prefs.scale, true);
    let mut audio = AudioEngine::new_pet(prefs.appearance, prefs.sound, prefs.volume);
    let mut studio = StudioUi::new_pet(prefs.appearance, st_w as f32, st_h as f32, prefs.volume, prefs.sound);
    let mut studio_buf = vec![0u8; st_w * st_h * 4];
    let mut ov_buf = vec![0u8; OVERLAY_SZ * OVERLAY_SZ * 4];
    let mut yarn_buf = vec![0u8; YARN_SZ * YARN_SZ * 4];
    let mut dot_buf = vec![0u8; DOT_SZ * DOT_SZ * 4];
    let mut gpu_frame = Box::new(GpuFrame::default());

    let start = Instant::now();
    let mut last_tick = start;
    let mut paused = false;
    let mut studio_visible = true;
    let mut studio_rect = (100i32, 80i32, st_w as i32, st_h as i32);
    let mut prev_cat_pos: Option<(f32, f32)> = None;
    let mut ripples: Option<(f32, f32, f32, f32)> = None;
    let mut yarn_held = false;
    let mut prev_yarn_hit: (i16, i16, u16, u16) = (0, 0, 0, 0);
    let mut ov_mapped = false;
    let mut yarn_mapped = false;
    let mut dot_mapped = false;
    let mut desktop_drag = false;
    let mut last_mask = mask0;
    let mut last_click_ms = 0.0f64;
    let mut last_st_pos = (0i16, 0i16);
    let mut xdnd_tick = 0u32;
    let mut prev_ov_rect = [0usize; 4];
    let mut prev_yarn_rect = [0usize; 4];
    let mut studio_dirty = true;
    let mut retreat_tracker = MediaRetreatTracker::new();
    let mut last_media_probe_ms = -1e9f64;
    let mut cached_cursor_blank = false;
    let mut cached_media_playback = false;
    let mut had_raw_action = false;
    let mut was_upd_locked = false;

    while !QUIT_REQ.load(Ordering::Relaxed) {
        if SHOW_STUDIO_REQ.swap(false, Ordering::SeqCst) {
            if !studio_visible {
                studio_visible = true;
                let _ = dpy.map_window(st_win);
            }
            let _ = dpy.configure_pos_above(st_win, studio_rect.0, studio_rect.1, true);
            studio_dirty = true;
        }
        let now = Instant::now();
        let now_ms = now.duration_since(start).as_secs_f64() * 1000.0;
        maybe_recheck_updates(now_ms);
        let upd_locked = is_update_locked();
        if upd_locked && !was_upd_locked {
            if !studio_visible {
                studio_visible = true;
                let _ = dpy.map_window(st_win);
            }
            let _ = dpy.configure_pos_above(st_win, studio_rect.0, studio_rect.1, true);
            studio_dirty = true;
        }
        was_upd_locked = upd_locked;
        let dt = now.duration_since(last_tick).as_secs_f32().clamp(1.0 / 240.0, 0.05);
        last_tick = now;

        let (gx, gy, _, _, pmask) = dpy.query_pointer(dpy.root).unwrap_or((gx0, gy0, 0, 0, last_mask));
        let inside_studio = studio_visible
            && gx as i32 >= studio_rect.0
            && gx as i32 <= studio_rect.0 + studio_rect.2
            && gy as i32 >= studio_rect.1
            && gy as i32 <= studio_rect.1 + studio_rect.3;

        while let Some(ev) = dpy.poll_event() {
            match ev {
                XEvent::ConfigureNotify { win, x, y, w, h } if win == st_win => {
                    let nw = (w as usize).max(640);
                    let nh = (h as usize).max(480);
                    studio_rect = (x, y, nw as i32, nh as i32);
                    if nw != st_w || nh != st_h {
                        st_w = nw;
                        st_h = nh;
                        studio_buf.resize(st_w * st_h * 4, 0);
                        studio.resize(st_w as f32, st_h as f32);
                    }
                    studio_dirty = true;
                }
                XEvent::DeleteWindow { win } if win == st_win => {
                    studio_visible = false;
                    let _ = dpy.unmap_window(st_win);
                    QUIT_REQ.store(true, Ordering::SeqCst);
                }
                XEvent::MotionNotify { win, x, y } if win == st_win => {
                    last_st_pos = (x, y);
                    studio.on_mouse_move(x as f32, y as f32, now_ms);
                    studio_dirty = true;
                }
                XEvent::ButtonPress { win, button, x, y, state, .. } if win == st_win => {
                    last_st_pos = (x, y);
                    let ctrl_down = (state & 4) != 0;
                    match button {
                        1 => {
                            let dbl = (now_ms - last_click_ms) < 350.0;
                            last_click_ms = now_ms;
                            studio.on_mouse_down(0, x as f32, y as f32, ctrl_down, dbl, now_ms);
                        }
                        2 => studio.on_mouse_down(2, x as f32, y as f32, ctrl_down, false, now_ms),
                        3 => studio.on_mouse_down(1, x as f32, y as f32, ctrl_down, false, now_ms),
                        4 => studio.on_scroll(0.0, 54.0, now_ms),
                        5 => studio.on_scroll(0.0, -54.0, now_ms),
                        6 => studio.on_scroll(-54.0, 0.0, now_ms),
                        7 => studio.on_scroll(54.0, 0.0, now_ms),
                        _ => {}
                    }
                    studio_dirty = true;
                }
                XEvent::ButtonRelease { win, button, x, y, state, .. } if win == st_win => {
                    let ctrl_down = (state & 4) != 0;
                    match button {
                        1 => studio.on_mouse_up(0, x as f32, y as f32, ctrl_down, now_ms),
                        2 => studio.on_mouse_up(2, x as f32, y as f32, ctrl_down, now_ms),
                        3 => studio.on_mouse_up(1, x as f32, y as f32, ctrl_down, now_ms),
                        _ => {}
                    }
                    studio_dirty = true;
                }
                XEvent::LeaveNotify { win } if win == st_win => {
                    let _ = last_st_pos;
                }
                XEvent::Expose { win } if win == st_win => {
                    studio_dirty = true;
                }
                XEvent::RawMotion => {
                    if !upd_locked && !inside_studio && !paused {
                        ctrl.pointer_move(gx as f32, gy as f32, now_ms);
                    }
                }
                XEvent::RawButtonPress { detail } => {
                    if !upd_locked && !inside_studio && !paused {
                        had_raw_action = true;
                        let px = gx as f32;
                        let py = gy as f32;
                        match detail {
                            1 => {
                                let (ycx, ycy) = yarn.center_2d();
                                if prefs.yarn && (px - ycx).hypot(py - ycy) <= yarn.r + 22.0 {
                                    yarn_held = true;
                                    ctrl.pointer_move(px, py, now_ms);
                                    ctrl.grab(yarn.r * 1.45 / prefs.scale, yarn.r * crate::math::COS_E, None);
                                } else {
                                    let ctrl_down = (pmask & 4) != 0;
                                    ctrl.press(if ctrl_down { SwatSide::Right } else { SwatSide::Left }, px, py, now_ms);
                                }
                            }
                            2 => ctrl.press(SwatSide::Both, px, py, now_ms),
                            3 => ctrl.press(SwatSide::Right, px, py, now_ms),
                            4 => ctrl.scroll(0.0, 54.0, now_ms),
                            5 => ctrl.scroll(0.0, -54.0, now_ms),
                            6 => ctrl.scroll(-54.0, 0.0, now_ms),
                            7 => ctrl.scroll(54.0, 0.0, now_ms),
                            _ => {}
                        }
                    }
                }
                XEvent::RawButtonRelease { detail } if detail == 1 => {
                    if yarn_held {
                        yarn_held = false;
                        ctrl.drop();
                        yarn.release_throw();
                    }
                }
                XEvent::RawVolumeKey(loud) => {
                    if !upd_locked {
                        if inside_studio {
                            studio.trigger_volume_key(loud);
                            studio_dirty = true;
                        } else if !paused {
                            ctrl.meow(loud);
                        }
                    }
                }
                _ => {}
            }
        }

        // Core pointer button fallback if XInput2 Raw events aren't available
        let lbtn_now = (pmask & 0x0100) != 0;
        if !dpy.has_xi2() && !inside_studio && !paused {
            let px = gx as f32;
            let py = gy as f32;
            if (pmask & 0x0100) != (last_mask & 0x0100) {
                if lbtn_now {
                    let (ycx, ycy) = yarn.center_2d();
                    if prefs.yarn && (px - ycx).hypot(py - ycy) <= yarn.r + 22.0 {
                        yarn_held = true;
                        ctrl.pointer_move(px, py, now_ms);
                        ctrl.grab(yarn.r * 1.45 / prefs.scale, yarn.r * crate::math::COS_E, None);
                    } else {
                        ctrl.press(if (pmask & 4) != 0 { SwatSide::Right } else { SwatSide::Left }, px, py, now_ms);
                    }
                } else if yarn_held {
                    yarn_held = false;
                    ctrl.drop();
                    yarn.release_throw();
                }
            }
            if (pmask & 0x0200) != 0 && (last_mask & 0x0200) == 0 {
                had_raw_action = true;
                ctrl.press(SwatSide::Both, px, py, now_ms);
            }
            if (pmask & 0x0400) != 0 && (last_mask & 0x0400) == 0 {
                had_raw_action = true;
                ctrl.press(SwatSide::Right, px, py, now_ms);
            }
        }
        let had_btn_change = (pmask & 0x0700) != 0 || (pmask & 0x0700) != (last_mask & 0x0700);
        last_mask = pmask;

        // Cross-app XdndSelection file-drag detection (wool carry effect)
        if !lbtn_now || inside_studio || paused || yarn_held {
            if desktop_drag {
                desktop_drag = false;
                ctrl.drop();
            }
        } else if !desktop_drag {
            xdnd_tick = xdnd_tick.wrapping_add(1);
            if xdnd_tick % 4 == 0 && dpy.has_xdnd_drag() {
                desktop_drag = true;
                ctrl.grab(16.0, 0.0, None);
            }
        }

        if studio_visible {
            studio.tick(dt, now_ms, &mut audio, inside_studio || paused);
            for cmd in studio.take_commands() {
                match cmd {
                    StudioCommand::ToggleDesktopPause => paused = !paused,
                    StudioCommand::ToggleDesktopReplace => {
                        prefs.cursor_replace = !prefs.cursor_replace;
                        prefs.save();
                    }
                    StudioCommand::ToggleSound => {
                        prefs.sound = !prefs.sound;
                        audio.set_enabled(prefs.sound);
                        studio.sync_external_appearance(prefs.appearance, prefs.volume, prefs.sound);
                        prefs.save();
                    }
                    StudioCommand::SetVolume(v) => {
                        prefs.volume = v;
                        prefs.sound = v > 0.01;
                        audio.set_enabled(prefs.sound);
                        audio.set_volume(v);
                        studio.sync_external_appearance(prefs.appearance, v, prefs.sound);
                        prefs.save();
                    }
                    StudioCommand::SetAppearance(app) => {
                        prefs.appearance = app;
                        ctrl.set_appearance(app);
                        audio.set_appearance(app);
                        prefs.save();
                    }
                    StudioCommand::CheckUpdates => match current_state() {
                        UpdateState::Available { version, url } => {
                            crate::updater::install_update_async(version, url);
                            studio_dirty = true;
                        }
                        UpdateState::Downloading { .. } | UpdateState::Installing { .. } | UpdateState::Checking => {}
                        _ => {
                            check_for_updates_async();
                            studio_dirty = true;
                        }
                    },
                    StudioCommand::OpenSupport => {
                        crate::updater::open_url(crate::updater::BUY_ME_A_COFFEE_URL);
                    }
                }
            }
            if studio_dirty || studio.needs_repaint(paused, prefs.cursor_replace) {
                studio.render_bgra(&mut studio_buf, st_w, paused, prefs.cursor_replace);
                let _ = dpy.put_image_bgra(st_win, st_gc, st_depth, st_w, st_h, &studio_buf);
                studio_dirty = false;
            }
        }

        let external_desktop = !paused && !upd_locked && !inside_studio;
        if external_desktop {
            if (now_ms - last_media_probe_ms) >= 220.0 {
                last_media_probe_ms = now_ms;
                cached_cursor_blank = dpy.xfixes_cursor_is_blank();
                let (is_fs, wm_class, title) = dpy.active_window_class_and_title(st_win);
                let combined = format!("{wm_class} {title}");
                let excluded = app_is_excluded_fullscreen(&combined);
                let audio_active = linux_audio_output_running();
                cached_media_playback = !excluded
                    && ((is_dedicated_video_player(&combined) && (is_fs || audio_active))
                        || (is_browser(&combined)
                            && title_indicates_video(&title)
                            && (audio_active || is_fs)));
            }
        } else {
            last_media_probe_ms = -1e9;
            cached_cursor_blank = false;
            cached_media_playback = false;
        }
        let want_retreat = retreat_tracker.update(
            gx as f32,
            gy as f32,
            had_raw_action || had_btn_change || yarn_held,
            external_desktop,
            cached_cursor_blank,
            cached_media_playback,
            now_ms,
        );
        had_raw_action = false;
        ctrl.set_media_retreat(want_retreat, 0.0, 0.0, dpy.screen_w.max(800) as f32, dpy.screen_h.max(600) as f32);

        let show_desktop = !paused && !upd_locked && !inside_studio;
        let hide_cursor = if inside_studio {
            studio.wants_hidden_os_cursor()
        } else {
            show_desktop && (prefs.cursor_replace || retreat_tracker.active)
        };
        let _ = dpy.set_cursor_hidden(hide_cursor);

        if show_desktop {
            ctrl.pointer_move(gx as f32, gy as f32, now_ms);
            let out = ctrl.update(dt, Some(now_ms));
            if let Some((p, n)) = out.state_change {
                audio.on_state_change(p, n, now_ms);
            }
            if let Some(loud) = out.meow_event {
                audio.play_meow(loud, now_ms);
            }
            if let Some(hit) = out.hit {
                audio.play_paw(hit.side);
                ripples = Some((
                    (hit.x - out.x) / out.scale,
                    (hit.y - out.y) / out.scale,
                    0.0,
                    if hit.side == SwatSide::Both { 1.4 } else { 1.0 },
                ));
            }
            audio.update_loops(out.state, now_ms);
            if let Some(mut rp) = ripples {
                rp.2 += dt;
                ripples = if rp.2 >= 0.5 { None } else { Some(rp) };
            }
            let ripple_info = ripples.map(|r| (r.0, r.1, r.2 / 0.5, r.3));

            if out.offscreen {
                audio.update_loops(PetState::Idle, now_ms);
                if ov_mapped {
                    let _ = dpy.unmap_window(ov_win);
                    ov_mapped = false;
                }
                if yarn_mapped {
                    let _ = dpy.unmap_window(yarn_win);
                    yarn_mapped = false;
                }
                if dot_mapped {
                    let _ = dpy.unmap_window(dot_win);
                    dot_mapped = false;
                }
            } else {
            if prefs.yarn {
                yarn.interact_with_pet(&out, &mut prev_cat_pos, yarn_held, dt);
                let (ycx, ycy) = yarn.center_2d();
                let hover = yarn_held || (out.hotspot_x - ycx).hypot(out.hotspot_y - ycy) <= yarn.r + 10.0;
                let yx = (ycx - YARN_SZ as f32 * 0.5).floor() as i32;
                let yy = (ycy - YARN_SZ as f32 * 0.5).floor() as i32;
                let yu = yarn.pack_uniforms(YARN_SZ as f32, YARN_SZ as f32, yx as f32, yy as f32);
                let yrect = yarn_tight_rect(&yu, YARN_SZ as f32, YARN_SZ as f32);
                let yx0 = (yrect[0].floor() as isize).clamp(0, YARN_SZ as isize) as usize;
                let yy0 = (yrect[1].floor() as isize).clamp(0, YARN_SZ as isize) as usize;
                let yx1 = (yrect[2].ceil() as isize).clamp(0, YARN_SZ as isize) as usize;
                let yy1 = (yrect[3].ceil() as isize).clamp(0, YARN_SZ as isize) as usize;
                let next_hit = if hover {
                    let hr = yarn.r + 10.0;
                    let hx0 = ((ycx - yx as f32 - hr).floor() as isize).clamp(0, YARN_SZ as isize) as i16;
                    let hy0 = ((ycy - yy as f32 - hr).floor() as isize).clamp(0, YARN_SZ as isize) as i16;
                    let hx1 = ((ycx - yx as f32 + hr).ceil() as isize).clamp(0, YARN_SZ as isize) as i16;
                    let hy1 = ((ycy - yy as f32 + hr).ceil() as isize).clamp(0, YARN_SZ as isize) as i16;
                    (hx0, hy0, (hx1 - hx0).max(0) as u16, (hy1 - hy0).max(0) as u16)
                } else {
                    (0, 0, 0, 0)
                };
                if next_hit != prev_yarn_hit {
                    prev_yarn_hit = next_hit;
                    let _ = dpy.set_input_rect(yarn_win, next_hit.0, next_hit.1, next_hit.2, next_hit.3);
                }
                render_scene_bgra(&mut yarn_buf, YARN_SZ, YARN_SZ as f32, YARN_SZ as f32, 1.0, Some([0.0; 4]), &[(&yu, yrect)], &[], None);
                if !yarn_mapped {
                    let _ = dpy.map_window(yarn_win);
                    yarn_mapped = true;
                    prev_yarn_rect = [0, 0, YARN_SZ, YARN_SZ];
                }
                let uy0 = prev_yarn_rect[1].min(yy0);
                let ux0 = prev_yarn_rect[0].min(yx0);
                let ux1 = prev_yarn_rect[2].max(yx1);
                let uy1 = prev_yarn_rect[3].max(yy1);
                prev_yarn_rect = [yx0, yy0, yx1, yy1];
                let _ = dpy.configure_pos_above(yarn_win, yx, yy, true);
                let _ = dpy.put_image_subrect_bgra(yarn_win, yarn_gc, yarn_depth, YARN_SZ, YARN_SZ, ux0, uy0, ux1.saturating_sub(ux0), uy1.saturating_sub(uy0), &yarn_buf);
            } else if yarn_mapped {
                if prev_yarn_hit != (0, 0, 0, 0) {
                    prev_yarn_hit = (0, 0, 0, 0);
                    let _ = dpy.set_input_rect(yarn_win, 0, 0, 0, 0);
                }
                let _ = dpy.unmap_window(yarn_win);
                yarn_mapped = false;
            }

            let ox = (out.x - OVERLAY_SZ as f32 * 0.5).floor() as i32;
            let oy = (out.y - OVERLAY_SZ as f32 * 0.62).floor() as i32;
            let dlx = out.hotspot_x - ox as f32;
            let dly = out.hotspot_y - oy as f32;
            let dot_inside = prefs.cursor_replace
                && !retreat_tracker.active
                && dlx >= 10.0
                && dlx <= OVERLAY_SZ as f32 - 10.0
                && dly >= 10.0
                && dly <= OVERLAY_SZ as f32 - 10.0;
            pack_appearance_frame_opts(
                &mut gpu_frame,
                prefs.appearance,
                &out.pose,
                out.scale,
                OVERLAY_SZ as f32,
                OVERLAY_SZ as f32,
                out.x - ox as f32,
                out.y - oy as f32,
                ripple_info,
                false,
            );
            let prect = pet_tight_rect(&gpu_frame, OVERLAY_SZ as f32, OVERLAY_SZ as f32);
            let dot_in = if dot_inside {
                Some(GpuDotUniforms {
                    geom: [dlx, dly, 4.4, 2.5],
                    opts: [1.0, if lbtn_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                })
            } else {
                None
            };
            render_scene_bgra(&mut ov_buf, OVERLAY_SZ, OVERLAY_SZ as f32, OVERLAY_SZ as f32, 1.0, Some([0.0; 4]), &[], &[(&gpu_frame, prect)], dot_in.as_ref());
            let mut px0 = (prect[0].floor() as isize).clamp(0, OVERLAY_SZ as isize) as usize;
            let mut py0 = (prect[1].floor() as isize).clamp(0, OVERLAY_SZ as isize) as usize;
            let mut px1 = (prect[2].ceil() as isize).clamp(0, OVERLAY_SZ as isize) as usize;
            let mut py1 = (prect[3].ceil() as isize).clamp(0, OVERLAY_SZ as isize) as usize;
            if let Some(d) = dot_in.as_ref() {
                let dr = dot_tight_rect(d, OVERLAY_SZ as f32, OVERLAY_SZ as f32);
                px0 = px0.min((dr[0].floor() as isize).clamp(0, OVERLAY_SZ as isize) as usize);
                py0 = py0.min((dr[1].floor() as isize).clamp(0, OVERLAY_SZ as isize) as usize);
                px1 = px1.max((dr[2].ceil() as isize).clamp(0, OVERLAY_SZ as isize) as usize);
                py1 = py1.max((dr[3].ceil() as isize).clamp(0, OVERLAY_SZ as isize) as usize);
            }
            if !ov_mapped {
                let _ = dpy.map_window(ov_win);
                ov_mapped = true;
                prev_ov_rect = [0, 0, OVERLAY_SZ, OVERLAY_SZ];
            }
            let ux0 = prev_ov_rect[0].min(px0);
            let uy0 = prev_ov_rect[1].min(py0);
            let ux1 = prev_ov_rect[2].max(px1);
            let uy1 = prev_ov_rect[3].max(py1);
            prev_ov_rect = [px0, py0, px1, py1];
            let _ = dpy.configure_pos_above(ov_win, ox, oy, true);
            let _ = dpy.put_image_subrect_bgra(ov_win, ov_gc, ov_depth, OVERLAY_SZ, OVERLAY_SZ, ux0, uy0, ux1.saturating_sub(ux0), uy1.saturating_sub(uy0), &ov_buf);

            if prefs.cursor_replace && !retreat_tracker.active && !dot_inside {
                let d_out = GpuDotUniforms {
                    geom: [DOT_SZ as f32 * 0.5, DOT_SZ as f32 * 0.5, 4.4, 2.5],
                    opts: [1.0, if lbtn_now { 0.84 } else { 1.0 }, 0.18, 0.0],
                };
                let drect = dot_tight_rect(&d_out, DOT_SZ as f32, DOT_SZ as f32);
                let _ = drect;
                render_scene_bgra(&mut dot_buf, DOT_SZ, DOT_SZ as f32, DOT_SZ as f32, 1.0, Some([0.0; 4]), &[], &[], Some(&d_out));
                if !dot_mapped {
                    let _ = dpy.map_window(dot_win);
                    dot_mapped = true;
                }
                let _ = dpy.configure_pos_above(dot_win, gx as i32 - DOT_SZ as i32 / 2, gy as i32 - DOT_SZ as i32 / 2, true);
                let _ = dpy.put_image_bgra(dot_win, dot_gc, dot_depth, DOT_SZ, DOT_SZ, &dot_buf);
            } else if dot_mapped {
                let _ = dpy.unmap_window(dot_win);
                dot_mapped = false;
            }
            }
        } else {
            if ov_mapped {
                let _ = dpy.unmap_window(ov_win);
                ov_mapped = false;
            }
            if yarn_mapped {
                let _ = dpy.unmap_window(yarn_win);
                yarn_mapped = false;
            }
            if dot_mapped {
                let _ = dpy.unmap_window(dot_win);
                dot_mapped = false;
            }
        }

        if crate::updater::restart_requested() {
            break;
        }
        let target_ms = if show_desktop {
            if retreat_tracker.active {
                if ctrl.is_offscreen() { 80 } else { 16 }
            } else {
                match ctrl.last_state {
                    PetState::Sleep => 80,
                    PetState::Idle | PetState::Sit => 33,
                    _ => 16,
                }
            }
        } else if studio_visible {
            let hz = studio.desired_hz(now_ms);
            (1000.0 / hz).round().clamp(16.0, 90.0) as u64
        } else {
            80
        };
        thread::sleep(Duration::from_millis(target_ms));
    }

    let _ = dpy.set_cursor_hidden(false);
    for w in [dot_win, yarn_win, ov_win, st_win] {
        dpy.destroy_window(w);
    }
}
