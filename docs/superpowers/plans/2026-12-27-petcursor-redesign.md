# Pet Cursor Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Redesign Pet cursor's desktop Studio UI across macOS, Windows, and Linux to mirror the Web Playground (`web/playground.html`), eliminate selection-sync bugs, remove sphere-seam ("circle inside circle") and glitchy-ear artifacts, rebuild Spider & non-cat rigs to match `at2Vi1MRs5ae0ALi.mp4`, and implement authentic Frog hopping and complete non-cat animations.

**Architecture:** Preserve the lightweight native Cocoa/Metal macOS engine (`macos/studio.rs`, `macos/app.rs`, `shaders/pet.metal`) and cross-platform CPU renderer/UI (`studio_ui.rs`, `raster.rs`, `windows/mod.rs`, `linux/mod.rs`) without embedding a bloated browser view. Unify state synchronization via tracked `synced_appearance`, smooth intra-part SDF blending with soft volumetric shading locked ON, and species-specific kinematic rigs/Hermite animation curves in `rig.rs`, `species_rig.rs`, and `clips.rs`.

**Tech Stack:** Rust (`edition = "2021"`), Metal (`shaders/pet.metal`), Cocoa/ObjC FFI (`src/macos/*`), Win32 (`src/windows/*`), X11 (`src/linux/*`), CPU BGRA softbuffer rasterizer (`src/raster.rs`).

**Spec:** [`docs/superpowers/specs/2026-12-27-petcursor-redesign-design.md`](../specs/2026-12-27-petcursor-redesign-design.md)

## Global Constraints
- Shading UI toggle must be removed everywhere; smooth volumetric shading stays permanently ON while preserving pref backward-compatibility on load (`shading = true`).
- Play stage always fills 100% of window width when closed; floating top-right pet popover toggles from a circular active-pet avatar button and dismisses cleanly on outside click/Esc.
- Full 11-move horizontal bottom dock stays permanently visible (no `Featured 2x2`, no `All moves` / `Less` toggle).
- Zero unverified completion claims: every visual change must be verified via `cargo test --release`, multi-OS build checks, and live screenshot inspection across species, animations, and UI states.

---

### Task 1: Smooth Volumetric Shading ON & Seam Elimination (`pose.rs`, `pet.metal`, `raster.rs`, `main.rs`)

**Files:**
- Modify: `src/pose.rs` (`PetAppearance::with_shading`, `load`/`parse_kv`)
- Modify: `shaders/pet.metal` (`fs_pet` Part SDF & volumetric shading block)
- Modify: `src/raster.rs` (`render_pet` Part SDF & volumetric shading block)
- Test: `src/main.rs` (`white_coat_and_locked_shading_render_smoothly`)

- [ ] **Step 1: Write failing test in `src/main.rs`** verifying `PetAppearance::with_shading(false).shading` and KV parsing `"shading=0"` keep shading locked `true` and white `Persian` renders cleanly without harsh gray checkerboard/band spikes.
- [ ] **Step 2: Run targeted test (`cargo test white_coat_and_locked_shading`)** and confirm it fails because `shading` can still be disabled.
- [ ] **Step 3: Lock shading ON in `src/pose.rs`:**
  - Make `PetAppearance::from_species` set `shading: true`, `with_shading` force `self.shading = true`, and `load`/`parse` keep `appearance.shading = true`.
- [ ] **Step 4: Eliminate sphere-seam rings & smooth light coats in `shaders/pet.metal` and `src/raster.rs`:**
  - Inside `3. Body SDF`, smoothly blend unlinked sub-ellipsoids belonging to `PART_SKULL` (`pid == 6`, when `(pflags & FLAG_NOSE_PART) == 0`) with `smin_quad(d_part[6], sd, 1.5f)` and `PART_EXTRA` (`pid == 11`) with `smin_quad(d_part[11], sd, 2.0f)` so cheek tufts, snouts, and lion manes fuse seamlessly instead of slicing hard circles.
  - Remove `crevice = 1.0 - 0.13 * ...` seam rings completely (`crevice = 1.0`), replace with pure smooth normal directional lighting (`ndotl * 0.44 + 0.64`) + soft chin AO under head (`py > fx_head_proj.y`) + cool-lavender warm light bounce for bright fur (`max_c > 0.70`) + clean rim contours (`rim_str = (raw_coat == 0 || animal_id == 0) ? 0.50f : 0.36f`).
- [ ] **Step 5: Run `cargo test white_coat_and_locked_shading` & verify PASS.** Commit Task 1.

---

### Task 2: Species Geometry, Glitchy Ears & Spider Rebuild (`rig.rs`, `species_rig.rs`, `pose.rs`)

**Files:**
- Modify: `src/rig.rs` (`ear` spline logic for `MaineCoon` & `ScottishFold`, chain linking)
- Modify: `src/species_rig.rs` (`Spider`, `Frog`, `Persian`, `Sphynx`, `MaineCoon`, `Ragdoll`, `BorderCollie`, `Lion`, `Panda`, `Capybara`, `Spitz`)
- Modify: `src/pose.rs` (`COAT` / `mark` / `accent` tuning for white/Persian/Sphynx/BorderCollie)
- Test: `src/main.rs` (`spider_and_ear_rigs_have_smooth_geometry_and_eye_scale`)

- [ ] **Step 1: Write failing test in `src/main.rs`** asserting `MaineCoon` does not emit tiny floating ear-tip spheres (`r < 1.2`) beyond the 8-step ear chain, `Sphynx` has no large flat circular hip/cheek sticker decals (`r >= 7.0`), `Spider` species emit >= 4 segments per leg without protruding knee-ball radii > `1.0x` adjoining femur/tibia radius, and `BorderCollie` uses muzzle blaze rather than paired eye rings.
- [ ] **Step 2: Run targeted test and confirm FAIL.**
- [ ] **Step 3: Fix Cats (`rig.rs` + `species_rig.rs` + `pose.rs`):**
  - `MaineCoon`: Integrate tall tapering lynx ear tip directly into `cat_ear_sample` (`e_scl` & fine top taper `hw` when `step <= 1`); remove extruded `tip + hy * 7.5` lollipop balls.
  - `ScottishFold`: Smooth folded ear trajectory (`0..=7`) using gentle progressive forward-down bend without overlapping step pinch.
  - `Sphynx`: Replace `ear_idx == 0` full color split + giant cheek/hip circle decals with soft blended dorsal/ear crown patch.
  - `Persian` & `Ragdoll`: Smooth cheek fusion into `PART_SKULL` with gentle warm cream cheeks (`Persian`), and full eye-covering seal face saddle preserving crisp white inverted-V forehead/muzzle blaze (`Ragdoll`).
- [ ] **Step 4: Rebuild `Spider` geometry (`species_rig.rs`):**
  - Replace 3-node straight legs + giant knee spheres (`leg_r * 1.08`) with 5-node arched tapered curves (`root -> hip arch -> femur apex -> tibia bend -> tapered tarsus tip`) fused via `link_chain`, applying smooth surface markings (`FLAG_MARK_COLOR` / `FLAG_ACCENT_MASK`) only as sleek leg-ring accents (no ball radius jump!).
  - Tune prosoma/abdomen shape and eyes: huge front center eyes + compact teal fangs (`JumpingSpider`), velvety brown fuzzy shape (`Tarantula`), round high glossy abdomen + subtle tiny shiny eyes + crimson hourglass (`BlackWidowSpider`).
- [ ] **Step 5: Refine `BorderCollie`, `Lion`, `Panda`, `Wolf`, `Capybara`, `Frog`, `Spitz` visuals** in `species_rig.rs` & `pose.rs` matching `at2Vi1MRs5ae0ALi.mp4`.
- [ ] **Step 6: Run tests (`cargo test`) & verify PASS.** Commit Task 2.

---

### Task 3: Frog Biomechanics & Complete Non-Cat Animations (`clips.rs`, `species_rig.rs`)

**Files:**
- Modify: `src/clips.rs` (`frog_clip`, `spider_clip`, `axolotl_clip`, `crab_clip`, `bird_clip`, `dog_clip`, `bear_cavy_clip`, `bigcat_clip`, `wild_canid_clip`, `hamster_clip`, `rabbit_clip`)
- Modify: `src/species_rig.rs` (`AnimalKind::Frog` dynamic hind/front IK & hop pitch/kick extension, `Spider` crouch & tuck flexion)
- Test: `src/main.rs` (`frog_hop_extends_hind_legs_and_all_clips_animate`)

- [ ] **Step 1: Write failing test in `src/main.rs`** verifying:
  - `Frog` `Walk` has distinct crouch vs midair launch extension (`leg_bl.y` / `leg_bl.z` vary across phases, body pitches upward at launch and downward on landing, shadow scales down at apex).
  - `Frog`, `Spider`, `Axolotl`, `Crab`, `HermitCrab` produce distinct non-rest poses for `Sit`, `Loading`, `LieDown`, `Sleep`, `Wake`, `Stretch`, `PawLeft`, `PawRight`, `PawBoth`, `Purr360`, `Meow`, `Roll`, `SpinFall`.
- [ ] **Step 2: Run targeted test and confirm FAIL.**
- [ ] **Step 3: Implement genuine Frog hop biomechanics & full 16 clips** in `clips.rs` & `species_rig.rs`:
  - Update `AnimalKind::Frog` rig so hind knees/feet (`q.leg_bl/br`) and forearms (`q.leg_fl/fr`) smoothly respond to kick extension (`-z` push-off + ankle stretch) and landing reach.
  - Rewrite `frog_clip` `Walk`/`Run` into crouch (0.0–0.22) → explosive push-off (0.22–0.58) → apex tuck (0.58–0.78) → soft cushioned landing (0.78–1.0), plus animated `Sit`, `Loading`, `LieDown`, `Sleep`, `Wake`, `Stretch`, tongue/forearm `Paw*`, `Purr360`, `Meow` (`RIBBIT!`), `Roll`, `SpinFall`.
- [ ] **Step 4: Implement complete & anatomically matched clips for Spider, Axolotl, Crabs, Birds, Dogs, Hamsters/Rabbits, Wild.**
- [ ] **Step 5: Run `cargo test` & verify PASS.** Commit Task 3.

---

### Task 4: Web-Playground UI, Sync Fix & Ghost Suppression on macOS (`macos/studio.rs`, `macos/app.rs`)

**Files:**
- Modify: `src/macos/studio.rs` (Header circular avatar button, floating top-right popover, open full-width Play arena, permanent 11-move bottom dock, remove `Shading` & `All moves`/`Less` & permanent drawer, fix `synced_appearance` state tracking)
- Modify: `src/macos/app.rs` (Remove `Shading: Soft light and shadow` menu item, suppress desktop overlay cleanly when Studio Play/Popover is foreground active, forward appearance/pointer commands)

- [ ] **Step 1: Verify macOS UI compiles cleanly after refactoring `StudioWindow` layout.**
- [ ] **Step 2: Update `src/macos/studio.rs`:**
  - Replace `synced_appearance` comparison: store `last_synced_appearance: Option<PetAppearance>` separately from `appearance` so clicking ANY animal card, category pill, coat swatch, eye swatch, or HSV bar ALWAYS triggers `rebuild_dock_icons`, circular top-right avatar + brand icon updates, floating picker selection rings, `play_ctrl.set_appearance`, and Sprite sheet preview/clip labels.
  - Header layout mirrors `playground.html`: brand avatar + `Pet cursor`, `Play`, `Sprite sheet`, right controls (`Unlock Scroll` when needed, `Desktop On/Off`, `Buy me a coffee`, `Update`, speaker icon, circular active-pet avatar button `#pick` with amber ring when popover open). Remove `Shading` toggle & wide text animal pill & header `Pointer` pill (keep `Cursor mode` in macOS menu bar).
  - Play stage always uses full `win_w`; bottom dock always renders all 11 moves horizontally (`Featured 2x2` & `All moves`/`Less` removed).
  - Picker popover floats at top-right (`win_w - 368`, `y = 70`, `width = 352`, rounded `20px`, crisp border + drop shadow) and dismisses on outside stage click / Esc / close button.
- [ ] **Step 3: Update `src/macos/app.rs`:**
  - Remove `"Shading: Soft light and shadow"` menu item & `on_toggle_shading` handler.
  - Suppress desktop overlay panel (`overlay_panel`, `yarn_panel`, `dot_panel`) whenever `inside_studio` OR Studio is key/active foreground window on Play (`self.studio.is_front_key()`), so only the Play pet appears while interacting with Studio.
- [ ] **Step 4: Build macOS release binary (`cargo build --release`) and test.** Commit Task 4.

---

### Task 5: Cross-Platform Web-Playground UI Sync on Windows & Linux (`studio_ui.rs`, `windows/mod.rs`, `linux/mod.rs`, `main.rs`)

**Files:**
- Modify: `src/studio_ui.rs` (Mirror Web-Playground layout: circular top-right avatar button, anchored floating popover, permanent 11-move dock, remove `Shading` row, `Featured 2x2`, `All moves`/`Less`, remove right-column shrink, sync `synced_thumb_app`)
- Modify: `src/windows/mod.rs` (Remove tray menu ID `450` Shading toggle; suppress desktop pet while Studio is active foreground window)
- Modify: `src/linux/mod.rs` (Suppress desktop pet while Studio is active foreground window)
- Modify: `src/main.rs` (`studio_ui_carries_meow_card_and_renders_both_tabs` updated to verify circular top-right popover open/close, category switch, Tiger selection sync + dock icons + full 11-move layout)

- [ ] **Step 1: Update `studio_ui_carries_meow_card_and_renders_both_tabs` in `src/main.rs`** to test opening the circular top-right popover, clicking Wild -> Tiger, asserting `drawer_open` popover behavior, verifying `cached_thumb_app == Some(appearance)` updates all dock/logo thumbnails, clicking outside to dismiss, and confirming zero Shading toggle / permanent 11-move dock.
- [ ] **Step 2: Run test to verify FAIL before editing `studio_ui.rs`.**
- [ ] **Step 3: Refactor `src/studio_ui.rs`, `src/windows/mod.rs`, `src/linux/mod.rs`** to implement the clean Web-Playground layout, popover dismiss on outside click/Esc, permanent 11-move dock, sync fixes, and foreground Studio overlay suppression.
- [ ] **Step 4: Run `cargo test --release` & cross-compile check Windows (`x86_64-pc-windows-gnu`).** Commit Task 5.

---

### Task 6: Live Visual Verification, Roster Captures, Release Packaging & Deployment

**Files:**
- Modify: `Cargo.toml`, `web/version.json`, `web/index.html`, `src/updater.rs`, `README.md` (version bump `2.1.0` once visual verification passes)
- Verify artifacts: `docs/media/pets-roster.png`, live app screenshots of `Shorthair`, `Persian`, `Sphynx`, `MaineCoon`, `ScottishFold`, `JumpingSpider`, `Tarantula`, `BlackWidowSpider`, `Frog` hop frames, `Lion`, `Panda`.

- [ ] **Step 1: Run `cargo test --release` and confirm 100% pass.**
- [ ] **Step 2: Render verification frames & full 37-pet roster** via `--render-sheets` (`docs/media/pets-roster.png`) + multi-frame Frog hop & Spider clips; visually inspect via `read_file` comparing against `at2Vi1MRs5ae0ALi.mp4`. Fix any remaining visual seam, ear pinch, or proportion quirk before packaging.
- [ ] **Step 3: Build & bundle macOS `.app`/`.dmg`, launch live `Pet cursor.app`, capture live macOS window screenshots** switching to `Persian`, `Sphynx`, `JumpingSpider`, `Frog`, opening floating popover, hovering/clicking 11-move dock, and inspecting `Sprite sheet` (`Ribbit`, `Chirp`, `Meow`). Inspect every screenshot via `read_file`.
- [ ] **Step 4: Build release binaries for macOS, Windows (`x86_64-pc-windows-gnu`), Linux (verify cross/native builds), publish GitHub Release `v2.1.0`, update `web/version.json` + Vercel deploy, and persist lessons/architecture to `claude-mem`.**
