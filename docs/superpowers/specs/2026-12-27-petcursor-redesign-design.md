# Pet Cursor UI, Seamless Rendering, Species Rigs & Non-Cat Animation Redesign Spec

**Date:** 2026-12-27  
**Status:** Approved by user  
**Target platforms:** macOS (Cocoa + Metal), Windows (Win32 + softbuffer), Linux (X11 + softbuffer)

---

## 1. Problem Statement & Verified Root Causes

1. **Frozen UI Sync on Character Change:**  
   In `src/macos/studio.rs`, `on_drawer_card`, `on_drawer_shading`, `on_coat_swatch`, `on_eye_swatch`, and `update_picker_bar_at` mutate `st.appearance = next` before dispatching `StudioCommand::SetAppearance(next)`. When `app.rs` invokes `sync_header_state(&self.metal, self.prefs.appearance, ...)`, `if self.appearance != appearance` is `false`, skipping `rebuild_dock_icons()`, `play_ctrl.set_appearance()`, `refresh_drawer_ui()`, `refresh_sheet_controls()`, and header avatar updates.
2. **Cluttered Studio Layout vs. Web Playground & Clipped Arena:**  
   The permanent 372px right-hand `Choose your animal` drawer shrinks the Play canvas (`lw`), clipping the pet and `meow.txt`/yarn at the right boundary. `Featured 2x2`, `All moves` / `Less`, and `Shading: On/Off` clutter the interface compared to `web/playground.html`. Additionally, the desktop overlay pet stays visible outside the Studio window (`inside_studio` transition gap).
3. **SDF Seam Circles ("circle inside circle"), Glitchy Ears, and White Cat Breakdown:**  
   - Interior head/body sub-ellipsoids combine with hard `min` inside per-part accumulators (`shaders/pet.metal` and `src/raster.rs`), and the `crevice` term (`1.0 - 0.13 * (1.0 - smoothstep(0.0, 1.15, abs(d_whole - d_part[top_part])))`) draws dark seam rings along fused sphere edges.
   - Turning Shading off leaves white/light coats (`Persian`, white `Shorthair`) without smooth volume contrast while exposing detached cheek/rim circles.
   - `MaineCoon` appends floating tuft spheres above ear tips; `ScottishFold` pinches folded ear capsules cleanly; `Sphynx` applies a harsh single-ear color cut and round circular cheek/hip stickers.
4. **Fake Spiders & Strange Frog / Non-Cat Movements:**  
   - `Spider` rigs (`JumpingSpider`, `Tarantula`, `BlackWidowSpider`) use 3-node straight tubes with protruding `leg_r * 1.08` colored knee balls, oversized eyes on Black Widow, and rigid segments.
   - `frog_clip` oscillates `root.y` vertically while keeping hind feet fixed relative to `root`, lacking real crouch → backward kick launch → midair extension → cushioned landing mechanics, and leaves `Sit`, `Loading`, `LieDown`, `Wake`, and `Stretch` unhandled. Several other non-cat clips inherit mismatched cat proportions or miss clip handlers.

---

## 2. Design Specification

### 2.1 Web-Playground Desktop UI (macOS, Windows, Linux)
- **Header (`#brand`, `Play`, `Sprite sheet`, `Buy me a coffee`, `Desktop`, `Update`, `Sound`, circular pet avatar):**
  - Left: active pet circular avatar icon (`30x30`), `Pet cursor` wordmark, `Play` and `Sprite sheet` pill tabs.
  - Right: `Buy me a coffee` yellow pill, compact `Desktop` on/off toggle, `Update` indicator/button, `Unlock Scroll` (hidden once granted on macOS), mute/unmute speaker button, and a **circular active-pet avatar button** (`36x36` with amber ring highlight when open). Remove the wide text `animals_btn` and remove all `Shading` toggles from Studio UI and OS menus/trays (`PetAppearance::shading` forced `true` cleanly while retaining pref-file parse tolerance).
  - Move or keep `Pointer: Dot/Arrow` strictly in tray/menu bar to preserve header clarity.
- **Full-Width Open Play Stage + Fixed 11-Move Bottom Dock:**
  - Eliminate the permanent right drawer, `Featured 2x2` grid, and `All moves` / `Less` toggle.
  - `Play` spans the full window width (`lw = win_w`) at all times; `play_ctrl` and `play_yarn` bounds span the open stage cleanly so pets never clip near the right edge.
  - Render the single borderless 11-move horizontal bottom dock (`Move`, `Left click`, `Right click`, `Middle click`, `Drag yarn`, `Load`, `Scroll`, `Volume`, `Shake gently`, `Shake hard`, `Rest`) at all times with amber ground-halo indicators and live-synced active pet icons.
- **Floating Top-Right Pet & Color Popover:**
  - Clicking the circular top-right pet avatar toggles a floating rounded popover anchored cleanly under the top-right corner (`348px` wide, rounded `20px`, crisp hairline border & shadow, dismissing on Escape, close button, or outside-stage click).
  - Contains: 5 category pills (`Cats`, `Dogs`, `Spiders`, `Small pets`, `Wild`), 3-column circular-pad animal grid (amber highlight ring `#EAB73C` on selected species), `Coat colours` circular swatches + rainbow Custom HSV sliders, and `Eye ring colours` circular swatches + rainbow Custom HSV sliders. Zero Shading toggle.
- **Reliable State Synchronization & No Ghost Overlay:**
  - Track `synced_appearance: Option<PetAppearance>` separately from `appearance` / pending command emission in `StudioWindow` (macOS) and `StudioUi` (Windows/Linux) so any change triggers dock icon regeneration, header/picker ring refresh, `play_ctrl` update, and Sprite sheet preview/label update.
  - Suppress the external desktop overlay pet while Studio is key/visible in foreground on Play/picker (in addition to `inside_studio`), preventing duplicate cats beside the Play stage.

### 2.2 Smooth Volumetric Rendering & Seam Elimination (`shaders/pet.metal` & `src/raster.rs`)
- Lock smooth volumetric shading ON across Metal & CPU rasterizers.
- Replace per-part hard `min` inside head/accessory accumulations (`d_part[6]` when auxiliary cheeks/muzzles/manes share the part) with subtle `smin_quad` blending and remove the `crevice` boundary darkening ring (`0.0`), leaving soft normal-based diffuse light + gentle chin/under-body AO only.
- Tune light-coat ramp (`max_c > 0.75`) with gentle cool-lavender lower wrap tint (`rgb(0.84, 0.83, 0.89)` mix) and `0.38` soft rim definition so white coats (`Persian`, white `Shorthair`, `Spitz`, `Panda`) show sculptural fur depth matching `at2Vi1MRs5ae0ALi.mp4` without gray smudges or detached circle outlines.

### 2.3 Species Geometry & Glitchy Ear Fixes (`src/rig.rs`, `src/species_rig.rs`, `src/pose.rs`)
- **Cats:** Preserve `Shorthair` (Black & White baseline) and `Persian` soft aesthetic while smoothing `Persian` cheek fusion into `PART_SKULL`; taper `MaineCoon` lynx ears continuously within the 8-step `cat_ear_sample` spline without detached tip balls; smooth `ScottishFold` droop arc to prevent crease pinching; replace `Sphynx` discrete ear split + circular cheek/hip stickers with smooth forehead/ear/back saddle blending; refine `Ragdoll` inverted-V face mask and `Bengal` rosette distribution.
- **Spiders (`JumpingSpider`, `Tarantula`, `BlackWidowSpider`):** Eliminate protruding `leg_r * 1.08` knee spheres. Model each of the 8 legs as a smooth **5-point curved chain** (coxa → elevated femur arch → patella → slender tibia → tapered tarsus tip) fused via `link_chain`, using clean surface segment accents rather than floating balls. Rework proportions: `JumpingSpider` with large glossy front puppy eyes + tucked iridescent teal chelicerae; `Tarantula` with fuzzy dark brown body & subtle amber-banded curved legs; `BlackWidowSpider` with high glossy teardrop abdomen + crimson hourglass, compact sleek prosoma, tiny subtle eyes, and fine bent legs.
- **Dogs & Wild & Small Pets:** Replace `Lion`'s 12 circle-pressing mane spheres with a soft chained collar behind the face; replace `BorderCollie`'s white eye circles with sleek black face mask + thin center nose blaze; clean `Spitz` white coat; tighten `Wolf` ear scale and ruff; round `Panda` eye patches + shoulder yoke; ground `Capybara` orange cleanly on skull crown; sculpt `Frog` dome eyes, curved mouth, and muscular Z-hinge hind legs.

### 2.4 Frog Biomechanics & Non-Cat Animations (`src/clips.rs`, `src/species_rig.rs`)
- **`frog_clip` + Frog IK:** Implement authentic 3-phase hop (`Walk`/`Run`): low squat crouch (0–0.22) → upward pitch `-24°` + **full backward hind-leg kick & extended launch** (0.22–0.65) → airborne tucked arc with shrinking shadow → nose-down cushioned landing (0.65–1.0). Add full handlers for `Sit`, `Loading`, `LieDown`, `Wake`, `Stretch`, `PawLeft`/`Right`/`Both`, `Purr360`, `Meow`, `Roll`, `SpinFall`.
- **Non-Cat Completeness & Anatomy:** Implement missing clip states (`Sit`, `Loading`, `LieDown`, `Wake`, `Stretch`, `PawLeft`/`Right`/`Both`) cleanly for `Spider` (tetrapod wave + Jumping Spider micro-pounce + curled-leg sleep), `Axolotl`, `Crab`/`HermitCrab`, and `Penguin`/`Duck`; tune stride lengths and bounce weights for short-legged dogs (`Dachshund`, `Pug`), `Rabbit` hops, `Hamster`/`Mouse` scurries, and `Wild` quadrupeds (`Lion`, `Tiger`, `Panda`, `RedPanda`, `Capybara`, `Wolf`, `Fox`).

### 2.5 Verification Criteria
- Unit tests (`cargo test`) pass across clips, rig packing, UI hit-testing/state sync, and offscreen rendering.
- Offscreen capture renders inspected visually across all 37 species (spotlight on `Black/White Shorthair`, `Persian`, `MaineCoon`, `Sphynx`, `ScottishFold`, `Ragdoll`, `BorderCollie`, `JumpingSpider`, `Tarantula`, `BlackWidowSpider`, `Lion`, `Panda`, `Frog`) plus multi-frame sequences of `Frog` hop, `Spider` scuttle/sleep, and live macOS app screenshots switching characters/tabs/popover/Sprite sheet.
- Cross-compilation checks succeed for macOS, Windows (`x86_64-pc-windows-gnu`), and Linux.
