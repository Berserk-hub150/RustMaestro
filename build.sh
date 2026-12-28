#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --locked
app=dist/RustMaestro.app
mkdir -p "$app/Contents/"{MacOS,Resources}
cp target/release/rustmaestro "$app/Contents/Resources/"
swiftc -swift-version 5 -parse-as-library -O -target "$(uname -m)-apple-macosx14.0" mac/App.swift -o "$app/Contents/MacOS/RustMaestro"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleName</key><string>RustMaestro</string>
<key>CFBundleIdentifier</key><string>dev.macrustlabs.rustmaestro</string>
<key>CFBundleExecutable</key><string>RustMaestro</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>LSMinimumSystemVersion</key><string>14.0</string>
<key>NSAppleEventsUsageDescription</key><string>Run the desktop action you selected.</string>
<key>NSBluetoothAlwaysUsageDescription</key><string>Manage your paired accessories.</string>
</dict></plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - "$app/Contents/Resources/rustmaestro"
codesign --force --sign - "$app"
codesign --verify --deep "$app"
