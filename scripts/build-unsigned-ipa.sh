#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

command -v xcrun >/dev/null || {
    echo "Xcode command-line tools are required to build an iOS app." >&2
    exit 1
}
command -v cargo >/dev/null || {
    echo "Rust and Cargo are required. Install them with rustup first." >&2
    exit 1
}

if ! rustup target list --installed | grep -Fxq "aarch64-apple-ios"; then
    rustup target add aarch64-apple-ios
fi

IPHONEOS_DEPLOYMENT_TARGET="${IPHONEOS_DEPLOYMENT_TARGET:-16.0}" \
    cargo build --release --target aarch64-apple-ios

APP_NAME="PhoneFlipper"
BUNDLE_ID="com.example.phoneflipper"
APP_ROOT="$(mktemp -d)"
APP_DIR="$APP_ROOT/Payload/$APP_NAME.app"
OUTPUT_DIR="$ROOT/dist"
OUTPUT_IPA="$OUTPUT_DIR/$APP_NAME-unsigned.ipa"
trap 'rm -rf "$APP_ROOT"' EXIT

mkdir -p "$APP_DIR" "$OUTPUT_DIR"
cp "$ROOT/target/aarch64-apple-ios/release/phone-flipper" "$APP_DIR/phone-flipper"
cat > "$APP_DIR/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>ru</string>
    <key>CFBundleDisplayName</key>
    <string>Телефонный флип</string>
    <key>CFBundleExecutable</key>
    <string>phone-flipper</string>
    <key>CFBundleIdentifier</key>
    <string>$BUNDLE_ID</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleSupportedPlatforms</key>
    <array>
        <string>iPhoneOS</string>
    </array>
    <key>CFBundleShortVersionString</key>
    <string>1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSRequiresIPhoneOS</key>
    <true/>
    <key>MinimumOSVersion</key>
    <string>16.0</string>
    <key>UIDeviceFamily</key>
    <array>
        <integer>1</integer>
        <integer>2</integer>
    </array>
    <key>UIRequiredDeviceCapabilities</key>
    <array>
        <string>arm64</string>
    </array>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationPortraitUpsideDown</string>
    </array>
</dict>
</plist>
EOF

rm -f "$OUTPUT_IPA"
ditto -c -k --sequesterRsrc --keepParent "$APP_ROOT/Payload" "$OUTPUT_IPA"
echo "Created unsigned IPA: $OUTPUT_IPA"
