#!/usr/bin/env bash
# Tango for iOS: dist/tango-ios.ipa, for a device, unsigned: AltStore and
# the like sign it with the player's own Apple ID as they install it. Or,
# with `ios/build.sh simulator`, dist/ios-simulator/Tango.app, for this
# Mac's Simulator.
#
# Needs Xcode and CMake. PROFILE is cargo's (release-dist).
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
# The oldest iOS it runs on; the emulators' C and C++ is compiled for it too.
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

cp ios/icons/*.png "$app/"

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
