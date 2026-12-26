# Pet cursor (macOS, Windows & Linux) — Clean-Room Rust + Metal Architecture & Implementation Plan

## Goal
A native, ultra-fast, low-RAM desktop companion application in pure Rust (zero external crates) with a precompiled Metal GPU shader on macOS and pure-Rust SDF software rasterizer on Windows & Linux that brings all 7 procedural desktop pets (Black Cat, Orange Tabby Cat, Brown Dog, Pug, Dachshund, Golden Hamster, Grey Rabbit), dual cursor/companion modes, gesture classifiers, optional desktop yarn ball, and procedural DSP sound synthesis to macOS, Windows, and Linux.

## Key Design Decisions & Memory Budget
1. **Zero External Crates:** Direct thin C-ABI bindings to `CoreFoundation`, `CoreGraphics`, `ApplicationServices`, `Metal`, `QuartzCore`, `AudioToolbox`, and `libobjc` (`aarch64-apple-darwin` standard ABI) -> tiny binary (<1 MB), instant incremental builds, zero allocator/runtime bloat.
2. **Precompiled `.metallib` at Build Time:** `build.rs` compiles `shaders/pet.metal` via `xcrun metal` + `xcrun metallib` and embeds it with `include_bytes!`. Eliminates ~15–25 MB of runtime LLVM shader compiler RAM.
3. **Tight Moving `NSPanel`s (No Full-Screen Swapchain):**
   - **Pet Panel:** Transparent, click-through (`ignoresMouseEvents = true`) floating `NSPanel` sized dynamically around the pet (`~240×240 pt` × scale, `CAMetalLayer` with `maximumDrawableCount = 2`), tracking the pet's world position across all displays.
   - **Shy Dot Panel:** Tiny `24×24 pt` click-through panel shown only in Cursor-Replacement mode when the pet lags $> 70\text{ px}$ behind the true OS cursor.
   - **Yarn Panel (Optional):** Toggleable `120×120 pt` floating `NSPanel` with circular hit-testing on the yarn sphere so dragging/flicking works without intercepting surrounding desktop clicks.
4. **Dual Modes & Safety:**
   - **Companion Mode:** Normal OS pointer remains visible; pet follows, swats, naps, rolls, and plays alongside it.
   - **Cursor-Replacement Mode:** Hides OS cursor globally (`CGDisplayHideCursor` + `SetsCursorInBackground`), restores immediately on Pause, Quit, Menu Bar interaction, or Global Hotkey (`⌘⌥C`), and uses `CGEventTap` (`kCGEventTapOptionListenOnly`) so real OS input is never blocked or delayed.
5. **Lazy Procedural DSP Audio (`AudioToolbox`):** Zero bundled audio files (`0 KB` assets). Synthesizes cat meows/purrs, dog barks/arfs/pants, hamster squeaks, rabbit thumps, paw pats, tumble whooshes, roll friction, and sleep breathing in real time; opens the audio unit lazily when unmuted and stops cleanly when silent.

## Module Breakdown
- `src/math.rs`: Fixed-size vectors, 3×3 matrices, smoothstep, cubic Hermite spline helpers, angle wrapping.
- `src/pose.rs`: 23-channel skeletal pose struct, angular wrap-aware interpolation, $C^2$ quintic transition blender.
- `src/clips.rs`: All 16 procedural clips (`Idle`, `Walk`, `Run`, `Sit`, `Loading`, `LieDown`, `Sleep`, `Wake`, `PawLeft`, `PawRight`, `PawBoth`, `SpinFall`, `Purr360`, `Stretch`, `Meow`, `Roll`) + additive `scream` / `stretch` overlays + animal-specific overrides for Dog, Pug, Dachshund, Hamster, Rabbit.
- `src/rig.rs`: 22° elevated orthographic projection, 2-bone analytical leg IK, 12-segment ground-clamped tail spline, ear kinematics, animal skull/snout/cheek builders, and compact `GpuEllipsoid` + `GpuFace` uniform packing.
- `src/controller.rs`: Main state machine, stride/airtime gait planner, foot-grounding step planner, >150px jump dash, 3-swat queue, gentle/hard shake stroke classifier, scroll-velocity roll, volume-key vocalization, reduced-motion mode.
- `src/yarn.rs`: 3D rolling yarn ball rotation matrix physics, 15-node trailing thread solver, bounce & pet-collision impulses.
- `src/audio.rs`: Zero-asset CoreAudio `AudioUnit` procedural DSP synth with lazy spin-up/idle auto-suspend and 14s sleep audio fade-out.
- `src/macos/`: Thin `objc_msgSend` + `CoreGraphics` + `Metal` + `CGEventTap` + `NSStatusItem` menu bar UI & `CVDisplayLink` / adaptive frame timer (`120 Hz` active -> `15 Hz` sleeping -> `0 Hz` paused).
- `shaders/pet.metal`: GPU SDF metaball evaluator, smooth-min union, sticker outline, depth-tested rim light, coat markings & tabby stripes, projected 3D eyes/mouth/spinner, 2D FX (`Zzz`, hearts, stars, purr, impacts, speech bubble), and 3D yarn sphere renderer.
