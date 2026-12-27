#!/bin/bash
set -euo pipefail
export PATH="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin:$PATH"
cd "$(dirname "$0")"

cargo test --release
cargo build --release

APP="Pet cursor.app"
rm -rf "CatCursor.app" "Pat cursor.app" "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp target/release/cat-cursor-mac "$APP/Contents/MacOS/cat-cursor-mac"
/usr/bin/strip -x "$APP/Contents/MacOS/cat-cursor-mac"

# Generate crisp Retina AppIcon.icns directly from Metal renderer (with transparent rounded squircle corners)
ICON_TMP=$(mktemp -d)
"$APP/Contents/MacOS/cat-cursor-mac" --render-icon "$ICON_TMP/icon1024.png"
mkdir -p "$ICON_TMP/PetCursor.iconset"
for s in 16 32 128 256 512; do
    sips -z $s $s "$ICON_TMP/icon1024.png" --out "$ICON_TMP/PetCursor.iconset/icon_${s}x${s}.png" >/dev/null
    d=$((s * 2))
    sips -z $d $d "$ICON_TMP/icon1024.png" --out "$ICON_TMP/PetCursor.iconset/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICON_TMP/PetCursor.iconset" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICON_TMP"

cat > "$APP/Contents/Info.plist" << 'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Pet cursor</string>
    <key>CFBundleDisplayName</key>
    <string>Pet cursor</string>
    <key>CFBundleIdentifier</key>
    <string>dev.petcursor.mac</string>
    <key>CFBundleVersion</key>
    <string>14</string>
    <key>CFBundleShortVersionString</key>
    <string>2.1.3</string>
    <key>CFBundleExecutable</key>
    <string>cat-cursor-mac</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSMinimumSystemVersion</key>
    <string>12.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$APP"
echo "Built $APP ($(du -sh "$APP" | cut -f1))"
