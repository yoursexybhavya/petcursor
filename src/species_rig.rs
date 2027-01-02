use crate::math::{clamp, mix, project, qbez, Vec3, COS_E, DEG, SIN_E};
use crate::pose::{AnimalKind, CoatColors, Pose, SpeciesId};
use crate::rig::{
    link_chain, push_decal, push_ellipsoid, push_oriented, AnimalDims, GpuDecalSeg,
    GpuEllipsoid, GpuFrame, RootFrame, SolvedRig, FLAG_ACCENT_MASK, FLAG_MARK_COLOR,
    FLAG_NOSE_PART, FLAG_TONGUE_COLOR, MAX_DECALS, MAX_ELLIPSOIDS, PART_BODY, PART_EAR_L,
    PART_EAR_R, PART_EXTRA, PART_LEG_BL, PART_LEG_BR, PART_LEG_FL, PART_LEG_FR, PART_PROP_A,
    PART_PROP_B, PART_SKULL, PART_TAIL,
};

#[inline]
fn push_iso(
    ell: &mut [GpuEllipsoid; MAX_ELLIPSOIDS],
    count: &mut usize,
    part: u32,
    rim: u32,
    p_cov: &[f32; 6],
    pos: Vec3,
    r: f32,
    fl: Option<f32>,
) {
    let r2 = r * r;
    push_ellipsoid(
        ell,
        count,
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
}

#[inline]
fn push_eye_decal(
    decals: &mut [GpuDecalSeg; MAX_DECALS],
    decal_count: &mut usize,
    center: Vec3,
    sclera_r: f32,
    pupil_r: f32,
    open: f32,
    mask: u32,
    sclera_col: [f32; 4],
    pupil_col: [f32; 4],
) {
    let qc = project(center);
    if open < 0.32 {
        let half = sclera_r * 0.85;
        push_decal(
            decals,
            decal_count,
            [qc.x - half, qc.y + 0.5],
            [qc.x + half, qc.y + 0.5],
            0.9,
            0.9,
            qc.depth + 8.0,
            mask | (32 << 12),
            pupil_col,
        );
        return;
    }
    if sclera_r > 0.4 {
        push_decal(
            decals,
            decal_count,
            [qc.x, qc.y],
            [qc.x, qc.y],
            sclera_r,
            sclera_r,
            qc.depth + 7.5,
            mask | (32 << 12),
            sclera_col,
        );
    }
    push_decal(
        decals,
        decal_count,
        [qc.x, qc.y],
        [qc.x, qc.y],
        pupil_r,
        pupil_r,
        qc.depth + 8.5,
        mask | (32 << 12),
        pupil_col,
    );
    let gx = qc.x - pupil_r * 0.34;
    let gy = qc.y - pupil_r * 0.34;
    let gr = (pupil_r * 0.32).max(0.9);
    push_decal(
        decals,
        decal_count,
        [gx, gy],
        [gx, gy],
        gr,
        gr,
        qc.depth + 9.5,
        mask | (32 << 12),
        [1.0, 1.0, 1.0, 1.0],
    );
}

#[inline]
pub(crate) fn species_uses_custom_body(kind: AnimalKind) -> bool {
    matches!(
        kind,
        AnimalKind::Penguin
            | AnimalKind::Duck
            | AnimalKind::Frog
            | AnimalKind::Axolotl
            | AnimalKind::Spider
            | AnimalKind::Crab
            | AnimalKind::HermitCrab
    )
}

#[inline]
pub(crate) fn species_suppresses_quad_skull_face(species: SpeciesId) -> bool {
    matches!(
        species.animal(),
        AnimalKind::Frog | AnimalKind::Spider | AnimalKind::Crab | AnimalKind::HermitCrab
    )
}

#[inline]
pub(crate) fn apply_species_dims(species: SpeciesId, base: AnimalDims) -> AnimalDims {
    match species {
        SpeciesId::MaineCoon => AnimalDims {
            head_scale: 1.04,
            skull: [25.8, 20.6, 21.0],
            ear_melt: 2.2,
            tail_r0: 6.2,
            tail_r1: 5.0,
            tail_len: 44.0,
            body_chest: [14.8, 16.8],
            ..base
        },
        SpeciesId::Siamese => AnimalDims {
            head_scale: 0.94,
            skull: [22.0, 20.5, 20.5],
            body_pelvis: [12.5, 16.0],
            body_mid: [12.0, 15.5],
            tail_r0: 4.0,
            tail_r1: 2.2,
            ..base
        },
        SpeciesId::Persian => AnimalDims {
            head_scale: 1.06,
            skull: [27.2, 21.8, 21.0],
            body_pelvis: [15.5, 19.0],
            body_mid: [15.0, 19.0],
            body_chest: [15.5, 17.5],
            tail_r0: 6.5,
            tail_r1: 5.4,
            ..base
        },
        SpeciesId::Sphynx => AnimalDims {
            head_scale: 0.93,
            skull: [22.0, 20.8, 20.8],
            body_pelvis: [12.2, 15.5],
            body_mid: [11.2, 14.8],
            body_chest: [11.8, 13.8],
            tail_r0: 3.4,
            tail_r1: 1.6,
            ..base
        },
        SpeciesId::Bengal => AnimalDims {
            skull: [23.8, 20.4, 20.2],
            eye_r: 5.0,
            ..base
        },
        SpeciesId::Ragdoll => AnimalDims {
            head_scale: 1.06,
            skull: [26.8, 21.6, 20.8],
            tail_r0: 6.2,
            tail_r1: 4.8,
            tail_len: 42.0,
            eye_r: 5.8,
            ..base
        },
        SpeciesId::Munchkin => AnimalDims {
            head_scale: 0.96,
            skull: [25.6, 20.6, 20.5],
            thigh: 6.2,
            shin: 5.6,
            upper: 6.6,
            fore: 6.6,
            tail_len: 36.0,
            body_pelvis: [15.4, 18.8],
            body_mid: [15.2, 18.8],
            eye_r: 5.9,
            ..base
        },
        SpeciesId::ScottishFold => AnimalDims {
            head_scale: 1.07,
            ear_melt: 2.6,
            skull: [25.8, 21.4, 20.4],
            eye_r: 5.9,
            ..base
        },
        SpeciesId::BritishShorthair => AnimalDims {
            head_scale: 1.08,
            skull: [26.6, 22.0, 21.0],
            body_pelvis: [15.8, 19.6],
            body_mid: [15.4, 19.6],
            body_chest: [15.4, 17.6],
            tail_r0: 6.0,
            tail_r1: 4.6,
            ..base
        },
        SpeciesId::JapaneseBobtail => AnimalDims {
            tail_n: 6,
            tail_len: 10.5,
            tail_r0: 4.8,
            tail_r1: 5.8,
            ..base
        },
        SpeciesId::Spitz => AnimalDims {
            head_scale: 0.94,
            skull: [24.2, 20.8, 20.4],
            body_pelvis: [15.6, 19.2],
            body_chest: [16.8, 18.4],
            tail_len: 35.0,
            tail_r0: 7.0,
            tail_r1: 6.4,
            eye_r: 4.5,
            ..base
        },
        SpeciesId::BorderCollie => AnimalDims {
            head_scale: 0.90,
            skull: [24.6, 21.2, 20.8],
            tail_len: 38.0,
            tail_r0: 5.8,
            tail_r1: 4.2,
            eye_r: 5.2,
            ..base
        },
        SpeciesId::JackRussell => AnimalDims {
            head_scale: 0.92,
            skull: [24.2, 20.8, 20.4],
            tail_len: 23.0,
            tail_r0: 4.5,
            tail_r1: 3.1,
            eye_r: 4.9,
            ..base
        },
        SpeciesId::GoldenRetriever => AnimalDims {
            head_scale: 0.98,
            skull: [26.4, 22.0, 21.4],
            body_chest: [16.5, 18.2],
            tail_len: 40.0,
            tail_r0: 6.2,
            tail_r1: 4.6,
            ..base
        },
        SpeciesId::Tiger => AnimalDims {
            head_scale: 1.08,
            skull: [26.2, 22.2, 21.0],
            body_pelvis: [16.0, 19.5],
            body_mid: [15.5, 19.2],
            body_chest: [16.2, 18.0],
            tail_r0: 5.6,
            tail_r1: 3.8,
            ..base
        },
        SpeciesId::Lion => AnimalDims {
            head_scale: 1.02,
            skull: [24.2, 21.2, 20.5],
            body_pelvis: [15.5, 19.0],
            body_mid: [15.0, 19.0],
            body_chest: [16.2, 18.0],
            tail_r0: 4.4,
            tail_r1: 3.2,
            ..base
        },
        SpeciesId::Wolf => AnimalDims {
            head_scale: 0.90,
            skull: [24.4, 21.0, 21.2],
            tail_len: 38.0,
            tail_r0: 6.4,
            tail_r1: 4.8,
            eye_r: 5.0,
            ..base
        },
        SpeciesId::Fox => AnimalDims {
            head_scale: 0.90,
            skull: [24.0, 20.2, 20.5],
            tail_len: 42.0,
            tail_r0: 7.4,
            tail_r1: 6.2,
            eye_r: 4.8,
            ..base
        },
        SpeciesId::RedPanda => AnimalDims {
            head_scale: 1.02,
            skull: [25.0, 20.8, 20.0],
            body_pelvis: [16.0, 19.5],
            body_mid: [15.5, 19.5],
            tail_len: 44.0,
            tail_r0: 7.4,
            tail_r1: 6.4,
            eye_az: 0.44,
            eye_el: 0.16,
            eye_r: 4.8,
            ..base
        },
        SpeciesId::Panda => AnimalDims {
            head_scale: 1.06,
            skull: [26.8, 22.8, 21.2],
            body_pelvis: [18.2, 21.5],
            body_mid: [18.0, 21.0],
            body_chest: [17.8, 19.5],
            body_front: [8.4, 6.8],
            body_back0: [9.8, 12.8],
            paw_r: 6.0,
            tail_n: 6,
            tail_len: 9.0,
            tail_r0: 5.4,
            tail_r1: 4.8,
            eye_az: 0.42,
            eye_el: 0.16,
            eye_r: 4.6,
            ..base
        },
        SpeciesId::Capybara => AnimalDims {
            head_scale: 0.98,
            head_pull: 0.85,
            skull: [22.0, 19.5, 23.0],
            body_pelvis: [18.5, 21.5],
            body_mid: [18.8, 21.5],
            body_chest: [17.5, 19.2],
            body_neck: [15.5, 16.8],
            tail_n: 4,
            tail_len: 4.0,
            tail_r0: 2.8,
            tail_r1: 2.0,
            eye_az: 0.56,
            eye_el: 0.24,
            eye_r: 4.2,
            ..base
        },
        SpeciesId::GreyMouse => AnimalDims {
            head_scale: 0.88,
            skull: [20.5, 17.5, 21.5],
            thigh: 8.5,
            shin: 8.0,
            upper: 9.5,
            fore: 9.5,
            tail_n: 12,
            tail_len: 36.0,
            tail_r0: 2.4,
            tail_r1: 1.0,
            eye_az: 0.46,
            eye_el: 0.16,
            eye_r: 4.8,
            body_pelvis: [16.5, 17.5],
            body_mid: [15.8, 16.5],
            body_chest: [13.5, 14.5],
            body_neck: [11.5, 12.8],
            body_front: [5.0, 4.2],
            body_back0: [6.8, 8.2],
            body_back1: [5.4, 6.4],
            paw_r: 3.6,
            foot_r: [3.4, 5.2, 3.8],
            ..base
        },
        SpeciesId::Penguin => AnimalDims {
            head_scale: 1.04,
            skull: [22.0, 21.0, 20.5],
            eye_az: 0.44,
            eye_el: 0.14,
            eye_r: 4.4,
            spin_el: 0.85,
            spin_r: 6.0,
            ..base
        },
        SpeciesId::Duck => AnimalDims {
            head_scale: 1.06,
            skull: [22.5, 20.5, 21.0],
            eye_az: 0.46,
            eye_el: 0.16,
            eye_r: 4.5,
            spin_el: 0.85,
            spin_r: 6.0,
            ..base
        },
        SpeciesId::Axolotl => AnimalDims {
            head_scale: 1.08,
            skull: [25.5, 16.0, 19.5],
            eye_az: 0.46,
            eye_el: 0.18,
            eye_r: 3.9,
            spin_el: 0.85,
            spin_r: 5.5,
            ..base
        },
        _ => base,
    }
}

#[inline]
fn head_pt(head: Vec3, hx: Vec3, hy: Vec3, hz: Vec3, lx: f32, ly: f32, lz: f32) -> Vec3 {
    head.add_scaled(hx, lx).add_scaled(hy, ly).add_scaled(hz, lz)
}

#[inline]
fn head_axes_from_pose(q: &Pose, rf: &RootFrame, hs: f32) -> [Vec3; 3] {
    let hw = &q.head;
    let (cy, sy) = (hw.yaw.cos(), hw.yaw.sin());
    let (cp, sp) = (hw.pitch.cos(), hw.pitch.sin());
    let (cr, sr) = (hw.roll.cos(), hw.roll.sin());
    let rot = |lx: f32, ly: f32, lz: f32| {
        let x1 = lx * cr - ly * sr;
        let y1 = lx * sr + ly * cr;
        let y2 = y1 * cp - lz * sp;
        let z2 = y1 * sp + lz * cp;
        Vec3::new(x1 * cy + z2 * sy, y2, -x1 * sy + z2 * cy)
    };
    [rf.vec(rot(hs, 0.0, 0.0)), rf.vec(rot(0.0, hs, 0.0)), rf.vec(rot(0.0, 0.0, hs))]
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pack_special_body(
    frame: &mut GpuFrame,
    count: &mut usize,
    decal_count: &mut usize,
    species: SpeciesId,
    q: &Pose,
    dims: &AnimalDims,
    cols: &CoatColors,
    rf: &RootFrame,
    p_cov: &[f32; 6],
    head_pos_out: &mut Vec3,
    head_axes_out: &mut [Vec3; 3],
    ear_l_out: &mut Vec3,
    ear_r_out: &mut Vec3,
    pelvis_out: &mut Vec3,
    chest_out: &mut Vec3,
    nose_out: &mut Vec3,
) -> bool {
    let kind = species.animal();
    if !species_uses_custom_body(kind) {
        return false;
    }

    let fy = Some(q.root.y);
    let pel = rf.pt(Vec3::new(q.pelvis.x, q.pelvis.y, q.pelvis.z));
    let che = rf.pt(Vec3::new(q.chest.x, q.chest.y, q.chest.z));
    let head = rf.pt(Vec3::new(q.head.x, q.head.y, q.head.z));
    let [hx, hy, hz] = head_axes_from_pose(q, rf, dims.head_scale);
    let ax_x = rf.vec(Vec3::new(1.0, 0.0, 0.0));
    let ax_y = rf.vec(Vec3::new(0.0, 1.0, 0.0));
    let ax_z = rf.vec(Vec3::new(0.0, 0.0, 1.0));
    let cam_f = Vec3::new(0.0, SIN_E, COS_E);

    *head_pos_out = head;
    *head_axes_out = [hx, hy, hz];
    *pelvis_out = pel;
    *chest_out = che;
    *ear_l_out = head_pt(head, hx, hy, hz, 14.0, 14.0, 0.0);
    *ear_r_out = head_pt(head, hx, hy, hz, -14.0, 14.0, 0.0);
    *nose_out = head_pt(head, hx, hy, hz, 0.0, -2.0, dims.skull[2]);

    match kind {
        AnimalKind::Penguin => {
            // Upright dark dorsal body + white belly oval + white cheek face mask + orange beak + flippers + orange webbed feet
            let bs = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel.lerp(che, 0.15), ax_x, ax_y, ax_z, 20.5, 18.8, 17.0, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel.lerp(che, 0.72), ax_x, ax_y, ax_z, 18.5, 20.5, 15.5, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che.lerp(head, 0.75), ax_x, ax_y, ax_z, 16.0, 16.5, 14.2, None);
            link_chain(&mut frame.ellipsoids, bs, *count, 0);

            push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 2, head, hx, hy, hz, dims.skull[0], dims.skull[1], dims.skull[2], None);
            // Crisp white face heart framing both eyes & beak
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, head_pt(head, hx, hy, hz, side * 7.8, -1.5, 11.2), hx, hy, hz, 10.0, 11.0, 10.8, None);
            }

            // White belly oval
            let bel = pel.lerp(che, 0.38).add_scaled(ax_z, 7.2);
            let wb = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, bel.add_scaled(ax_y, -3.8), ax_x, ax_y, ax_z, 15.8, 15.0, 11.5, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, bel.add_scaled(ax_y, 12.2), ax_x, ax_y, ax_z, 13.0, 12.2, 10.8, None);
            link_chain(&mut frame.ellipsoids, wb, *count, 0);

            // Cute golden-orange pointed beak
            let open_y = q.mouth_open * 3.5;
            let bks = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_MARK_COLOR, 0, head_pt(head, hx, hy, hz, 0.0, -3.0, 20.5), hx, hy, hz, 6.8, 3.8, 5.5, None);
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_MARK_COLOR, 0, head_pt(head, hx, hy, hz, 0.0, -4.2 - open_y, 27.5), hx, hy, hz, 3.5, 2.2, 3.8, None);
            link_chain(&mut frame.ellipsoids, bks, *count, 0);

            // Flippers angling outward on walk/flap
            let flap = clamp(q.ear_l.splay, 0.0, 1.3);
            for (side, part) in [(1.0f32, PART_LEG_FL), (-1.0, PART_LEG_FR)] {
                let fs = *count;
                let sh = che.add_scaled(ax_x, side * 16.5).add_scaled(ax_y, 4.0);
                let mid = sh.add_scaled(ax_x, side * (5.2 + 9.5 * flap)).add_scaled(ax_y, -7.5 + 5.5 * flap);
                let tip = sh.add_scaled(ax_x, side * (7.0 + 17.5 * flap)).add_scaled(ax_y, -17.5 + 12.0 * flap);
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, sh, 5.4, None);
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, mid, 4.8, None);
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, tip, 2.8, None);
                link_chain(&mut frame.ellipsoids, fs, *count, 1);

                // Webbed orange feet on ground
                let lp = if side > 0.0 { q.leg_fl } else { q.leg_fr };
                let ft = rf.pt(Vec3::new(side * 9.5, lp.y + 2.5, 8.0 + lp.z));
                push_oriented(&mut frame.ellipsoids, count, PART_PROP_B | FLAG_MARK_COLOR, 1, ft, ax_x, ax_y, ax_z, 6.4, 2.8, 8.8, fy);
            }
            // Tail stub
            let tp = pel.add_scaled(ax_z, -16.0).add_scaled(ax_y, -2.0);
            push_oriented(&mut frame.ellipsoids, count, PART_TAIL, 1, tp, ax_x, ax_y, ax_z, 6.4, 5.2, 8.2, fy);
            *nose_out = head_pt(head, hx, hy, hz, 0.0, -4.2, 28.0);
        }

        AnimalKind::Duck => {
            // Plump sunny yellow rounded duckling body + cute curved tail + wide flat orange bill + wings + webbed feet
            let bs = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel, ax_x, ax_y, ax_z, 20.5, 16.2, 20.5, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel.lerp(che, 0.55), ax_x, ax_y, ax_z, 19.5, 17.0, 18.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che, ax_x, ax_y, ax_z, 17.5, 16.5, 17.0, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che.lerp(head, 0.68), ax_x, ax_y, ax_z, 15.8, 15.2, 15.8, None);
            link_chain(&mut frame.ellipsoids, bs, *count, 0);

            // Cute upturned tail feathers
            let ts = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_TAIL, 1, pel.add_scaled(ax_z, -18.5).add_scaled(ax_y, 3.5), ax_x, ax_y, ax_z, 9.4, 7.2, 8.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_TAIL, 1, pel.add_scaled(ax_z, -24.5).add_scaled(ax_y, 9.5), ax_x, ax_y, ax_z, 5.0, 5.4, 6.0, None);
            link_chain(&mut frame.ellipsoids, ts, *count, 1);

            push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 2, head, hx, hy, hz, dims.skull[0], dims.skull[1], dims.skull[2], None);

            // Flat rounded orange duck bill (+ articulated bottom bill during QUACK)
            let b_open = q.mouth_open * 4.2;
            let bills = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, head_pt(head, hx, hy, hz, 0.0, -3.5, 19.5), hx, hy, hz, 10.4, 4.0, 9.2, None);
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, head_pt(head, hx, hy, hz, 0.0, -4.0, 27.5), hx, hy, hz, 9.2, 2.9, 6.8, None);
            link_chain(&mut frame.ellipsoids, bills, *count, 0);
            if b_open > 0.2 {
                push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, head_pt(head, hx, hy, hz, 0.0, -6.8 - b_open, 25.5), hx, hy, hz, 7.8, 2.4, 6.4, None);
            }

            // Soft feathered side wings + orange webbed feet
            let flap = clamp(q.ear_l.splay, 0.0, 1.3);
            for (side, part) in [(1.0f32, PART_PROP_B), (-1.0, PART_LEG_BL)] {
                let ws = *count;
                let w0 = pel.lerp(che, 0.5).add_scaled(ax_x, side * 16.5).add_scaled(ax_y, 2.5);
                let w1 = w0.add_scaled(ax_x, side * (4.5 + 12.5 * flap)).add_scaled(ax_y, -3.0 + 9.5 * flap).add_scaled(ax_z, -6.2);
                push_oriented(&mut frame.ellipsoids, count, part, 1, w0, ax_x, ax_y, ax_z, 6.2, 8.4, 10.5, None);
                push_oriented(&mut frame.ellipsoids, count, part, 1, w1, ax_x, ax_y, ax_z, 4.2, 5.0, 7.6, None);
                link_chain(&mut frame.ellipsoids, ws, *count, 1);

                let lp = if side > 0.0 { q.leg_fl } else { q.leg_fr };
                let ft = rf.pt(Vec3::new(side * 9.8, lp.y + 2.5, 4.2 + lp.z));
                push_oriented(&mut frame.ellipsoids, count, PART_LEG_FL | FLAG_ACCENT_MASK, 1, ft, ax_x, ax_y, ax_z, 6.5, 2.8, 9.2, fy);
            }
            *nose_out = head_pt(head, hx, hy, hz, 0.0, -3.5, 30.0);
        }

        AnimalKind::Frog => {
            // Compact springy green frog with lime belly, raised top eye domes, wide smile & bent hind legs
            let bs = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel, ax_x, ax_y, ax_z, 20.5, 13.8, 18.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che, ax_x, ax_y, ax_z, 21.5, 15.0, 17.5, fy);
            link_chain(&mut frame.ellipsoids, bs, *count, 0);
            // Lime belly glow
            push_oriented(&mut frame.ellipsoids, count, PART_BODY | FLAG_ACCENT_MASK, 0, pel.lerp(che, 0.6).add_scaled(ax_y, -5.8).add_scaled(ax_z, 5.8), ax_x, ax_y, ax_z, 18.0, 9.4, 17.0, fy);

            // Wide frog head + vocal throat sac pulse
            let sac = q.cheek * 4.0;
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 2, head, hx, hy, hz, 27.0, 15.8 + sac * 0.4, 20.5, None);
            if sac > 0.25 {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, head_pt(head, hx, hy, hz, 0.0, -9.0, 15.0), hx, hy, hz, 14.0 + sac, 6.5 + sac, 11.5 + sac, None);
            }

            // Raised eye domes (PART_PROP_A) + glossy frog eyes + smile
            for &side in &[1.0f32, -1.0] {
                let dome = head_pt(head, hx, hy, hz, side * 14.5, 14.5, 6.4);
                push_oriented(&mut frame.ellipsoids, count, PART_PROP_A, 2, dome, hx, hy, hz, 9.0, 9.2, 8.8, None);
                let eye_pos = dome.add_scaled(hx, side * 1.6).add_scaled(hy, 1.0).add_scaled(hz, 6.8);
                push_eye_decal(&mut frame.decals, decal_count, eye_pos, 6.2, 3.8, q.eyes.open, 1 << PART_PROP_A, cols.mark, cols.pupil);
            }
            // Wide happy dark curved smile line along front snout
            let smile_pts: Vec<_> = (-2..=2)
                .map(|i| {
                    let u = i as f32 * 0.5;
                    let sx = u * 9.8;
                    let sy = -2.4 + (u * u) * 2.2;
                    let sz = 19.2 - (u * u) * 2.5;
                    project(head_pt(head, hx, hy, hz, sx, sy, sz))
                })
                .collect();
            for w in smile_pts.windows(2) {
                push_decal(&mut frame.decals, decal_count, [w[0].x, w[0].y], [w[1].x, w[1].y], 1.1, 1.1, w[0].depth.max(w[1].depth) + 8.0, (1 << PART_SKULL) | (32 << 12), cols.pupil);
            }

            // Splayed front arms & muscular Z-hinge hind legs with live jump-extension IK
            for &(side, front) in &[(1.0f32, true), (-1.0, true), (1.0, false), (-1.0, false)] {
                let ls = *count;
                if front {
                    let part = if side > 0.0 { PART_LEG_FL } else { PART_LEG_FR };
                    let lp = if side > 0.0 { q.leg_fl } else { q.leg_fr };
                    let sh = che.add_scaled(ax_x, side * 16.5).add_scaled(ax_y, -1.2);
                    let ft = rf.pt(Vec3::new(lp.x.abs() * side + side * 1.5, 2.5 + lp.y * 0.65, lp.z));
                    let elb = sh.lerp(ft, 0.52).add_scaled(ax_x, side * 3.0).add_scaled(ax_y, lp.y * 0.15);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, sh, 4.9, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, elb, 4.2, None);
                    push_oriented(&mut frame.ellipsoids, count, part, 1, ft, ax_x, ax_y, ax_z, 5.6, 2.4, 5.6, fy);
                    link_chain(&mut frame.ellipsoids, ls, *count, 1);
                } else {
                    let part = if side > 0.0 { PART_LEG_BL } else { PART_LEG_BR };
                    let lp = if side > 0.0 { q.leg_bl } else { q.leg_br };
                    let ext = clamp((-lp.z - 9.0) / 13.0, 0.0, 1.0);
                    let hp_p = pel.add_scaled(ax_x, side * 15.0).add_scaled(ax_y, -1.0);
                    let kn_p = rf.pt(Vec3::new(
                        side * mix(25.0, 14.5, ext),
                        13.5 + lp.y * 0.55 - 4.0 * ext,
                        mix(-4.0, -14.0, ext) + (lp.z + 9.0) * 0.35,
                    ));
                    let ft_p = rf.pt(Vec3::new(
                        side * mix(17.5, 11.5, ext),
                        2.5 + lp.y * 0.85,
                        lp.z,
                    ));
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, hp_p, 7.2, fy);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, kn_p, 5.9, fy);
                    push_oriented(&mut frame.ellipsoids, count, part, 1, ft_p, ax_x, ax_y, ax_z, 6.8, 2.8, mix(9.0, 10.5, ext), fy);
                    link_chain(&mut frame.ellipsoids, ls, *count, 1);
                }
            }
        }

        AnimalKind::Axolotl => {
            // Sleek pastel pink amphibious body + broad flat skull + 6 feathery magenta gill fronds + vertical tail fin + 4 stub legs
            let bs = *count;
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel, ax_x, ax_y, ax_z, 15.8, 12.2, 16.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel.lerp(che, 0.5), ax_x, ax_y, ax_z, 16.6, 13.0, 16.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che, ax_x, ax_y, ax_z, 15.8, 12.8, 15.8, fy);
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, che.lerp(head, 0.72), ax_x, ax_y, ax_z, 14.2, 11.6, 14.0, None);
            link_chain(&mut frame.ellipsoids, bs, *count, 0);

            push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 2, head, hx, hy, hz, dims.skull[0], dims.skull[1], dims.skull[2], None);
            // Tiny pink smile line
            let sm_pts: Vec<_> = (-2..=2).map(|i| {
                let u = i as f32 * 0.5;
                project(head_pt(head, hx, hy, hz, u * 7.5, -2.5 + u * u * 1.6, dims.skull[2] * 0.96 - u * u))
            }).collect();
            for w in sm_pts.windows(2) {
                push_decal(&mut frame.decals, decal_count, [w[0].x, w[0].y], [w[1].x, w[1].y], 0.95, 0.95, w[0].depth.max(w[1].depth) + 6.0, (1 << PART_SKULL) | (24 << 12), cols.accent);
            }

            // 3 feathery gill stalks per side protruding outwards & slightly back
            let gill_sway = q.ear_l.splay;
            for &side in &[1.0f32, -1.0] {
                for (gi, &(ang_y, len)) in [(0.52f32, 22.0f32), (0.08, 25.0), (-0.36, 21.0)].iter().enumerate() {
                    let gs = *count;
                    let base_g = head_pt(head, hx, hy, hz, side * 21.0, 2.0 + (1.0 - gi as f32) * 3.2, -4.5 - gi as f32 * 2.5);
                    let ang = ang_y + gill_sway * 0.35;
                    let dir = hx.scale(side * 0.86 * ang.cos()).add_scaled(hy, ang.sin() + 0.25).add_scaled(hz, -0.35).nrm(hx);
                    let mid_g = base_g.add_scaled(dir, len * 0.55);
                    let tip_g = base_g.add_scaled(dir, len);
                    push_iso(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 3, p_cov, base_g, 3.4, None);
                    push_iso(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 3, p_cov, mid_g, 4.0, None);
                    push_iso(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 3, p_cov, tip_g, 2.7, None);
                    link_chain(&mut frame.ellipsoids, gs, *count, 3);
                }
            }
            *ear_l_out = head_pt(head, hx, hy, hz, 38.0, 14.0, -6.0);
            *ear_r_out = head_pt(head, hx, hy, hz, -38.0, 14.0, -6.0);

            // Sinusoidal swimming tail + dorsal magenta tail fin crest
            let ts = *count;
            let mut tail_pts = [Vec3::default(); 9];
            for i in 0..9 {
                let u = i as f32 / 8.0;
                let ph = q.tail.phase - u * 3.8;
                let sw = q.tail.wave * 12.5 * u * ph.sin();
                let pt = pel.add_scaled(ax_z, -14.0 - u * 44.0).add_scaled(ax_x, sw).add_scaled(ax_y, 2.2 * (1.0 - u));
                tail_pts[i] = pt;
                push_iso(&mut frame.ellipsoids, count, PART_TAIL, 1, p_cov, pt, mix(8.4, 2.4, u), fy);
            }
            link_chain(&mut frame.ellipsoids, ts, *count, 1);
            // Vertical fin ridge running along upper tail spine
            let fs = *count;
            for i in 1..9 {
                let u = i as f32 / 8.0;
                let fin_h = 6.5 + 3.5 * (std::f32::consts::PI * u).sin();
                push_oriented(&mut frame.ellipsoids, count, PART_TAIL | FLAG_ACCENT_MASK, 1, tail_pts[i].add_scaled(ax_y, fin_h * 0.6), ax_x, ax_y, ax_z, 2.1, fin_h, 6.0, None);
            }
            link_chain(&mut frame.ellipsoids, fs, *count, 1);

            // 4 tiny stubby salamander legs
            for (idx, (side, front)) in [(1.0f32, true), (-1.0, true), (1.0, false), (-1.0, false)].into_iter().enumerate() {
                let lp = q.leg(idx);
                let root_l = (if front { che } else { pel }).add_scaled(ax_x, side * 12.5).add_scaled(ax_y, -2.0);
                let paw = rf.pt(Vec3::new(lp.x * 1.15, lp.y + 2.8, lp.z * 1.15));
                let ls = *count;
                push_iso(&mut frame.ellipsoids, count, PART_LEG_FL + idx as u32, 1, p_cov, root_l, 4.9, fy);
                push_iso(&mut frame.ellipsoids, count, PART_LEG_FL + idx as u32, 1, p_cov, root_l.lerp(paw, 0.55), 4.2, fy);
                push_iso(&mut frame.ellipsoids, count, PART_LEG_FL + idx as u32, 1, p_cov, paw, 4.4, fy);
                link_chain(&mut frame.ellipsoids, ls, *count, 1);
            }
        }

        AnimalKind::Spider => {
            // Smooth organic prosoma + round/teardrop abdomen + 8 5-segment curved arched legs (no protruding knee spheres!)
            let is_widow = species == SpeciesId::BlackWidowSpider;
            let is_tarantula = species == SpeciesId::Tarantula;
            let is_jumping = species == SpeciesId::JumpingSpider;

            // Abdomen
            let abs_r = if is_widow { [19.5, 18.8, 20.5] } else if is_tarantula { [20.5, 16.8, 21.2] } else { [17.4, 15.0, 17.8] };
            let abs_y = if is_widow { 9.5 } else { 6.5 };
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, pel.add_scaled(ax_y, abs_y).add_scaled(ax_z, -2.5), ax_x, ax_y, ax_z, abs_r[0], abs_r[1], abs_r[2], fy);

            // Cephalothorax / Carapace + soft bridge into abdomen
            let ceph_r = if is_jumping { [17.6, 14.5, 16.8] } else if is_tarantula { [16.8, 13.6, 16.2] } else { [12.0, 10.2, 12.0] };
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 2, che.add_scaled(ax_y, 1.5), hx, hy, hz, ceph_r[0], ceph_r[1], ceph_r[2], fy);
            push_iso(&mut frame.ellipsoids, count, PART_BODY, 0, p_cov, pel.lerp(che, 0.55).add_scaled(ax_y, 3.5), ceph_r[0] * 0.62, fy);

            // Black widow iconic crimson hourglass on dorsal abdomen
            if is_widow {
                let dtop = pel.add_scaled(ax_y, abs_r[1] + abs_y * 0.85).add_scaled(ax_z, -2.5);
                let top_p = project(dtop);
                let fwd_p = project(dtop.add_scaled(ax_z, 5.8));
                let aft_p = project(dtop.add_scaled(ax_z, -5.8));
                let hm = (1 << PART_BODY) | (24 << 12);
                push_decal(&mut frame.decals, decal_count, [top_p.x, top_p.y], [fwd_p.x, fwd_p.y], 1.2, 4.6, fwd_p.depth + 8.0, hm, cols.accent);
                push_decal(&mut frame.decals, decal_count, [top_p.x, top_p.y], [aft_p.x, aft_p.y], 1.2, 4.6, aft_p.depth + 8.0, hm, cols.accent);
            }

            // Expressive glossy obsidian spider eyes with crisp white rings + white catchlights + chelicerae
            let front_c = che.add_scaled(ax_y, 3.0).add_scaled(ax_z, ceph_r[2] * 0.92);
            let white_ring = [1.0, 1.0, 1.0, 1.0];
            if is_jumping {
                let fang_open = 1.1 * clamp(q.ear_l.splay, 0.0, 1.0);
                for &side in &[1.0f32, -1.0] {
                    push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, head_pt(che, hx, hy, hz, side * (2.6 + fang_open), -2.4, ceph_r[2] * 0.96), hx, hy, hz, 2.7, 4.9, 2.7, None);
                    let big_e = che.add_scaled(hx, side * 4.9).add_scaled(hy, 4.8).add_scaled(hz, ceph_r[2] * 0.98);
                    let small_e = che.add_scaled(hx, side * 11.4).add_scaled(hy, 4.4).add_scaled(hz, ceph_r[2] * 0.72);
                    push_eye_decal(&mut frame.decals, decal_count, big_e, 6.8, 5.4, q.eyes.open, 1 << PART_SKULL, white_ring, cols.pupil);
                    push_eye_decal(&mut frame.decals, decal_count, small_e, 3.1, 2.3, q.eyes.open, 1 << PART_SKULL, white_ring, cols.pupil);
                }
            } else {
                let r1 = if is_tarantula { 4.5 } else { 4.0 };
                let r2 = if is_tarantula { 2.5 } else { 2.1 };
                for &side in &[1.0f32, -1.0] {
                    let e1 = front_c.add_scaled(ax_x, side * 4.2).add_scaled(ax_y, 3.2);
                    let e2 = front_c.add_scaled(ax_x, side * 9.0).add_scaled(ax_y, 2.3).add_scaled(ax_z, -1.6);
                    push_eye_decal(&mut frame.decals, decal_count, e1, r1, r1 * 0.76, q.eyes.open, 1 << PART_SKULL, white_ring, cols.pupil);
                    push_eye_decal(&mut frame.decals, decal_count, e2, r2, r2 * 0.76, q.eyes.open, 1 << PART_SKULL, white_ring, cols.pupil);
                }
                for &side in &[1.0f32, -1.0] {
                    push_iso(&mut frame.ellipsoids, count, PART_PROP_A, 1, p_cov, front_c.add_scaled(ax_x, side * (if is_tarantula { 5.8 } else { 4.4 })).add_scaled(ax_y, -2.0), if is_tarantula { 2.8 } else { 1.9 }, fy);
                }
            }

            // 8 smoothly curved 5-segment arched spider legs (Pairs 0..3 per side) — zero floating joint beads
            let curl_k = clamp(q.ear_r.pitch, 0.0, 1.0);
            let leg_r = if is_tarantula { 3.5 } else if is_jumping { 2.7 } else { 1.9 };
            let span = if is_tarantula { 39.0 } else if is_widow { 42.0 } else { 35.0 };
            const PAIR_Z: [f32; 4] = [0.68, 0.24, -0.24, -0.72];
            for pair in 0..4usize {
                for &(side, s_sign) in &[(0usize, 1.0f32), (1usize, -1.0f32)] {
                    let part = match pair {
                        0 => if side == 0 { PART_LEG_FL } else { PART_LEG_FR },
                        1 => if side == 0 { PART_LEG_BL } else { PART_LEG_BR },
                        _ => PART_EXTRA,
                    };
                    let odd = (pair + side) % 2 == 1;
                    let ph = q.tail.phase + if odd { std::f32::consts::PI } else { 0.0 };
                    let swing = q.tail.wave * ph.sin();
                    let lift = (q.tail.wave * ph.cos()).max(0.0) * 6.8;

                    let ang_z = PAIR_Z[pair] + swing * 0.22;
                    let dir_x = ang_z.cos() * s_sign;
                    let dir_z = ang_z.sin();
                    let reach = mix(span, span * 0.56, curl_k);
                    let arch_h = if is_widow { 19.0 } else if is_tarantula { 14.5 } else { 13.5 };
                    let p0 = che.add_scaled(ax_x, s_sign * (ceph_r[0] * 0.58)).add_scaled(ax_z, (1.5 - pair as f32) * 3.4);
                    let p1 = p0.add_scaled(ax_x, dir_x * reach * 0.24).add_scaled(ax_z, dir_z * reach * 0.24).add_scaled(ax_y, arch_h * 0.58 + lift * 0.3);
                    let p2 = p0.add_scaled(ax_x, dir_x * reach * 0.52).add_scaled(ax_z, dir_z * reach * 0.52).add_scaled(ax_y, arch_h + lift * 0.55 - 6.0 * curl_k);
                    let p3 = p0.add_scaled(ax_x, dir_x * reach * 0.78).add_scaled(ax_z, dir_z * reach * 0.78).add_scaled(ax_y, arch_h * 0.45 + lift * 0.8 - 3.5 * curl_k);
                    let p4 = rf.pt(Vec3::new(
                        q.chest.x + dir_x * reach,
                        1.4 + lift + 2.2 * curl_k,
                        q.chest.z + dir_z * reach,
                    ));

                    let ls = *count;
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, p0, leg_r * 0.86, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, p1, leg_r * 0.94, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, p2, leg_r * 0.90, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, p3, leg_r * 0.72, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, p4, leg_r * 0.46, fy);
                    link_chain(&mut frame.ellipsoids, ls, *count, 1);

                    if is_tarantula {
                        let b1 = project(p1.lerp(p2, 0.15));
                        let b2 = project(p2.lerp(p3, 0.25));
                        push_decal(&mut frame.decals, decal_count, [b1.x, b1.y], [b2.x, b2.y], leg_r * 1.02, leg_r * 0.92, b1.depth.max(b2.depth) + 5.0, (1 << part) | (16 << 12), cols.accent);
                    } else if is_jumping {
                        let j1 = project(p2.lerp(p3, 0.15));
                        let j2 = project(p2.lerp(p3, 0.50));
                        push_decal(&mut frame.decals, decal_count, [j1.x, j1.y], [j2.x, j2.y], leg_r * 0.72, leg_r * 0.62, j1.depth.max(j2.depth) + 5.0, (1 << part) | (16 << 12), cols.mark);
                    }
                }
            }
            let _ = is_tarantula;
        }

        AnimalKind::Crab | AnimalKind::HermitCrab => {
            let is_hermit = kind == AnimalKind::HermitCrab;
            // Coral red rounded crab shell body
            let bs = *count;
            let body_c = che.add_scaled(ax_y, 1.5);
            if is_hermit {
                push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, body_c, ax_x, ax_y, ax_z, 15.8, 11.2, 13.5, fy);
                // Layered spiral gastropod seashell dome on hermit's back (PART_PROP_B | FLAG_ACCENT_MASK + spiral bands!)
                let sh_root = body_c.add_scaled(ax_y, 14.5).add_scaled(ax_z, -12.0);
                let ss = *count;
                let whorls = [
                    (0.0f32, 0.0f32, 0.0f32, 19.2f32, 17.0f32, 18.0f32, FLAG_ACCENT_MASK),
                    (7.5, 6.2, -5.8, 14.0, 12.6, 13.4, FLAG_MARK_COLOR),
                    (13.4, 9.2, -8.8, 9.8, 8.8, 9.2, FLAG_ACCENT_MASK),
                    (17.8, 11.0, -10.5, 6.0, 5.6, 5.8, FLAG_MARK_COLOR),
                    (20.8, 11.8, -11.4, 3.5, 3.2, 3.2, FLAG_ACCENT_MASK),
                ];
                for &(ox, oy, oz, rx, ry, rz, fbit) in &whorls {
                    let wp = sh_root.add_scaled(ax_x, ox).add_scaled(ax_y, oy).add_scaled(ax_z, oz);
                    push_oriented(&mut frame.ellipsoids, count, PART_PROP_B | fbit, 0, wp, ax_x, ax_y, ax_z, rx, ry, rz, None);
                }
                link_chain(&mut frame.ellipsoids, ss, *count, 0);
            } else {
                push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, body_c, ax_x, ax_y, ax_z, 25.5, 13.8, 18.5, fy);
                push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, body_c.add_scaled(ax_y, 4.5), ax_x, ax_y, ax_z, 21.0, 11.0, 15.8, fy);
            }
            link_chain(&mut frame.ellipsoids, bs, *count, 0);

            // Tiny happy mouth smile on front shell rim
            let mf = if is_hermit { 12.2 } else { 17.5 };
            let m_pts: Vec<_> = (-1..=1).map(|i| {
                project(body_c.add_scaled(ax_x, i as f32 * 4.4).add_scaled(ax_y, -2.2 + (i * i) as f32 * 1.2).add_scaled(ax_z, mf))
            }).collect();
            for w in m_pts.windows(2) {
                push_decal(&mut frame.decals, decal_count, [w[0].x, w[0].y], [w[1].x, w[1].y], 0.95, 0.95, w[0].depth.max(w[1].depth) + 8.0, (1 << PART_BODY) | (24 << 12), cols.pupil);
            }

            // 2 upright eye stalks + glossy white-ringed button eyes
            for &side in &[1.0f32, -1.0] {
                let es = *count;
                let e_base = body_c.add_scaled(ax_x, side * 7.6).add_scaled(ax_y, 9.8).add_scaled(ax_z, mf * 0.72);
                let e_top = e_base.add_scaled(ax_y, 9.5).add_scaled(ax_x, side * 1.5);
                push_iso(&mut frame.ellipsoids, count, PART_SKULL, 3, p_cov, e_base, 2.5, None);
                push_iso(&mut frame.ellipsoids, count, PART_SKULL, 3, p_cov, e_top, 4.2, None);
                link_chain(&mut frame.ellipsoids, es, *count, 3);
                push_eye_decal(&mut frame.decals, decal_count, e_top.add_scaled(ax_z, 3.2), 3.7, 2.2, q.eyes.open, 1 << PART_SKULL, [1.0, 1.0, 1.0, 1.0], cols.pupil);
            }

            // 2 chunky front pincer claws (proudly raised & opening/closing with q.ear_l.splay)
            let claw_open = 0.55 + 0.75 * clamp(q.ear_l.splay, 0.0, 1.1);
            for (side_i, &side) in [1.0f32, -1.0].iter().enumerate() {
                let part = if side_i == 0 { PART_LEG_FL } else { PART_LEG_FR };
                let sh = body_c.add_scaled(ax_x, side * (if is_hermit { 14.0 } else { 21.0 })).add_scaled(ax_z, 7.0);
                let elb = sh.add_scaled(ax_x, side * 9.0).add_scaled(ax_y, 5.5 + 3.5 * claw_open).add_scaled(ax_z, 9.0);
                let claw_base = elb.add_scaled(ax_x, -side * 2.5).add_scaled(ax_y, 7.5 + 4.0 * claw_open).add_scaled(ax_z, 7.0);
                let ls = *count;
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, sh, 4.0, None);
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, elb, 4.8, None);
                push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, claw_base, 7.4, None);
                link_chain(&mut frame.ellipsoids, ls, *count, 1);
                // Two pincer blades
                push_iso(&mut frame.ellipsoids, count, PART_PROP_A, 1, p_cov, claw_base.add_scaled(ax_x, -side * 4.2).add_scaled(ax_y, 4.2 + 3.2 * claw_open).add_scaled(ax_z, 4.2), 3.7, None);
                push_iso(&mut frame.ellipsoids, count, PART_PROP_A, 1, p_cov, claw_base.add_scaled(ax_x, -side * 4.2).add_scaled(ax_y, -1.8 - 2.4 * claw_open).add_scaled(ax_z, 5.2), 3.3, None);
            }

            // 6 side walking legs (3 per side)
            for leg_k in 0..3usize {
                for &(side_i, side) in &[(0usize, 1.0f32), (1usize, -1.0f32)] {
                    let part = if leg_k == 0 {
                        if side_i == 0 { PART_LEG_BL } else { PART_LEG_BR }
                    } else {
                        PART_EXTRA
                    };
                    let odd = (leg_k + side_i) % 2 == 1;
                    let ph = q.tail.phase + if odd { std::f32::consts::PI } else { 0.0 };
                    let swing = q.tail.wave * ph.sin();
                    let lift = (q.tail.wave * ph.cos()).max(0.0) * 5.8;
                    let z_off = (0.6 - leg_k as f32) * 10.0 + swing * 3.0;
                    let root_l = body_c.add_scaled(ax_x, side * (if is_hermit { 12.5 } else { 20.5 })).add_scaled(ax_y, -3.5).add_scaled(ax_z, z_off);
                    let knee = root_l.add_scaled(ax_x, side * 10.5).add_scaled(ax_y, 5.5 + lift * 0.45);
                    let foot = rf.pt(Vec3::new(side * (if is_hermit { 26.0 } else { 34.0 }), 2.2 + lift, q.chest.z + z_off));
                    let ls = *count;
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, root_l, 3.2, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, knee, 2.9, None);
                    push_iso(&mut frame.ellipsoids, count, part, 1, p_cov, foot, 2.4, fy);
                    link_chain(&mut frame.ellipsoids, ls, *count, 1);
                }
            }
        }
        _ => return false,
    }

    let _ = cam_f;
    true
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn decorate_quadruped_species(
    frame: &mut GpuFrame,
    count: &mut usize,
    decal_count: &mut usize,
    species: SpeciesId,
    q: &Pose,
    dims: &AnimalDims,
    solved: &SolvedRig,
    cols: &CoatColors,
    rf: &RootFrame,
    _p_cov: &[f32; 6],
) {
    let [hx, hy, hz] = solved.head_axes;
    let hp = |lx: f32, ly: f32, lz: f32| head_pt(solved.head, hx, hy, hz, lx, ly, lz);
    let cam_f = Vec3::new(0.0, SIN_E, COS_E);
    let decals = &mut frame.decals;
    let head_mask = 1u32 << PART_SKULL;
    let body_mask = 1u32 << PART_BODY;
    let tail_mask = 1u32 << PART_TAIL;
    let fy = Some(q.root.y);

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
    let push_front_dot = |decals: &mut [GpuDecalSeg; MAX_DECALS], dc: &mut usize, az: f32, el: f32, r: f32, col: [f32; 4]| {
        let (wp, wn) = sk_pt(az, el);
        if wn.dot(cam_f) > -0.05 {
            let p = project(wp);
            push_decal(decals, dc, [p.x, p.y], [p.x, p.y], r, r, p.depth + 4.0, head_mask | (14 << 12), col);
        }
    };
    let push_front_stroke = |decals: &mut [GpuDecalSeg; MAX_DECALS], dc: &mut usize, az0: f32, el0: f32, az1: f32, el1: f32, hw: f32, col: [f32; 4]| {
        let mut prev: Option<(crate::math::Projected, f32)> = None;
        for k in 0..=4 {
            let u = k as f32 / 4.0;
            let (wp, wn) = sk_pt(mix(az0, az1, u), mix(el0, el1, u));
            if wn.dot(cam_f) < -0.1 {
                prev = None;
                continue;
            }
            let w = hw * (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.1).powf(0.5);
            let qp = project(wp);
            if let Some((pq, pr)) = prev {
                push_decal(decals, dc, [pq.x, pq.y], [qp.x, qp.y], pr, w, 0.5 * (pq.depth + qp.depth) + 3.0, head_mask | (14 << 12), col);
            }
            prev = Some((qp, w));
        }
    };

    match species {
        SpeciesId::MaineCoon => {
            // Plush volumetric cheek puffs & tall warm chest ruff (zero floating ear circles)
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 0, hp(side * 13.6, -5.8, 6.2), hx, hy, hz, 8.6, 6.8, 7.2, None);
            }
            let cp = project(solved.chest.add_scaled(hz, 8.5).add_scaled(hy, -1.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 9.4, 9.4, cp.depth + 3.0, body_mask | (16 << 12), cols.accent);
        }
        SpeciesId::Siamese => {
            // Sleek chocolate diamond mask centered cleanly around muzzle/eyes leaving bright cream temples + dark socks + dark tail
            let mp = project(hp(0.0, -3.2, dims.skull[2] * 0.96));
            push_decal(decals, decal_count, [mp.x, mp.y], [mp.x, mp.y], 6.8, 6.8, mp.depth + 3.0, head_mask | (16 << 12), cols.mark);
            push_front_dot(decals, decal_count, 0.0, -0.05, 6.0, cols.mark);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let fp = project(leg.foot);
                let pp = project(leg.paw);
                push_decal(decals, decal_count, [pp.x, pp.y], [fp.x, fp.y], 5.6, 5.2, fp.depth + 4.0, mask | (16 << 12), cols.mark);
            }
            for i in (solved.tail_n / 2)..=solved.tail_n {
                let qp = project(solved.tail[i]);
                push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], 3.8, 3.8, qp.depth + 4.0, tail_mask | (12 << 12), cols.mark);
            }
        }
        SpeciesId::Persian => {
            // Seamless cloud-soft cheek puffs & chest volume merged directly into skull/body (no hard circle seams)
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 0, hp(side * 13.8, -6.5, 6.2), hx, hy, hz, 9.8, 7.8, 8.2, None);
            }
            push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, solved.chest.add_scaled(hz, 4.5).add_scaled(hy, -2.0), hx, hy, hz, 10.0, 8.5, 7.5, None);
        }
        SpeciesId::Sphynx => {
            // Smooth contoured lavender-slate haunch/flank saddle (clean forehead + seamless slate ear in rig.rs)
            let p_a = project(qbez(solved.pelvis, solved.mid, solved.chest, 0.18).add_scaled(rf.dir(Vec3::new(5.5, 5.2, 0.0)), 1.0));
            let p_b = project(qbez(solved.pelvis, solved.mid, solved.chest, 0.56).add_scaled(rf.dir(Vec3::new(4.5, 6.5, 0.0)), 1.0));
            push_decal(decals, decal_count, [p_a.x, p_a.y], [p_b.x, p_b.y], 6.4, 5.4, p_a.depth.max(p_b.depth) + 4.0, body_mask | (18 << 12), cols.mark);
        }
        SpeciesId::Bengal => {
            // Crisp leopard rosette spots + sleek forehead M + delicate upper-cheek whiskers + tail rings + cream chin/belly
            for &side in &[1.0f32, -1.0] {
                push_front_stroke(decals, decal_count, side * 0.24, 0.60, side * 0.28, 1.16, 1.35, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.96, -0.04, side * 1.38, -0.22, 1.05, cols.mark);
            }
            push_front_stroke(decals, decal_count, 0.0, 0.58, 0.0, 1.20, 1.45, cols.mark);
            push_front_dot(decals, decal_count, 0.0, -0.42, 7.2, cols.accent);
            let cp = project(solved.chest.add_scaled(hz, 5.0).add_scaled(hy, -3.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 7.4, 7.4, cp.depth + 2.0, body_mask | (16 << 12), cols.accent);
            for &(u, ox, oy, r) in &[
                (0.16f32, 6.8f32, 4.5f32, 3.0f32),
                (0.32, -7.2, 5.2, 3.1),
                (0.48, 7.8, 3.8, 3.0),
                (0.64, -7.4, 4.6, 2.9),
                (0.82, 6.5, 4.0, 2.8),
                (0.72, 9.2, 1.2, 2.6),
                (0.72, -9.2, 1.2, 2.6),
                (0.28, 0.0, 10.2, 2.8),
                (0.56, 0.0, 10.0, 2.8),
                (0.78, -2.5, 9.2, 2.6),
            ] {
                let p = qbez(solved.pelvis, solved.mid, solved.chest, u).add_scaled(rf.dir(Vec3::new(ox, oy, 0.0)), 1.0);
                let qp = project(p);
                push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], r, r, qp.depth + 6.0, body_mask | (18 << 12), cols.mark);
            }
            for &i in &[2usize, 4, 6, 8, 10] {
                if i <= solved.tail_n {
                    let qp = project(solved.tail[i]);
                    let rad = mix(solved.tail_r0, solved.tail_r1, i as f32 / solved.tail_n.max(1) as f32) * 0.96;
                    push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], rad, rad, qp.depth + 6.0, tail_mask | (14 << 12), cols.mark);
                }
            }
        }
        SpeciesId::ScottishFold => {
            // Subtle fold crease shadows under each folded triangular ear flap + owl forehead M-tabby + whisker lines + pale chin
            for &side in &[1.0f32, -1.0] {
                let pid = if side > 0.0 { PART_EAR_L } else { PART_EAR_R };
                let c0 = project(hp(side * 15.8, 15.0, 5.2));
                let c1 = project(hp(side * 20.6, 11.4, 8.6));
                push_decal(decals, decal_count, [c0.x, c0.y], [c1.x, c1.y], 1.15, 0.8, c0.depth.max(c1.depth) + 4.0, (1 << pid) | (16 << 12), cols.mark);
                push_front_stroke(decals, decal_count, side * 0.25, 0.62, side * 0.30, 1.18, 1.4, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.90, 0.02, side * 1.38, -0.20, 1.2, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.88, -0.35, side * 1.35, -0.68, 1.1, cols.mark);
            }
            push_front_stroke(decals, decal_count, 0.0, 0.60, 0.0, 1.22, 1.5, cols.mark);
            push_front_dot(decals, decal_count, 0.0, -0.46, 5.8, cols.accent);
        }
        SpeciesId::Ragdoll => {
            // Fluffy white cheeks + crisp seal-brown upper-temple & eye mask leaving pure white lower cheeks & inverted-V center blaze
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(side * 13.4, -6.4, 6.2), hx, hy, hz, 9.2, 7.4, 7.8, None);
                push_front_dot(decals, decal_count, side * 0.54, 0.42, 8.4, cols.mark);
                push_front_dot(decals, decal_count, side * 0.40, 0.68, 6.2, cols.mark);
                push_front_dot(decals, decal_count, side * 0.46, -0.22, 6.4, cols.accent);
            }
            push_front_stroke(decals, decal_count, 0.0, -0.04, 0.0, 0.68, 2.8, cols.accent);
            push_front_dot(decals, decal_count, 0.0, -0.44, 7.4, cols.accent);
            let bp = project(solved.pelvis.lerp(solved.chest, 0.46).add_scaled(hy, 11.2));
            push_decal(decals, decal_count, [bp.x, bp.y], [bp.x, bp.y], 8.4, 8.4, bp.depth + 3.0, body_mask | (18 << 12), cols.mark);
            for i in 1..=solved.tail_n {
                let qp = project(solved.tail[i]);
                push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], 5.6, 5.6, qp.depth + 6.0, tail_mask | (16 << 12), cols.mark);
            }
        }
        SpeciesId::Munchkin => {
            // Wide creamy white lower-cheek mustache + small low nose peak (clean black forehead!), chest bib, stubby white mittens & white tail tip
            for &side in &[1.0f32, -1.0] {
                push_front_dot(decals, decal_count, side * 0.34, -0.34, 5.4, cols.accent);
            }
            push_front_dot(decals, decal_count, 0.0, -0.36, 5.8, cols.accent);
            push_front_dot(decals, decal_count, 0.0, -0.10, 2.6, cols.accent);
            let cp = project(solved.chest.add_scaled(hz, 6.0).add_scaled(hy, -2.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 8.0, 8.0, cp.depth + 2.0, body_mask | (16 << 12), cols.accent);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let fp = project(leg.foot);
                push_decal(decals, decal_count, [fp.x, fp.y], [fp.x, fp.y], 4.8, 4.8, fp.depth + 4.0, mask | (16 << 12), cols.accent);
            }
            if solved.tail_n > 0 {
                let tp = project(solved.tail[solved.tail_n]);
                push_decal(decals, decal_count, [tp.x, tp.y], [tp.x, tp.y], 4.2, 4.2, tp.depth + 6.0, tail_mask | (16 << 12), cols.accent);
            }
        }
        SpeciesId::JapaneseBobtail => {
            // Cleanly tucked ginger ear-root cap + elongated dorsal ginger saddle + tricolor bobtail
            push_front_dot(decals, decal_count, 0.74, 0.78, 4.6, cols.ear);
            let s0 = project(qbez(solved.pelvis, solved.mid, solved.chest, 0.16).add_scaled(hy, 8.8));
            let s1 = project(qbez(solved.pelvis, solved.mid, solved.chest, 0.54).add_scaled(hy, 9.0));
            push_decal(decals, decal_count, [s0.x, s0.y], [s1.x, s1.y], 7.8, 6.8, s0.depth.max(s1.depth) + 4.0, body_mask | (18 << 12), cols.ear);
            let tp = project(solved.tail[solved.tail_n]);
            push_decal(decals, decal_count, [tp.x, tp.y], [tp.x, tp.y], 5.4, 5.4, tp.depth + 6.0, tail_mask | (16 << 12), cols.mark);
        }
        SpeciesId::Spitz => {
            // Plush white cheeks & chest ruff + delicate tapered pastel-pink inner-ear triangles
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL, 0, hp(side * 12.6, -5.8, 6.0), hx, hy, hz, 8.8, 7.0, 7.6, None);
                push_oriented(&mut frame.ellipsoids, count, PART_BODY, 0, solved.chest.add_scaled(hx, side * 7.2).add_scaled(hy, 1.5).add_scaled(hz, 4.5), hx, hy, hz, 9.2, 8.8, 8.8, None);
                let pid = if side > 0.0 { PART_EAR_L } else { PART_EAR_R };
                let e0 = project(hp(side * 13.0, 17.6, 0.6));
                let e1 = project(hp(side * 14.2, 24.4, -0.6));
                push_decal(decals, decal_count, [e0.x, e0.y], [e1.x, e1.y], 2.3, 0.8, e0.depth.max(e1.depth) + 5.0, (1 << pid) | (16 << 12), cols.ear);
            }
        }
        SpeciesId::BorderCollie => {
            // Crisp clean white forehead stripe into white muzzle, white collar, white fore-socks & white tail tip (real tongue via rig.rs)
            push_front_stroke(decals, decal_count, 0.0, -0.10, 0.0, 0.88, 2.2, cols.accent);
            let cp = project(solved.chest.add_scaled(hz, 5.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 9.0, 9.0, cp.depth + 3.0, body_mask | (18 << 12), cols.accent);
            for idx in 0..2 {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let fp = project(solved.legs[idx].foot);
                let kp = project(solved.legs[idx].knee);
                push_decal(decals, decal_count, [kp.x, kp.y], [fp.x, fp.y], 5.5, 5.5, fp.depth + 4.0, mask | (16 << 12), cols.accent);
            }
            let tp = project(solved.tail[solved.tail_n]);
            push_decal(decals, decal_count, [tp.x, tp.y], [tp.x, tp.y], 5.2, 5.2, tp.depth + 4.0, tail_mask | (16 << 12), cols.accent);
        }
        SpeciesId::JackRussell => {
            // Continuous chestnut ear-to-eye temple masks separated by crisp white center forehead blaze + dorsal saddle
            for &side in &[1.0f32, -1.0] {
                push_front_dot(decals, decal_count, side * 0.58, 0.36, 9.0, cols.mark);
                push_front_dot(decals, decal_count, side * 0.72, 0.58, 7.6, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.52, 0.24, side * 0.88, 0.62, 5.2, cols.mark);
            }
            let bp = project(solved.pelvis.add_scaled(rf.dir(Vec3::new(0.0, 9.0, 0.0)), 1.0));
            push_decal(decals, decal_count, [bp.x, bp.y], [bp.x, bp.y], 8.2, 8.2, bp.depth + 4.0, body_mask | (18 << 12), cols.mark);
        }
        SpeciesId::GoldenRetriever => {
            // Warm cream honey chest feathering & soft belly glow (real black nose & happy pink tongue handled cleanly on 3D snout in rig.rs)
            let cp = project(solved.chest.add_scaled(hz, 6.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 8.4, 8.4, cp.depth + 2.0, body_mask | (16 << 12), cols.accent);
        }
        SpeciesId::Tiger => {
            // Cream cheeks & chin + crisp black brow/cheek/flank/tail tiger stripes!
            for &side in &[1.0f32, -1.0] {
                push_front_dot(decals, decal_count, side * 0.50, -0.30, 8.4, cols.accent);
                push_front_stroke(decals, decal_count, side * 0.72, 0.04, side * 1.25, -0.18, 1.5, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.75, -0.22, side * 1.20, -0.45, 1.4, cols.mark);
                push_front_stroke(decals, decal_count, side * 0.24, 0.65, side * 0.28, 1.25, 1.5, cols.mark);
            }
            push_front_dot(decals, decal_count, 0.0, -0.42, 7.6, cols.accent);
            push_front_stroke(decals, decal_count, 0.0, 0.60, 0.0, 1.35, 1.7, cols.mark);
            let cp = project(solved.chest.add_scaled(hz, 6.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 8.0, 8.0, cp.depth + 2.0, body_mask | (16 << 12), cols.accent);
        }
        SpeciesId::Lion => {
            // Scalloped golden-chestnut flower mane framing the face in the XY plane (round ears peek cleanly above)
            let mane_start = *count;
            const LOBES: usize = 10;
            for i in 0..LOBES {
                let ang = (i as f32 / LOBES as f32) * std::f32::consts::TAU + 0.16;
                let r_ring = 23.6 + if i % 2 == 0 { 2.8 } else { -0.4 };
                let lx = ang.cos() * r_ring;
                let ly = ang.sin() * (r_ring * 0.94) - 0.5;
                let r_m = 7.8 + if i % 2 == 0 { 1.3 } else { 0.0 };
                push_oriented(&mut frame.ellipsoids, count, PART_EXTRA | FLAG_MARK_COLOR, 0, hp(lx, ly, -4.5), hx, hy, hz, r_m, r_m, 7.0, None);
            }
            link_chain(&mut frame.ellipsoids, mane_start, *count, 0);
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, -5.2, 16.5), hx, hy, hz, 11.4, 7.4, 7.8, None);
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_NOSE_PART, 0, hp(0.0, -1.6, 23.2), hx, hy, hz, 3.8, 2.8, 2.4, None);
            let tp = solved.tail[solved.tail_n];
            push_oriented(&mut frame.ellipsoids, count, PART_TAIL | FLAG_MARK_COLOR, 1, tp, hx, hy, hz, 6.4, 5.8, 6.4, fy);
        }
        SpeciesId::Wolf => {
            // Silvery cream cheek ruffs, pointed canine muzzle, pale chest & silver tail tip
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(side * 15.0, -5.5, 6.0), hx, hy, hz, 9.8, 7.6, 8.2, None);
            }
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, -5.5, 21.0), hx, hy, hz, 8.4, 6.2, 9.6, None);
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_NOSE_PART, 0, hp(0.0, -2.5, 29.2), hx, hy, hz, 3.8, 2.8, 2.4, None);
            let cp = project(solved.chest.add_scaled(hz, 6.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 9.2, 9.2, cp.depth + 3.0, body_mask | (18 << 12), cols.accent);
            let tp = project(solved.tail[solved.tail_n]);
            push_decal(decals, decal_count, [tp.x, tp.y], [tp.x, tp.y], 5.8, 5.8, tp.depth + 4.0, tail_mask | (16 << 12), cols.accent);
        }
        SpeciesId::Fox => {
            // Pointed snout, lush white cheeks & chest ruff, dark boots, huge white brush tail tip
            for &side in &[1.0f32, -1.0] {
                push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(side * 14.0, -5.5, 5.0), hx, hy, hz, 9.2, 7.0, 8.0, None);
            }
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_ACCENT_MASK, 0, hp(0.0, -5.2, 22.0), hx, hy, hz, 6.8, 5.0, 9.2, None);
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_NOSE_PART, 0, hp(0.0, -2.8, 29.8), hx, hy, hz, 3.4, 2.5, 2.2, None);
            let cp = project(solved.chest.add_scaled(hz, 6.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 8.5, 8.5, cp.depth + 3.0, body_mask | (18 << 12), cols.accent);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let fp = project(leg.foot);
                push_decal(decals, decal_count, [fp.x, fp.y], [fp.x, fp.y], 5.4, 5.4, fp.depth + 4.0, mask | (16 << 12), cols.mark);
            }
            for i in (solved.tail_n.saturating_sub(3))..=solved.tail_n {
                let qp = project(solved.tail[i]);
                push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], 6.4, 6.4, qp.depth + 6.0, tail_mask | (18 << 12), cols.accent);
            }
        }
        SpeciesId::Panda => {
            // Prominent diagonal black eye ovals enclosing eyes cleanly + continuous black shoulder/arm saddle
            for &side in &[1.0f32, -1.0] {
                let (wp, wn) = sk_pt(side * 0.44, 0.14);
                if wn.dot(cam_f) > -0.05 {
                    let qp = project(wp);
                    push_decal(decals, decal_count, [qp.x - side * 0.5, qp.y - 1.2], [qp.x + side * 2.8, qp.y + 3.4], 8.2, 6.8, qp.depth - 1.5, head_mask | (14 << 12), cols.mark);
                }
            }
            let sh_l = project(solved.chest.add_scaled(hx, 15.5));
            let sh_r = project(solved.chest.add_scaled(hx, -15.5));
            push_decal(decals, decal_count, [sh_l.x, sh_l.y], [sh_r.x, sh_r.y], 10.6, 10.6, project(solved.chest).depth + 4.0, body_mask | (20 << 12), cols.mark);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let kp = project(leg.knee);
                let fp = project(leg.foot);
                let hp_leg = project(leg.hip);
                if leg.front {
                    push_decal(decals, decal_count, [hp_leg.x, hp_leg.y], [fp.x, fp.y], 8.6, 6.8, fp.depth + 6.0, mask | (20 << 12), cols.mark);
                } else {
                    push_decal(decals, decal_count, [kp.x, kp.y], [fp.x, fp.y], 8.0, 6.6, fp.depth + 6.0, mask | (20 << 12), cols.mark);
                }
            }
        }
        SpeciesId::RedPanda => {
            // White eyebrow spots + white cheek arcs + white muzzle + dark mahogany legs & belly + striped cream/rust tail rings!
            for &side in &[1.0f32, -1.0] {
                push_front_dot(decals, decal_count, side * 0.36, 0.42, 2.8, cols.accent);
                push_front_dot(decals, decal_count, side * 0.56, -0.22, 6.8, cols.accent);
            }
            push_front_dot(decals, decal_count, 0.0, -0.35, 6.5, cols.accent);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let kp = project(leg.knee);
                let fp = project(leg.foot);
                push_decal(decals, decal_count, [kp.x, kp.y], [fp.x, fp.y], 6.4, 5.6, fp.depth + 6.0, mask | (20 << 12), cols.mark);
            }
            let cp = project(solved.chest.add_scaled(hz, 6.0).add_scaled(hy, -4.0));
            push_decal(decals, decal_count, [cp.x, cp.y], [cp.x, cp.y], 10.5, 10.5, cp.depth + 4.0, body_mask | (18 << 12), cols.mark);
            for m in [3usize, 5, 7, 9, 11] {
                if m <= solved.tail_n {
                    let qp = project(solved.tail[m]);
                    push_decal(decals, decal_count, [qp.x, qp.y], [qp.x, qp.y], 5.6, 5.6, qp.depth + 6.0, tail_mask | (16 << 12), cols.accent);
                }
            }
        }
        SpeciesId::Capybara => {
            // Plump square cocoa snout + dark brown ears + ICONIC MANDARIN ORANGE & GREEN LEAF ON HEAD!!
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_MARK_COLOR, 0, hp(0.0, -2.5, 16.5), hx, hy, hz, 12.2, 9.6, 9.6, None);
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_NOSE_PART, 0, hp(0.0, 0.5, 24.5), hx, hy, hz, 3.6, 2.5, 2.2, None);
            // Bright orange mandarin on head crown
            let orange_c = hp(0.0, 23.0, 1.5);
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_A | FLAG_ACCENT_MASK, 0, orange_c, hx, hy, hz, 7.2, 6.0, 7.2, None);
            // Fresh green leaf on top of mandarin
            let leaf_c = hp(2.4, 29.2, 2.5);
            push_oriented(&mut frame.ellipsoids, count, PART_PROP_B | FLAG_TONGUE_COLOR, 0, leaf_c, hx, hy, hz, 4.2, 1.5, 2.6, None);
        }
        SpeciesId::GreyMouse => {
            // Cute pink nose ball + pink paws + pink inner ears
            push_oriented(&mut frame.ellipsoids, count, PART_SKULL | FLAG_NOSE_PART, 0, hp(0.0, -2.5, dims.skull[2] * 0.98), hx, hy, hz, 3.4, 2.8, 2.8, None);
            for (idx, leg) in solved.legs.iter().enumerate() {
                let mask = 1u32 << (PART_LEG_FL + idx as u32);
                let fp = project(leg.foot);
                push_decal(decals, decal_count, [fp.x, fp.y], [fp.x, fp.y], 3.4, 3.4, fp.depth + 4.0, mask | (14 << 12), cols.ear);
            }
            for &sx in &[1.0f32, -1.0] {
                let ear_in = hp(sx * 16.5, 13.5, 0.5);
                let pid = if sx > 0.0 { PART_EAR_L } else { PART_EAR_R };
                let ep = project(ear_in);
                push_decal(decals, decal_count, [ep.x, ep.y], [ep.x, ep.y], 5.2, 5.2, ep.depth + 5.0, (1 << pid) | (16 << 12), cols.ear);
            }
        }
        _ => {}
    }

    // Shared nose + 'w' mouth expression on light-muzzle species when mouth isn't wide open
    if q.mouth_open < 0.15
        && matches!(
            species,
            SpeciesId::Persian
                | SpeciesId::Sphynx
                | SpeciesId::Bengal
                | SpeciesId::Ragdoll
                | SpeciesId::JapaneseBobtail
                | SpeciesId::BritishShorthair
                | SpeciesId::ScottishFold
                | SpeciesId::Tiger
                | SpeciesId::Spitz
                | SpeciesId::RedPanda
                | SpeciesId::Panda
        )
    {
        let np = project(hp(0.0, -2.8, dims.skull[2] * 0.99));
        let fwd_n = hz_u.dot(cam_f);
        if fwd_n > 0.08 {
            push_decal(decals, decal_count, [np.x, np.y], [np.x, np.y], 2.5, 2.5, np.depth + 6.0, head_mask | (18 << 12), cols.nose);
            let ml = project(hp(3.2, -5.6, dims.skull[2] * 0.92));
            let mc = project(hp(0.0, -4.7, dims.skull[2] * 0.96));
            let mr = project(hp(-3.2, -5.6, dims.skull[2] * 0.92));
            let mc_col = [0.18, 0.14, 0.14, 0.85];
            push_decal(decals, decal_count, [ml.x, ml.y], [mc.x, mc.y], 0.72, 0.72, mc.depth + 6.0, head_mask | (18 << 12), mc_col);
            push_decal(decals, decal_count, [mc.x, mc.y], [mr.x, mr.y], 0.72, 0.72, mc.depth + 6.0, head_mask | (18 << 12), mc_col);
        }
    }
    let _ = DEG;
}
