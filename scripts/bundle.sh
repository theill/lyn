#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "${1:-}" != "--skip-build" ]]; then cargo build --release --bin lyn --locked; fi
APP="$PWD/dist/Lyn.app"
mkdir -p "$APP/Contents/Frameworks" "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/Lyn.iconset
# Replace the executable inode so rebuilding does not modify a running Lyn process.
cp target/release/lyn "$APP/Contents/MacOS/Lyn.new"
mv -f "$APP/Contents/MacOS/Lyn.new" "$APP/Contents/MacOS/Lyn"
cp target/release/libLynSettings.dylib "$APP/Contents/Frameworks/libLynSettings.dylib.new"
mv -f "$APP/Contents/Frameworks/libLynSettings.dylib.new" "$APP/Contents/Frameworks/libLynSettings.dylib"
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Lyn</string>
<key>CFBundleIdentifier</key><string>dk.lyn.terminal</string>
<key>CFBundleName</key><string>Lyn</string>
<key>CFBundleDisplayName</key><string>Lyn</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.2.0</string>
<key>CFBundleVersion</key><string>2</string>
<key>CFBundleIconFile</key><string>Lyn</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSDocumentsFolderUsageDescription</key><string>Commands you run in Lyn need access to files in your Documents folder.</string>
<key>NSDesktopFolderUsageDescription</key><string>Commands you run in Lyn need access to files on your Desktop.</string>
<key>NSDownloadsFolderUsageDescription</key><string>Commands you run in Lyn need access to files in your Downloads folder.</string>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
<key>NSHumanReadableCopyright</key><string>Copyright © 2026 Lyn contributors. MIT licensed.</string>
</dict></plist>
PLIST
if [[ ! -f assets/icon.png ]]; then swift scripts/icon.swift "$PWD/assets/icon.png"; fi
for size in 16 32 128 256 512; do
  sips -z "$size" "$size" assets/icon.png --out "dist/Lyn.iconset/icon_${size}x${size}.png" >/dev/null
  double=$((size * 2))
  sips -z "$double" "$double" assets/icon.png --out "dist/Lyn.iconset/icon_${size}x${size}@2x.png" >/dev/null
done
iconutil -c icns dist/Lyn.iconset -o "$APP/Contents/Resources/Lyn.icns"
python3 scripts/licenses.py
cp LICENSE "$APP/Contents/Resources/LICENSE"
codesign --force --deep --sign - "$APP"
ditto -c -k --sequesterRsrc --keepParent "$APP" dist/Lyn-macOS.zip
printf 'Built %s\n' "$APP"
