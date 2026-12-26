# Pat cursor for macOS

Native macOS desktop companion & Studio playground built in **pure Rust + precompiled Metal** (zero external crate dependencies).

## Highlights

- **7 Procedural Pets:** Black Cat, Orange Tabby Cat, Brown Dog, Pug, Dachshund, Golden Hamster, and Grey Rabbit, each rendered with signed-distance metaballs, contour outlines, shadows, and animal-specific ear/skull/marking builders.
- **16 Procedural Animation Clips + Turntable Studio (`Play` & `Sprite sheet`):**
  - **Play:** Interactive arena with `#dot` cursor replacement, draggable `meow.txt` with front-paw carrying pose (+ Finder context menu, Open / Get Info modal, Duplicate, Rename, Trash/Restore), vertical `#vol` slider, draggable 3D yarn ball with thread trail, and 11-action `#moves` dock with hover halos & animated icons.
  - **Sprite sheet:** 3D turntable stage with drag-to-turn yaw & 8 azimuth dots, 16 action pills with animal-aware labels, speed selector (`0.25x`–`1.5x`), 9 compass directions, `Show bones` skeleton overlay, and 16-cell Metal frame strip.
- **Desktop Overlay (`kCGMaximumWindowLevel` = `2147483631`):**
  - Occlusion-aware Studio detection (`CGWindowListCopyWindowInfo`) keeps the pet + `#dot` visible on the desktop whenever another app covers Studio or when Studio is closed.
  - Strict Z-order (`dot_panel > pet_panel > yarn_panel`) and single-owner `CursorGuard` (frontmost-app tracking + balanced `CGDisplayHideCursor`/`CGDisplayShowCursor` refresh) prevent double-cursor leaks across apps and Studio boundaries.
  - Finder/Desktop file drags (`NSDragPboard`) trigger the front-paw carrying pose, and proportional scroll rotation + single-dispatch click handling keep desktop animations running smoothly up to 120 Hz on ProMotion displays.
- **Zero-Asset CoreAudio DSP Synth:** Synthesizes meows/purrs, barks, squeaks, thumps, paw pats, and sleep breathing lazily on demand.
- **Web Playground & Download Site ([pat-cursor.vercel.app](https://pat-cursor.vercel.app)):** Live download landing page, interactive browser `Play` & `Sprite sheet` preview, and direct `Pat-cursor-mac.dmg` macOS disk image download in `web/`.

## Project Structure

- `Cargo.toml`, `build.rs`, `build_app.sh` — release build & `.metallib` compilation + `.app` & `.dmg` bundler
- `shaders/pet.metal` — GPU metaball/SDF pet, dual-contrast ripple, `#dot`, and yarn shader
- `src/main.rs` — app entrypoint, `--bench`, `--render-sheet`, `--render-icon`, `--demo`
- `src/math.rs`, `src/pose.rs`, `src/clips.rs`, `src/rig.rs`, `src/controller.rs`, `src/yarn.rs`, `src/audio.rs`
- `src/macos/` (`app.rs`, `metal.rs`, `objc.rs`, `studio.rs`, `mod.rs`)
- `web/` (`index.html`, `playground.html`, `app.js`, `playground_app.js`, `favicon.svg`, `vercel.json`, `downloads/Pat-cursor-mac.dmg`)

## Build & Run

```bash
./build_app.sh
open "Pat cursor.app"
```

Run tests and micro-benchmark:

```bash
"./Pat cursor.app/Contents/MacOS/cat-cursor-mac" --bench
```
