#!/bin/bash
set -euo pipefail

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

# Build macOS binaries.
cargo build --bin tango --features gamesupport-all --target=aarch64-apple-darwin --profile release-dist
cargo build --bin tango --features gamesupport-all --target=x86_64-apple-darwin --profile release-dist
lipo -create target/{aarch64-apple-darwin,x86_64-apple-darwin}/release-dist/tango -output Tango.app/Contents/MacOS/tango

ffmpeg_version="8.1.2"

mkdir -p tango_macos_workdir
wget -O tango_macos_workdir/ffmpeg-arm64 "https://github.com/tangobattle/ffmpeg-build/releases/download/ffmpeg-${ffmpeg_version}/ffmpeg-macos-arm64"
wget -O tango_macos_workdir/ffmpeg-x64 "https://github.com/tangobattle/ffmpeg-build/releases/download/ffmpeg-${ffmpeg_version}/ffmpeg-macos-x86_64"
lipo -create tango_macos_workdir/ffmpeg-{arm64,x64} -output Tango.app/Contents/MacOS/ffmpeg
chmod a+x Tango.app/Contents/MacOS/ffmpeg

# Package the update the installed app downloads, and its feed.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
vpk pack --packId net.n1gp.Tango --packVersion "$version" --packTitle Tango --packAuthors "The Tango Developers" \
    --packDir Tango.app --mainExe tango --icon Tango.app/Contents/Resources/Tango.icns \
    --channel macos-universal --noInst --outputDir tango_macos_workdir/releases
mkdir -p dist
# The package goes up as tango-<version>-<channel>-full.nupkg, and the feed
# says so. (Velopack only finds packages whose names end in -full.nupkg.)
mv "tango_macos_workdir/releases/net.n1gp.Tango-${version}-macos-universal-full.nupkg" "dist/tango-${version}-macos-universal-full.nupkg"
sed 's/"net\.n1gp\.Tango-/"tango-/g' tango_macos_workdir/releases/releases.macos-universal.json >dist/releases.macos-universal.json

# Build the disk image, from the app as Velopack packaged it: its updater
# is in the bundle. Installed copies from before Velopack look for this
# file name, and so does the website.
rm -rf Tango.app
ditto -x -k tango_macos_workdir/releases/net.n1gp.Tango-macos-universal-Portable.zip .
python3 -m dmgbuild -s "$(dirname "${BASH_SOURCE[0]}")/dmgbuild.settings.py" Tango dist/tango-macos.dmg
rm -rf tango_macos_workdir
