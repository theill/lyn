#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
# Developer ID builds run on any Mac: hardened runtime, notarized, ticket stapled.
# Without a Developer ID identity in the keychain the bundle is ad-hoc signed for this Mac.
# LYN_SIGN_IDENTITY picks an identity ("-" forces ad-hoc); LYN_NOTARIZE=0 skips notarization.
IDENTITY="${LYN_SIGN_IDENTITY:-$(security find-identity -v -p codesigning | sed -n 's/.*"\(Developer ID Application: [^"]*\)".*/\1/p' | head -1)}"
# lyn-host only talks to a Lyn signed by the same team, so it needs the team at build time.
export LYN_TEAM_ID="${LYN_TEAM_ID:-$(printf '%s' "$IDENTITY" | sed -n 's/.*(\([A-Z0-9]*\))$/\1/p')}"
# LYN_UNIVERSAL=1 builds for Apple Silicon and Intel and merges them, for releases.
BIN=target/release
if [[ "${LYN_UNIVERSAL:-0}" == 1 ]]; then
  BIN=target/universal
  mkdir -p "$BIN"
  for target in aarch64-apple-darwin x86_64-apple-darwin; do
    if [[ "${1:-}" != "--skip-build" ]]; then cargo build --release --bin lyn --bin lyn-host --locked --target "$target"; fi
  done
  for file in lyn lyn-host libLynSettings.dylib libLynMenu.dylib; do
    lipo -create "target/aarch64-apple-darwin/release/$file" "target/x86_64-apple-darwin/release/$file" -output "$BIN/$file"
  done
elif [[ "${1:-}" != "--skip-build" ]]; then
  cargo build --release --bin lyn --bin lyn-host --locked
fi
APP="$PWD/dist/Lyn.app"
mkdir -p "$APP/Contents/Frameworks" "$APP/Contents/MacOS" "$APP/Contents/Resources" dist/Lyn.iconset
# Replace the executable inode so rebuilding does not modify a running Lyn process.
cp "$BIN/lyn" "$APP/Contents/MacOS/Lyn.new"
mv -f "$APP/Contents/MacOS/Lyn.new" "$APP/Contents/MacOS/Lyn"
# The host that keeps shells running while Lyn restarts; Lyn starts it from beside itself.
cp "$BIN/lyn-host" "$APP/Contents/MacOS/lyn-host.new"
mv -f "$APP/Contents/MacOS/lyn-host.new" "$APP/Contents/MacOS/lyn-host"
for library in libLynSettings.dylib libLynMenu.dylib; do
  cp "$BIN/$library" "$APP/Contents/Frameworks/$library.new"
  mv -f "$APP/Contents/Frameworks/$library.new" "$APP/Contents/Frameworks/$library"
done
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Lyn</string>
<key>CFBundleIdentifier</key><string>dk.lyn.terminal</string>
<key>CFBundleName</key><string>Lyn</string>
<key>CFBundleDisplayName</key><string>Lyn</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.4.2</string>
<key>CFBundleVersion</key><string>10</string>
<key>CFBundleIconFile</key><string>Lyn</string>
<key>CFBundleDevelopmentRegion</key><string>en</string>
<key>CFBundleLocalizations</key><array><string>en</string><string>da</string><string>ja</string><string>de</string><string>fr</string><string>es</string><string>ko</string><string>it</string><string>nl</string><string>sv</string><string>nb</string><string>pt-BR</string></array>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSDocumentsFolderUsageDescription</key><string>Commands you run in Lyn need access to files in your Documents folder.</string>
<key>NSDesktopFolderUsageDescription</key><string>Commands you run in Lyn need access to files on your Desktop.</string>
<key>NSDownloadsFolderUsageDescription</key><string>Commands you run in Lyn need access to files in your Downloads folder.</string>
<key>NSAppleEventsUsageDescription</key><string>Commands you run in Lyn, such as osascript, can control other apps.</string>
<key>NSCameraUsageDescription</key><string>Commands you run in Lyn need the camera.</string>
<key>NSMicrophoneUsageDescription</key><string>Commands you run in Lyn need the microphone.</string>
<key>NSContactsUsageDescription</key><string>Commands you run in Lyn need your contacts.</string>
<key>NSCalendarsUsageDescription</key><string>Commands you run in Lyn need your calendars.</string>
<key>NSLocationUsageDescription</key><string>Commands you run in Lyn need your location.</string>
<key>NSPhotoLibraryUsageDescription</key><string>Commands you run in Lyn need your photo library.</string>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
<key>CFBundleDocumentTypes</key><array><dict>
  <key>CFBundleTypeName</key><string>Lyn Workspace</string>
  <key>CFBundleTypeRole</key><string>Editor</string>
  <key>LSHandlerRank</key><string>Owner</string>
  <key>LSItemContentTypes</key><array><string>dk.lyn.workspace</string></array>
  <key>CFBundleTypeIconSystemGenerated</key><integer>1</integer>
</dict></array>
<key>UTExportedTypeDeclarations</key><array><dict>
  <key>UTTypeIdentifier</key><string>dk.lyn.workspace</string>
  <key>UTTypeDescription</key><string>Lyn Workspace</string>
  <key>UTTypeConformsTo</key><array><string>public.plain-text</string></array>
  <key>UTTypeTagSpecification</key><dict>
    <key>public.filename-extension</key><array><string>lyn-workspace</string></array>
  </dict>
</dict></array>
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
# The interface in twelve languages: <language>.lproj from i18n/<language>.json.
python3 scripts/strings.py "$APP"
cp LICENSE "$APP/Contents/Resources/LICENSE"
if [[ -n "$IDENTITY" && "$IDENTITY" != "-" ]]; then
  codesign --force --timestamp --options runtime --entitlements scripts/Lyn.entitlements --sign "$IDENTITY" "$APP/Contents/MacOS/lyn-host"
  for library in "$APP"/Contents/Frameworks/*.dylib; do
    codesign --force --timestamp --options runtime --sign "$IDENTITY" "$library"
  done
  codesign --force --timestamp --options runtime --entitlements scripts/Lyn.entitlements --sign "$IDENTITY" "$APP"
  codesign --verify --strict --deep "$APP"
else
  IDENTITY=""
  codesign --force --deep --sign - "$APP"
fi
rm -f dist/Lyn-macOS.zip
ditto -c -k --sequesterRsrc --keepParent "$APP" dist/Lyn-macOS.zip
if [[ "$IDENTITY" == "Developer ID Application:"* && "${LYN_NOTARIZE:-1}" != 0 ]]; then
  # Which App Store Connect key notarizes: from the environment, or from the local,
  # git-ignored scripts/notary.local.env (LYN_NOTARY_KEY_ID=…, LYN_NOTARY_ISSUER=…).
  if [[ -f scripts/notary.local.env ]]; then source scripts/notary.local.env; fi
  KEY_ID="${LYN_NOTARY_KEY_ID:?set LYN_NOTARY_KEY_ID, or put it in scripts/notary.local.env}"
  xcrun notarytool submit dist/Lyn-macOS.zip --wait \
    --key "${LYN_NOTARY_KEY:-$HOME/.appstoreconnect/private_keys/AuthKey_$KEY_ID.p8}" \
    --key-id "$KEY_ID" --issuer "${LYN_NOTARY_ISSUER:?set LYN_NOTARY_ISSUER, or put it in scripts/notary.local.env}"
  xcrun stapler staple "$APP"
  spctl --assess --type execute "$APP"
  # The zip carries the stapled ticket, so it opens offline too.
  rm -f dist/Lyn-macOS.zip
  ditto -c -k --sequesterRsrc --keepParent "$APP" dist/Lyn-macOS.zip
  printf 'Notarized %s\n' "$APP"
fi
printf 'Built %s (%s)\n' "$APP" "${IDENTITY:-ad-hoc signed}"
