#!/usr/bin/env bash
# Tango for iOS: dist/tango-ios.ipa, for a device, unsigned: AltStore and
# the like sign it with the player's own Apple ID as they install it. Or,
# with `ios/build.sh simulator`, dist/ios-simulator/Tango.app, for this
# Mac's Simulator.
#
# Needs Xcode, CMake and ImageMagick. PROFILE is cargo's (release-dist).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "${1:-device}" in
device) target=aarch64-apple-ios platform=iPhoneOS ;;
simulator) target=aarch64-apple-ios-sim platform=iPhoneSimulator ;;
*)
    echo "usage: ios/build.sh [device|simulator]" >&2
    exit 1
    ;;
esac
profile="${PROFILE:-release-dist}"
# The oldest iOS it runs on; the C the emulators and the network library
# are is compiled for it too.
export IPHONEOS_DEPLOYMENT_TARGET=15.0

cargo build --bin tango --features gamesupport-all --target "$target" --profile "$profile"

work="$PWD/target/ios"
app="$work/Payload/Tango.app"
rm -rf "$work"
mkdir -p "$app" dist
cp "${CARGO_TARGET_DIR:-target}/$target/$profile/tango" "$app/tango"
strip -x "$app/tango" 2>/dev/null

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
sed -e "s/@VERSION@/$version/" -e "s/@PLATFORM@/$platform/" -e "s/@MINIMUM_OS@/$IPHONEOS_DEPLOYMENT_TARGET/" \
    ios/Info.plist >"$app/Info.plist"
plutil -convert binary1 "$app/Info.plist"
printf 'APPL????' >"$app/PkgInfo"
cp LICENSE "$app/LICENSE"

# The icons at the sizes Info.plist names, on the app's own dark: iOS has no
# see-through ones, and rounds the corners itself.
icon() {
    magick tango/src/icon.png -resize "$(($1 * 84 / 100))x" -background '#0e1011' -gravity center -extent "$1x$1" \
        -alpha remove -alpha off "PNG24:$app/$2.png"
}
icon 120 'AppIcon60x60@2x'
icon 180 'AppIcon60x60@3x'
icon 152 'AppIcon76x76@2x~ipad'
icon 167 'AppIcon83.5x83.5@2x~ipad'

if [ "$platform" = iPhoneSimulator ]; then
    codesign --force --sign - --timestamp=none "$app"
    rm -rf dist/ios-simulator
    mkdir dist/ios-simulator
    mv "$app" dist/ios-simulator/
else
    rm -f dist/tango-ios.ipa
    (cd "$work" && zip -qrX "$OLDPWD/dist/tango-ios.ipa" Payload)
fi
rm -rf "$work"
