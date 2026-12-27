#!/usr/bin/env python3
"""Design-token lock for the native Studio UI.

`web/playground.html` is the source of truth: #EAEAEA ground, #F6F6F3 paper,
#E9B53A amber, #FFDD00 "Buy me a coffee", #DCDCD9 dim track, a 40x216 #vol
capsule, an 11-move #moves dock and a circular top-right avatar that opens the
"Choose your animal" popover.  The same numbers have to appear in

    src/macos/studio.rs   (AppKit + Metal)
    src/studio_ui.rs      (Windows + Linux BGRA renderer)

This script fails when one platform drifts from the other, so the three builds
keep painting an identical studio.
"""
import re
import sys
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
MAC = ROOT / "src/macos/studio.rs"
WIN = ROOT / "src/studio_ui.rs"

failures = []


def read(path):
    return path.read_text(encoding="utf-8")


def need(name, path, pattern, count=None):
    """Assert `pattern` (regex) appears in `path`, optionally exactly `count` times."""
    src = read(path)
    hits = re.findall(pattern, src)
    got = len(hits) if count is not None else src.count(hits[0]) if hits else 0
    if not hits:
        failures.append(f"{name}: pattern missing from {path.relative_to(ROOT)} -> /{pattern}/")
        return
    if count is not None and got != count:
        failures.append(f"{name}: expected {count} occurrence(s) in {path.relative_to(ROOT)}, found {got}")


def same(name, mac_pattern, win_pattern):
    """Both platforms must contain their own spelling of the same metric."""
    need(name + " (macOS)", MAC, mac_pattern)
    need(name + " (Win/Linux)", WIN, win_pattern)


# ---------------------------------------------------------------- palette ----
# ink #050505 / text #4C4C4A / paper #F6F6F3 / ground #EAEAEA / dim #DCDCD9
need("ink token (macOS)", MAC, r"\[0\.02, 0\.02, 0\.02")
need("ink token (Win/Linux)", WIN, r"let ink = \[0\.02, 0\.02, 0\.02\];")
need("text token (macOS)", MAC, r"\[0\.298, 0\.298, 0\.290\]")
need("text token (Win/Linux)", WIN, r"let muted = \[0\.298, 0\.298, 0\.290\];")
need("paper token (macOS)", MAC, r"\[0\.965, 0\.965, 0\.953, 1\.0\]")
need("paper token (Win/Linux)", WIN, r"let paper = \[0\.965, 0\.965, 0\.953, 1\.0\];")
need("ground token (macOS)", MAC, r"\[0\.918, 0\.918, 0\.918, 1\.0\]")
need("ground token (Win/Linux)", WIN, r"let bg = \[0\.918, 0\.918, 0\.918, 1\.0\];")
need("amber token (macOS)", MAC, r"\[0\.914, 0\.710, 0\.227")
need("amber token (Win/Linux)", WIN, r"let amber = \[0\.914, 0\.710, 0\.227, 1\.0\];")
need("coffee #FFDD00 (macOS)", MAC, r"\[1\.0, 0\.867, 0\.0, 1\.0\]")
need("coffee #FFDD00 (Win/Linux)", WIN, r"\[1\.0, 0\.867, 0\.0, 1\.0\]")
need("dim track (macOS)", MAC, r"\[0\.863, 0\.863, 0\.851, 1\.0\]")
need("dim track (Win/Linux)", WIN, r"let track = \[0\.863f32, 0\.863, 0\.851, 1\.0\];")

# Only two text tones are allowed: ink #050505 and --text #4C4C4A. Stray greys
# (#171717, #383838, #F4F4F1, #F7F7F5) drifted in before; keep them out.
STRAY = ("[0.22, 0.22, 0.22]", "[0.09, 0.09, 0.09]", "[0.1, 0.1, 0.1]",
         "[0.955, 0.955, 0.945", "[0.97, 0.97, 0.96", "[0.91, 0.91, 0.89")
for path in (MAC, WIN):
    src = read(path)
    for stray in STRAY:
        if stray in src:
            failures.append(f"stray tone {stray} still in {path.relative_to(ROOT)}")

# ------------------------------------------------------- header geometry ----
# 32px fully rounded pills, 8px apart, 40px avatar circle, 36px sound circle.
same("Play tab pill", r"CGRect::new\(158\.0, 17\.0, 60\.0, 32\.0\)", r"x: 158\.0, y: 17\.0, w: 60\.0, h: 32\.0")
same("Sprite sheet tab pill", r"CGRect::new\(224\.0, 17\.0, 98\.0, 32\.0\)", r"x: 224\.0, y: 17\.0, w: 98\.0, h: 32\.0")
same("avatar circle", r"right - 40\.0, 13\.0, 40\.0, 40\.0", r"x: right - 40\.0, y: 13\.0, w: 40\.0, h: 40\.0")
same("sound circle", r"right - 84\.0, 15\.0, 36\.0, 36\.0", r"x: right - 84\.0, y: 15\.0, w: 36\.0, h: 36\.0")
same("update pill", r"right - 156\.0, 17\.0, 64\.0, 32\.0", r"x: right - 156\.0, y: 17\.0, w: 64\.0, h: 32\.0")
same("coffee pill", r"right - 312\.0, 17\.0, 148\.0, 32\.0", r"x: right - 312\.0, y: 17\.0, w: 148\.0, h: 32\.0")
same("desktop pill", r"right - 416\.0, 17\.0, 96\.0, 32\.0", r"x: right - 416\.0, y: 17\.0, w: 96\.0, h: 32\.0")
need("scroll unlock pill (macOS only)", MAC, r"right - 512\.0, 17\.0, 88\.0, 32\.0")

# The pill labels have to fit inside the 64px update pill.
for path in (MAC, WIN):
    src = read(path)
    for label in ("Check", "Getting", "Restart"):
        if f'"{label}"' not in src:
            failures.append(f"update pill label {label!r} missing from {path.relative_to(ROOT)}")

# ------------------------------------------------------------- #vol pill ----
same("vol capsule x", r"CGRect::new\(20\.0, vy, 40\.0, 216\.0\)", r"RectF \{ x: 20\.0, y: vy, w: 40\.0, h: 216\.0 \}")
need("vol capsule top inset (macOS)", MAC, r"\(\(arena_h - 216\.0\) \* 0\.45\)\.max\(18\.0\)")
need("vol capsule top inset (Win/Linux)", WIN, r"\(\(self\.arena_h\(\) - 216\.0\) \* 0\.45\)\.max\(18\.0\)")

# ---------------------------------------------------------------- #moves ----
same("dock cell height", r"CGRect::new\(bx, 2\.0, cell_w - 2\.0, 90\.0\)", r"y: dock_y, w: cell_w - 2\.0, h: 90\.0")
same("dock ground pad", r"bx \+ \(cell_w - 68\.0\) \* 0\.5, 38\.5, 68\.0, 27\.0",
     r"r\.y \+ 50\.0, 34\.0, 13\.5")
need("dock pad corner radius (macOS)", MAC, r"style_view\(self\.dock_halos\[i\], halo_bg, 13\.5, 0\.0")
need("active dock pad amber alpha (macOS)", MAC, r"\[0\.914, 0\.710, 0\.227, 0\.96\]")
need("active dock pad amber alpha (Win/Linux)", WIN, r"\[0\.914, 0\.710, 0\.227, 0\.96\]")

# The 11 permanent moves must be spelled identically on both platforms.
MOVES = ["Move", "Left click", "Right click", "Middle click", "Drag yarn", "Load",
         "Scroll", "Volume", "Shake gently", "Shake hard", "Rest"]
for path in (MAC, WIN):
    src = read(path)
    block = src.split("DOCK_SPECS", 1)[-1][:700]
    for move in MOVES:
        if f'("{move}"' not in block:
            failures.append(f"dock move {move!r} missing from {path.relative_to(ROOT)} DOCK_SPECS")
    if not re.search(r"DOCK_SPECS: \[\(&str, ClipId, f32\); 11\]", src):
        failures.append(f"DOCK_SPECS is not an 11-slot dock in {path.relative_to(ROOT)}")

# ------------------------------------------------------------- popover ----
need("popover sheet + 7% hairline (macOS)", MAC, r"\[0\.965, 0\.965, 0\.953, 0\.995\], 20\.0, 1\.0, \[0\.0, 0\.0, 0\.0, 0\.07\]")
need("popover sheet around (Win/Linux)", WIN, r"dr\.x, dr\.y, dr\.w, dr\.h, 20\.0, \[0\.965, 0\.965, 0\.953, 0\.995\], 1\.0, \[0\.0, 0\.0, 0\.0, 0\.07\]")
# The floating sheet: 368 wide (min 320), 558 tall at rest (min 390), 16 from the right,
# 2 below the 66px header - identical footprint on both platforms.
same("popover width", r"368\.0f64\.min\(\(w - 32\.0\)\.max\(320\.0\)\)",
     r"368\.0f32\.min\(\(self\.w - 32\.0\)\.max\(320\.0\)\)")
need("popover height cap (macOS)", MAC, r"\(h - 86\.0\)\.min\(558\.0\)\.max\(390\.0\)")
need("popover height cap (Win/Linux)", WIN, r"min\(558\.0 \+ extra\)\.max\(390\.0\)")
need("popover x offset (macOS)", MAC, r"\(w - dw - 16\.0\)\.max\(16\.0\)")
need("popover x offset (Win/Linux)", WIN, r"\(self\.w - dw - 16\.0\)\.max\(16\.0\)")

need("meow window paper + rim (macOS)", MAC, r"meow_modal_view, \[0\.965, 0\.965, 0\.953, 1\.0\], 14\.0, 1\.0, \[0\.83, 0\.83, 0\.81, 1\.0\]")
need("meow window paper + rim (Win/Linux)", WIN, r"mr\.x, mr\.y, mr\.w, mr\.h, 14\.0, paper, 1\.0, border")
need("category pill paper (macOS)", MAC, r"\[0\.965, 0\.965, 0\.953, 1\.0\] \} else \{ \[0\.863, 0\.863, 0\.851, 1\.0\]")
need("category pill paper (Win/Linux)", WIN, r"r\.w - 4\.0, r\.h, 14\.0, \[0\.965, 0\.965, 0\.953, 1\.0\]")
# Full "Cats / Dogs / Spiders / Small pets / Wild" names, never a truncated literal.
need("category labels from PetCategory::label (macOS)", MAC, r"cat\.label\(\)")
need("category labels from PetCategory::label (Win/Linux)", WIN, r"cat\.label\(\)\,")
if '"Small"' in read(WIN):
    failures.append('truncated "Small" category literal still in src/studio_ui.rs')
# The floating sheet keeps its macOS CALayer shadow on Windows/Linux too.
need("popover shadow depth (Win/Linux)", WIN, r"0\.060 - 0\.006 \* i as f32")
need("popover shadow (macOS)", MAC, r"setShadowOpacity:\", 0\.18f32")
# Card ground pads: selected amber at 0.94, unselected warm grey at 0.75.
need("card halo alphas (macOS)", MAC, r"\[0\.914, 0\.710, 0\.227, 0\.94\]")
need("card halo alphas (Win/Linux)", WIN, r"if selected \{ \[0\.914, 0\.710, 0\.227, 0\.94\] \} else \{ \[0\.86, 0\.86, 0\.84, 0\.75\] \}")

# ------------------------------------------------------------------ report --
if failures:
    print(f"UI parity FAILED ({len(failures)} issue(s)):")
    for f in failures:
        print("  -", f)
    sys.exit(1)

print("UI parity OK: macOS and Windows/Linux Studio paint the same tokens and metrics")
for name in ("palette", "header", "#vol capsule", "#moves dock", "popover"):
    print(f"  [ok] {name}")
