#!/bin/sh
# Builds Silentium.app from a release build, for macOS.
#
#   scripts/bundle-macos.sh            builds target/release/bundle/Silentium.app
#   scripts/bundle-macos.sh --install  ...and copies it to /Applications
#
# Everything the app draws (fonts, icons) is embedded in the binary, so the
# bundle is the binary, its Info.plist and the icon. It is signed ad hoc: it
# runs on the machine that built it, not on others without Gatekeeper's leave.

set -eu

cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
app=target/release/bundle/Silentium.app

cargo build --release

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/silentium "$app/Contents/MacOS/silentium"
cp ../../packages/brand/icon/Silentium.icns "$app/Contents/Resources/Silentium.icns"

cat > "$app/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Silentium</string>
  <key>CFBundleDisplayName</key>
  <string>Silentium</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.viincnt.silentium</string>
  <key>CFBundleExecutable</key>
  <string>silentium</string>
  <key>CFBundleIconFile</key>
  <string>Silentium</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>$version</string>
  <key>CFBundleVersion</key>
  <string>$version</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.developer-tools</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key>
  <true/>
</dict>
</plist>
EOF

codesign --force --sign - "$app"
echo "built $app ($version)"

if [ "${1:-}" = "--install" ]; then
  rm -rf /Applications/Silentium.app
  cp -R "$app" /Applications/Silentium.app
  echo "installed /Applications/Silentium.app"
fi
