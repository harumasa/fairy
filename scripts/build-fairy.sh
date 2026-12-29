#!/bin/sh
# Builds Fairy.app for this Mac: Hex's scripts/build-app.sh without the parts
# that need Xcode or a Developer ID. Prints where the app is.
# Signed with a certificate made on this Mac, so permissions outlive a build.
# FAIRY_RELEASE=1 makes the app `scripts/release.sh` publishes: it updates itself.
set -eu

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
. "$root/scripts/macos-signing.sh"
version=$(hex_version "$root")
build_number=$(hex_build_number "$version")
bundle_id=app.fairy.Fairy
bundle="$root/target/app/Fairy.app"
contents="$bundle/Contents"
plist="$contents/Info.plist"

export MACOSX_DEPLOYMENT_TARGET=15.0 HEX_LOCAL_BUILD=1
[ "${FAIRY_RELEASE:-}" != 1 ] || export HEX_LOCAL_BUILD=0 HEX_BUILD_CHANNEL=stable
SCRAWL_HELPER_PLIST="$root/packaging/macos/scrawl-helper-Info.plist" \
  cargo build --locked --release --manifest-path "$root/Cargo.toml" >&2

rm -rf "$bundle"
mkdir -p "$contents/MacOS" "$contents/Resources" "$contents/Library"
cp "$root/target/release/hex" "$contents/MacOS/fairy"
cp "$root/target/release/scrawl-helper" "$contents/MacOS/scrawl-helper"
cp "$root/LICENSE" "$root/THIRD_PARTY_NOTICES.md" "$root/NOTICE" "$contents/Resources/"
cp "$root/assets/fairy/Fairy.icns" "$contents/Resources/"
HEX_VERSION="$version" HEX_BUILD_NUMBER="$build_number" HEX_SKIP_INSTALL_SCRIPT=1 \
  "$root/scripts/build-hex-microphone-driver.sh" "$contents/Library" >&2

# Every text a person reads says Fairy; the ids below are set one by one.
sed -E 's/(<string>)Hex( |<)/\1Fairy\2/g' "$root/app/Info.plist" > "$plist"
set_value() { plutil -replace "$1" -string "$2" "$plist"; }
set_value CFBundleShortVersionString "$version"
set_value CFBundleVersion "$build_number"
set_value CFBundleIdentifier "$bundle_id"
set_value CFBundleExecutable fairy
set_value CFBundleIconFile Fairy
set_value CFBundleURLTypes.0.CFBundleURLName "$bundle_id"
set_value CFBundleURLTypes.0.CFBundleURLSchemes.0 fairy
set_value NSCameraUsageDescription "Fairy uses your camera when you add it to a screen recording. Camera access also lets Fairy mirror and record a connected iPhone's screen."
plutil -remove CFBundleIconName "$plist"
plutil -remove SUPublicEDKey "$plist"
# Annotations are Hex's file type. Fairy opens them and leaves the type to Hex.
/usr/libexec/PlistBuddy -c "Copy :UTExportedTypeDeclarations :UTImportedTypeDeclarations" \
  -c "Delete :UTExportedTypeDeclarations" "$plist"
plutil -lint "$plist" >&2

identity=$("$root/scripts/fairy-identity.sh")
sign() {
  codesign --force --sign "$identity" --keychain "$HOME/Library/Keychains/fairy-signing.keychain-db" "$@"
}
sign "$contents/Library/HexMicrophone.driver"
sign --identifier "$bundle_id.scrawl-helper" "$contents/MacOS/scrawl-helper"
sign --entitlements "$root/.github/release/hex.entitlements" "$bundle"
codesign --verify --deep --strict "$bundle"
echo "$bundle"
