<div align="center">

# Pet cursor

**Give your cursor a purrsonality — a fast, zero-dependency native desktop pet & interactive Studio written in pure Rust across macOS, Windows, and Linux.**

[![Website](https://img.shields.io/badge/Website-petcursor.vercel.app-e9b53a?style=for-the-badge&logo=vercel&logoColor=000)](https://petcursor.vercel.app/)
[![Playground](https://img.shields.io/badge/Web_Playground-Try_Live-050505?style=for-the-badge)](https://petcursor.vercel.app/playground.html)
[![Release](https://img.shields.io/badge/Release-v0.3.1-2ea44f?style=for-the-badge)](https://github.com/yoursexybhavya/petcursor/releases/latest)
[![Zero Crates](https://img.shields.io/badge/Rust-0_External_Crates-f74c00?style=for-the-badge&logo=rust&logoColor=fff)](#-architecture--project-layout)

[**Download Now (`petcursor.vercel.app`)**](https://petcursor.vercel.app/) · [**Try Browser Playground**](https://petcursor.vercel.app/playground.html) · [**GitHub Releases & HD Video (`.mp4`)**](https://github.com/yoursexybhavya/petcursor/releases/latest)

<br>

<img src="docs/media/desktop-demo.gif" alt="Pet cursor live desktop demo over macOS Study PDF showing walk, roll, spin-fall, 3D yarn ball, #dot cursor replacement, and curling up to sleep" width="840">

</div>

---

## Download & Website

Visit the official website **[petcursor.vercel.app](https://petcursor.vercel.app/)** to download ready-to-run builds or test every pet directly in your browser before installing:

| Platform | Direct Installer | Runtime & Renderer | Requirements |
| :--- | :--- | :--- | :--- |
| **macOS** | [**Pet-cursor-mac.dmg**](https://petcursor.vercel.app/downloads/Pet-cursor-mac.dmg) | Precompiled **Metal GPU** (`CAMetalLayer`) + CoreAudio | macOS 13+ (Apple Silicon) |
| **Windows** | [**Pet-cursor-windows-x64.zip**](https://petcursor.vercel.app/downloads/Pet-cursor-windows-x64.zip) | Native Win32 `UpdateLayeredWindow` + `WH_MOUSE_LL` + `winmm` | Windows 10 / 11 (x64) |
| **Linux** | [**Pet-cursor-linux-x64.tar.gz**](https://petcursor.vercel.app/downloads/Pet-cursor-linux-x64.tar.gz) | Static `musl` X11 wire client (`ARGB32` / `XFixes` / `XI2`) | Linux x64 (X11 / XWayland) |

> [!TIP]
> Built-in **In-App Self-Updater**: Once installed, clicking **`Update!`** in the Studio header or menu bar/tray downloads the newest release from `petcursor.vercel.app/version.json`, verifies it, replaces the app cleanly, and relaunches automatically — no manual website re-downloads needed.

<div align="center">
<a href="https://petcursor.vercel.app/">
  <img src="docs/media/website-download.png" alt="Pet cursor official download website at petcursor.vercel.app" width="760">
</a>
</div>

---

## Real Desktop Recordings & Screenshots

All screenshots and recordings below were captured directly on a real macOS Retina desktop (`v0.3.1`) running `Pet cursor.app`.

### 1. Interactive Studio (`Play` & `Sprite sheet`)

<div align="center">
<img src="docs/media/studio-walkthrough.gif" alt="Pet cursor Studio walkthrough switching between Play arena with 3D yarn ball and 3D Sprite sheet with Show bones skeleton rig" width="820">
</div>

<table>
  <tr>
    <td width="50%" align="center">
      <b>Play Sandbox</b><br>
      <sub>Interactive <code>#dot</code> cursor, draggable <code>meow.txt</code> file carry, 3D Yarn ball physics, volume slider &amp; 11-action dock</sub><br><br>
      <img src="docs/media/studio-play.png" alt="Pet cursor Studio Play tab" width="100%">
    </td>
    <td width="50%" align="center">
      <b>3D Turntable &amp; Sprite Sheet Inspector</b><br>
      <sub>Drag-to-orbit yaw, 16 clips, 9 compass directions, <code>0.25x</code>–<code>1.5x</code> speed, toggleable <code>Show bones</code> rig &amp; 16-cell strip</sub><br><br>
      <img src="docs/media/studio-spritesheet.png" alt="Pet cursor Studio Sprite sheet tab with Show bones enabled" width="100%">
    </td>
  </tr>
</table>

---

### 2. Works Everywhere on Your Desktop

Move outside the Studio window and your pet roams over **browsers, study PDFs, editors, and system UI** — swatting clicks with dual-contrast ripples, carrying dragged desktop files on its front paws, barrel-rolling proportionally to scroll velocity, bouncing the desktop yarn ball, and curling up to sleep when you stop.

<table>
  <tr>
    <td width="50%" align="center">
      <b>Over Any Browser</b><br>
      <sub>Minimal <code>#dot</code> cursor replacement + companion tracking over Google Chrome</sub><br><br>
      <img src="docs/media/desktop-google.png" alt="Black cat with dot cursor over Chrome Google page" width="100%">
    </td>
    <td width="50%" align="center">
      <b>Over Study PDFs &amp; Docs</b><br>
      <sub>Curls up with animated <code>Zzz</code> and interactive desktop yarn ball while you read</sub><br><br>
      <img src="docs/media/desktop-study-sleep.png" alt="Black cat sleeping beside 3D yarn ball over Python lecture PDF" width="100%">
    </td>
  </tr>
</table>

---

### 3. Smart Video & Cursor-Hide Offscreen Retreat

Just like how the real OS cursor behaves during video playback: whenever a browser player (YouTube, Netflix, etc.) or native media player (QuickTime, VLC, IINA, MPV, Windows Media Player) hides the cursor or plays fullscreen idle, **`#dot` vanishes immediately** and your pet **smoothly trots off the nearest screen edge** (dropping to zero GPU/CPU draw work while offscreen). As soon as you move or click again, **`#dot` returns and your pet dashes right back**.

<div align="center">
<img src="docs/media/video-retreat.gif" alt="When video hides cursor, #dot vanishes and the Black Cat walks smoothly off the right screen edge, then trots back as soon as the pointer moves" width="760">
</div>

> **Full HD Video Reel:** A combined H.264 `.mp4` walkthrough (`Pet-cursor-v0.3.1-demo.mp4`) is also attached to the [**v0.3.1 GitHub Release**](https://github.com/yoursexybhavya/petcursor/releases/latest).

---

## 7 Companion Pets & Procedural Animation Engine

Every pet is synthesized in real time from signed-distance metaballs (no bitmap spritesheets stored for rendering), featuring analytical 2-bone leg IK, a 12-segment ground-clamped tail spline, smooth-min contour blending, rim lighting, and quintic Hermite pose transitions across **16 animation clips**.

<div align="center">
<img src="docs/media/pets-roster.png" alt="All 7 procedural pets rendered by the Metal GPU shader plus interactive 3D yarn ball" width="840">
<br><br>
<img src="docs/media/actions-roster.png" alt="12 pet expressions and effects including Meow/Woof/Squeak speech bubbles, Zzz sleep, Purr hearts, Loading spinner, Spin Fall stars, and Show Bones rig" width="840">
</div>

---

## Key Features & Platform Parity

- **Realistic 43-Clip 44.1 kHz Audio Bank (`assets/sounds.pak`):**
  - Embeds 43 recorded pet sound effects encoded as peak-normalized ITU-T G.711 µ-law (`~2.09 MB`, zero runtime heap allocations) across **CoreAudio**, **WinMM `waveOut`**, and **PipeWire / PulseAudio / ALSA**.
  - Species-aware vocalizations (`meow`/`mew`, dog `bark`/`arf`/`ruff`/`boof`, hamster `squeak`/`peep`, rabbit foot `thump`), continuous crossfaded `purr`/`pant`/`nibble`/`munch`/`sleep` loops, plus tactile `pat`, file-carry `rub`/`drop`, scroll `roll`, and spin `fall` sound effects.
- **macOS Highlights:**
  - Compact `280×280` pt deadband `CAMetalLayer` overlay at `kCGCursorWindowLevel` (~19× fewer shaded pixels than full-screen) with `scene_signature` frame elision and occluded Studio auto-pause (~`0.4%` memory, `3%–5%` active CPU).
  - Auto-hides cleanly when screenshot tools (`Cmd+Shift+5` / `Screenshot` / `CleanShot` / `Shottr`) appear so window capture targets underlying apps cleanly.
  - Detects system cursor hiding via `NSCursor.currentSystemCursor`, `IOPMCopyAssertionsByProcess`, and CoreAudio for zero-false-positive video retreats.
  - `NSDragPboard` cross-app file drag detection for the front-paw carrying pose.
- **Windows Highlights:**
  - Native Win32 layered windows with `scene_signature` dirty elision and `timeBeginPeriod(1)` adaptive pacing (`10`–`60` Hz).
  - Dedicated non-blocking `WH_MOUSE_LL` background hook thread for native cursor feel, DPI-aware scale & `#dot`, Snipping Tool auto-hide, `GetCursorInfo` + `SHQueryUserNotificationState` video retreat, `SysDragImage` file-drag carrying, and `WinINet` + hidden PowerShell self-updater.
- **Linux (X11 / XWayland) Highlights:**
  - Zero external C library dependencies: pure-Rust X11 wire protocol client (`x11.rs`) with 32-bit `ARGB` visual, `XShape` click-through, `XFixes` cursor hiding + `XFixesGetCursorImage` blank-cursor detection, `_NET_WM_STATE_FULLSCREEN` retreat detection, `XInput2` raw global events, `XdndSelection` file-drag carry, and single static `musl` binary.

---

## Global Controls & CLI Tools

### Global Shortcuts

| Shortcut | Action |
| :--- | :--- |
| **`⌘ ⌥ C`** (macOS) / **`Ctrl + Alt + P`** (Windows) | Pause / Resume desktop overlay |
| **`⌘ ⌥ M`** (macOS) / **`Ctrl + Alt + M`** (Windows) | Toggle OS Arrow vs. `#dot` replacement cursor |
| **`⌘ ⌥ Y`** (macOS) / **`Ctrl + Alt + Y`** (Windows) | Toggle Desktop 3D Yarn Ball |
| **Volume Keys** (macOS) | Trigger quick vocalization |
| **Double / Vigorous Cursor Shake** | Gentle back-and-forth → **Purr & Hearts** · Fast shake → **Dizzy Spin-Fall** |

### Build & Run from Source

```bash
# macOS: build Release + Pet cursor.app (with Metal shader & Retina .icns)
./build_app.sh
open "Pet cursor.app"

# Run full unit test suite (15 tests)
cargo test --release

# Run controller + IK + Metal uniform packing micro-benchmark
"./Pet cursor.app/Contents/MacOS/cat-cursor-mac" --bench

# Cross-compile Windows (x64) or Linux (x64 static musl) from macOS
cargo build --release --target x86_64-pc-windows-gnu
RUSTFLAGS="-C linker=rust-lld" cargo build --release --target x86_64-unknown-linux-musl
```

Other built-in CLI flags on macOS: `--demo` (scripted walkthrough across Play, Sprite sheet, and Desktop modes), `--render-sheet <dir>` (offscreen Metal showcase grids), and `--render-icon <path>` (generates macOS squircle icon).

---

## Architecture & Project Layout

- **`Cargo.toml`, `build.rs`, `build_app.sh`** — zero external crates, build-time Metal shader compilation (`.air` -> `.metallib`), and Win/macOS linking
- **`shaders/pet.metal`** — GPU SDF metaball evaluator, smooth-min union, sticker outline, rim light, eyes/markings, dual-contrast ripple, `#dot`, and 3D yarn sphere shader
- **`assets/sounds.pak`** — packed 43-clip 44.1 kHz G.711 µ-law sample bank
- **`src/math.rs`, `src/pose.rs`, `src/clips.rs`, `src/rig.rs`** — 23-channel rig, quintic pose blender, 16 clips, 2-bone analytical leg IK, 12-node tail spline
- **`src/controller.rs`, `src/yarn.rs`** — locomotion/gait state machine, swat queue, shake & scroll-roll detectors, `MediaRetreatTracker`, 3D yarn ball physics
- **`src/audio.rs`, `src/updater.rs`** — zero-allocation audio sample mixer + cross-platform self-updater polling `https://petcursor.vercel.app/version.json`
- **`src/raster.rs`, `src/studio_ui.rs`** — pure-Rust software SDF rasterizer & cached Studio UI for Windows and Linux
- **`src/macos/` (`app.rs`, `metal.rs`, `objc.rs`, `studio.rs`, `mod.rs`)** — Cocoa/Metal runtime & native Studio UI
- **`src/windows/mod.rs`** — Win32 layered overlay, tray menu, and low-level mouse hook thread
- **`src/linux/` (`x11.rs`, `mod.rs`)** — pure-Rust X11 wire client & Linux desktop loop
- **`web/`** — landing page (`index.html`), live browser playground (`playground.html`), update manifest (`version.json`), and OS installers in `web/downloads/`
- **`docs/media/`** — sanitized screenshots & animated GIFs captured on macOS (`v0.3.1`)
