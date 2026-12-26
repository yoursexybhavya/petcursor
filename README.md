# Pet cursor (macOS, Windows & Linux)

Native desktop companion & Studio playground built in **pure Rust** (zero external crate dependencies) with precompiled **Metal** on macOS and **pure-Rust SDF raster + native Win32 / X11** backends on Windows and Linux.

## Highlights

- **7 Procedural Pets:** Black Cat, Orange Tabby Cat, Brown Dog, Pug, Dachshund, Golden Hamster, and Grey Rabbit, each rendered with signed-distance metaballs, contour outlines, shadows, and animal-specific ear/skull/marking builders.
- **16 Procedural Animation Clips + Turntable Studio (`Play` & `Sprite sheet`):**
  - **Play:** Interactive arena with `#dot` cursor replacement, draggable `meow.txt` with front-paw carrying pose (+ context menu, Open / Get Info modal, Duplicate, Rename, Trash/Restore), vertical `#vol` slider, draggable 3D yarn ball with thread trail, and 11-action `#moves` dock with hover halos & animated icons.
  - **Sprite sheet:** 3D turntable stage with drag-to-turn yaw & 8 azimuth dots, 16 action pills with animal-aware labels, speed selector (`0.25x`–`1.5x`), 9 compass directions, `Show bones` skeleton overlay, and 16-cell frame strip.
- **Low-Latency Desktop Overlay, Video Cursor-Hide Retreat & Self-Updater:**
  - **Smart Media Retreat (All 3 OSes):** When any browser or native video player hides the cursor (e.g., YouTube, Netflix, QuickTime, VLC, IINA, MPV, Windows Media Player) or plays fullscreen media idle, `#dot` hides immediately and the pet smoothly walks off the nearest screen edge (0 GPU/CPU while offscreen), trotting right back onto your cursor the instant you move or click.
  - **Built-in In-App Self-Updater:** Clicking `Update` downloads the verified release directly, swaps the app bundle/binary safely, and relaunches automatically without opening a browser.
  - **macOS:** Compact deadband Metal `CAMetalLayer` overlay (`280×280` pt around cursor at `kCGCursorWindowLevel`, ~19× fewer pixels than full-screen with `scene_signature` frame elision), auto-hiding during `Cmd+Shift+5` / screenshot UI so Selected Window capture targets apps underneath cleanly, occluded Studio auto-pause, `libproc` zero-IPC capture scan, `NSCursor.currentSystem` + IOKit + CoreAudio media retreat, single-instance lock, built-in self-updater (`version.json`), occlusion-aware Studio detection, `CursorGuard`, `NSDragPboard` file-drag wool carrying, and proportional scroll rotation (`CGEventTap` + `CGEventSourceCounterForEventType` fallback).
  - **Windows:** Native Win32 (`UpdateLayeredWindow` with `scene_signature` elision, dedicated zero-blocking `WH_MOUSE_LL` hook thread for full native cursor sensitivity, `timeBeginPeriod(1)` adaptive pacing, DPI-aware scale & `#dot`, cached `StudioUi` chrome, all-cursor `SetSystemCursor` hiding with foreground refresh, Snipping Tool auto-hide, `GetCursorInfo` + `SHQueryUserNotificationState` + media title retreat, single-instance mutex, WinINet/PowerShell self-updater, `SysDragImage` file-drag carrying, tray menu & `Ctrl+Alt+P/M/Y` hotkeys, `winmm` waveOut DSP audio).
  - **Linux (X11 / XWayland):** Pure-Rust X11 wire protocol client (`x11.rs`) with ARGB32 visual, XShape click-through, XFixes cursor hiding & blank-cursor detection, `_NET_ACTIVE_WINDOW`/`_NET_WM_STATE_FULLSCREEN` media retreat, XInput2 raw global click/scroll hooks, cached `StudioUi` chrome & adaptive frame pacing, `flock` + `SIGUSR1` single-instance guard, in-app self-updater, `XdndSelection` file-drag carrying, and static `musl` binary.
- **Realistic 43-Clip Audio Bank (`assets/sounds.pak`):** Embeds all 43 real 44.1 kHz recorded pet sounds (meows, purrs, barks, arfs, ruffs, squeaks, thumps, panting, nibbling, munching, paw pats, stretch rubs, spin-fall whistle, roll, and sleep breathing) in zero-allocation G.711 µ-law (`~2.09 MB` compressed bank) across CoreAudio, Win32 waveOut, and PipeWire/PulseAudio/ALSA.
- **Web Playground, Updater & Downloads ([petcursor.vercel.app](https://petcursor.vercel.app)):** Live download landing page, interactive browser `Play` & `Sprite sheet` preview, live update manifest (`/version.json`), and direct v0.3.1 downloads for macOS (`Pet-cursor-mac.dmg`), Windows (`Pet-cursor-windows-x64.zip`), and Linux (`Pet-cursor-linux-x64.tar.gz`) in `web/`.
- **Repository:** [github.com/yoursexybhavya/petcursor](https://github.com/yoursexybhavya/petcursor)

## Project Structure

- `Cargo.toml`, `build.rs`, `build_app.sh` — release build, `.metallib` compilation, and bundle packaging
- `shaders/pet.metal` — GPU metaball/SDF pet, dual-contrast ripple, `#dot`, and yarn shader
- `src/main.rs` — cross-platform entrypoint, `--bench`, `--render-sheet`, `--render-icon`, `--demo`
- `src/math.rs`, `src/pose.rs`, `src/clips.rs`, `src/rig.rs`, `src/controller.rs`, `src/yarn.rs`, `src/audio.rs`
- `src/updater.rs` — cross-platform built-in update checker polling `https://petcursor.vercel.app/version.json`
- `src/raster.rs`, `src/studio_ui.rs` — pure-Rust SDF software rasterizer & Studio UI for Windows/Linux
- `src/macos/` (`app.rs`, `metal.rs`, `objc.rs`, `studio.rs`, `mod.rs`)
- `src/windows/mod.rs` — native Win32 app & low-level hooks
- `src/linux/` (`x11.rs`, `mod.rs`) — pure-Rust X11 wire client & desktop app
- `web/` (`index.html`, `playground.html`, `app.js`, `playground_app.js`, `favicon.svg`, `version.json`, `vercel.json`, `downloads/`)

## Build & Run

```bash
./build_app.sh
open "Pet cursor.app"
```

Run tests and micro-benchmark:

```bash
cargo test --release
"./Pet cursor.app/Contents/MacOS/cat-cursor-mac" --bench
```
