# CatCursor for macOS

Native macOS desktop companion & Studio playground built in **pure Rust + precompiled Metal** (zero external crate dependencies).

## Highlights

- **7 Procedural Pets:** Black Cat, Orange Tabby Cat, Brown Dog, Pug, Dachshund, Golden Hamster, and Grey Rabbit, each rendered with signed-distance metaballs, contour outlines, shadows, and animal-specific ear/skull/marking builders.
- **16 Procedural Animation Clips + Turntable Studio (`Play` & `Sprite sheet`):**
  - **Play:** Interactive arena with `#dot` cursor replacement, draggable `meow.txt` (+ Finder context menu, Open / Get Info modal, Duplicate, Rename, Trash/Restore), vertical `#vol` slider, draggable 3D yarn ball with thread trail, and 11-action `#moves` dock with hover halos & animated icons.
  - **Sprite sheet:** 3D turntable stage with drag-to-turn yaw & 8 azimuth dots, 16 action pills with animal-aware labels, speed selector (`0.25x`–`1.5x`), 9 compass directions, `Show bones` skeleton overlay, and 16-cell Metal frame strip.
- **Desktop Overlay (`kCGMaximumWindowLevel` = `2147483631`):**
  - Unconstrained borderless `CatOverlayPanel` (`constrainFrameRect:toScreen:` override, no `setFloatingPanel:` level demotion) follows the pointer cleanly across all Spaces, the Menu Bar, Notch/popovers, and the Dock.
  - Replaces the OS cursor with the signature black/white `#dot` by default (toggleable via header pill, menu bar, or `⌘⌥M`).
  - Hardware HID session counters (`CGEventSourceCounterForEventType`) + `CGEventTap` keep left/right/`Ctrl+Click`/middle swats and scroll-to-roll responsive without blocking normal input.
- **Zero-Asset CoreAudio DSP Synth:** Synthesizes meows/purrs, barks, squeaks, thumps, paw pats, and sleep breathing lazily on demand.

## Project Structure

- `Cargo.toml`, `build.rs`, `build_app.sh` — release build & `.metallib` compilation + `.app` bundler
- `shaders/pet.metal` — GPU metaball/SDF pet, dual-contrast ripple, `#dot`, and yarn shader
- `src/main.rs` — app entrypoint, `--bench`, `--render-sheet`, `--render-icon`, `--demo`
- `src/math.rs`, `src/pose.rs`, `src/clips.rs`, `src/rig.rs`, `src/controller.rs`, `src/yarn.rs`, `src/audio.rs`
- `src/macos/` (`app.rs`, `metal.rs`, `objc.rs`, `studio.rs`, `mod.rs`)

## Build & Run

```bash
./build_app.sh
open CatCursor.app
```

Run tests and micro-benchmark:

```bash
./CatCursor.app/Contents/MacOS/cat-cursor-mac --bench
```
