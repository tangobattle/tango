#!/bin/bash
# Build and package Tango for Macs with one kind of processor:
#
#   macos/build.sh arm64    Apple silicon
#   macos/build.sh x64      Intel
#
# And, from those two's programs, the update that moves an app from the
# universal package (all there was up to 5.2.1) to its processor's. Such an
# app only looks on that package's channel; this one looks on its
# processor's from then on.
#
#   macos/build.sh universal PROGRAM PROGRAM
set -euo pipefail

arch=${1:?the processor: arm64, x64 or universal}
channel=macos-${arch}
case "$arch" in
arm64) target=aarch64-apple-darwin runtime=(--runtime osx-arm64) ;;
x64) target=x86_64-apple-darwin runtime=(--runtime osx-x64) ;;
universal) runtime=() ;;
*)
    echo "no such processor: $arch" >&2
    exit 1
    ;;
esac

# Cleanup.
function cleanup {
    rm -rf Tango.iconset Tango.app tango_macos_workdir
}
trap cleanup EXIT
cleanup

# Create directory structure.
mkdir Tango.app{,/Contents{,/{MacOS,Resources}}}

# Generate an appropriate Info.plist.
tools/mako_generate.py "$(dirname "${BASH_SOURCE[0]}")/Info.plist.mako" >Tango.app/Contents/Info.plist

# Create icon.
mkdir Tango.iconset
sips -z 16 16 tango/src/icon.png --out Tango.iconset/icon_16x16.png
sips -z 32 32 tango/src/icon.png --out Tango.iconset/icon_16x16@2x.png
sips -z 32 32 tango/src/icon.png --out Tango.iconset/icon_32x32.png
sips -z 64 64 tango/src/icon.png --out Tango.iconset/icon_32x32@2x.png
sips -z 128 128 tango/src/icon.png --out Tango.iconset/icon_128x128.png
sips -z 256 256 tango/src/icon.png --out Tango.iconset/icon_128x128@2x.png
sips -z 256 256 tango/src/icon.png --out Tango.iconset/icon_256x256.png
sips -z 512 512 tango/src/icon.png --out Tango.iconset/icon_256x256@2x.png
sips -z 512 512 tango/src/icon.png --out Tango.iconset/icon_512x512.png
sips -z 1024 1024 tango/src/icon.png --out Tango.iconset/icon_512x512@2x.png
iconutil -c icns Tango.iconset --output Tango.app/Contents/Resources/Tango.icns
rm -rf Tango.iconset

# Build the program, or join the two.
if [ "$arch" = universal ]; then
    lipo -create "$2" "$3" -output Tango.app/Contents/MacOS/tango
    chmod +x Tango.app/Contents/MacOS/tango
else
    cargo build --bin tango --features gamesupport-all --target="$target" --profile release-dist
    # (Apple silicon runs no program without a signature. The linker's will
    # do, and is there on an Intel Mac too.)
    [ "$arch" = x64 ] || codesign --verify "target/${target}/release-dist/tango"
    cp "target/${target}/release-dist/tango" Tango.app/Contents/MacOS/tango
fi

# Package the update the installed app downloads, and its feed.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
vpk pack --packId net.n1gp.Tango --packVersion "$version" --packTitle Tango --packAuthors "The Tango Developers" \
    --packDir Tango.app --mainExe tango --icon Tango.app/Contents/Resources/Tango.icns \
    --channel "$channel" ${runtime[@]+"${runtime[@]}"} --noInst --outputDir tango_macos_workdir/releases
mkdir -p dist
# The package goes up as tango-<version>-<channel>-full.nupkg, and the feed
# says so. (Velopack only finds packages whose names end in -full.nupkg.)
mv "tango_macos_workdir/releases/net.n1gp.Tango-${version}-${channel}-full.nupkg" "dist/tango-${version}-${channel}-full.nupkg"
sed 's/"net\.n1gp\.Tango-/"tango-/g' "tango_macos_workdir/releases/releases.${channel}.json" >"dist/releases.${channel}.json"

# (Nobody downloads the universal one any more.)
[ "$arch" != universal ] || exit 0

# Build the disk image, from the app as Velopack packaged it: its updater
# is in the bundle. (The website goes by this name.)
rm -rf Tango.app
ditto -x -k "tango_macos_workdir/releases/net.n1gp.Tango-${channel}-Portable.zip" .
python3 -m dmgbuild -s "$(dirname "${BASH_SOURCE[0]}")/dmgbuild.settings.py" Tango "dist/tango-${channel}.dmg"
rm -rf tango_macos_workdir
