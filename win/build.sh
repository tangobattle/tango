#!/bin/bash
set -euo pipefail

# Under Git Bash on Windows, /usr/bin/link.exe (an MSYS coreutil, not
# the MSVC linker) precedes MSVC's link.exe on PATH and rustc ends up
# invoking the wrong one. Promote MSVC's bin dir (located via cl.exe,
# which msvc-dev-cmd has put on PATH) to the front.
if command -v cl.exe >/dev/null 2>&1; then
    msvc_bin=$(dirname "$(command -v cl.exe)")
    export PATH="$msvc_bin:$PATH"
fi

# openssl-src (pulled in by datachannel-sys's vendored feature) builds
# OpenSSL from source via OpenSSL's Configure perl script, which needs
# modules (Locale::Maketext::Simple, etc.) that Git Bash's minimal MSYS
# perl doesn't ship. Strawberry Perl (preinstalled on the windows-2022
# runner) has them; promote it to the front of PATH.
if [ -d "/c/Strawberry/perl/bin" ]; then
    export PATH="/c/Strawberry/perl/bin:$PATH"
fi

# Cleanup.
function cleanup {
    rm -rf Tango.iconset tango_win_workdir
}
trap cleanup EXIT
cleanup

# Create icon. `resource.rc` (which references icon.ico) is rendered by
# tango's build.rs, which only embeds the resource when icon.ico exists,
# so the icon must be in place before `cargo build` below.
mkdir Tango.iconset
magick tango/src/icon.png -resize 16x16 -depth 32 Tango.iconset/icon_16x16.png
magick tango/src/icon.png -resize 32x32 -depth 32 Tango.iconset/icon_32x32.png
magick tango/src/icon.png -resize 128x128 -depth 32 Tango.iconset/icon_128x128.png
magick tango/src/icon.png -resize 256x256 -depth 32 Tango.iconset/icon_256x256.png
magick Tango.iconset/*.png tango/icon.ico
rm -rf Tango.iconset

# Build Windows binaries. MSVC target — statically links the MSVC
# runtime so no mingw DLL bundling is needed.
cargo build --bin tango --features gamesupport-all --profile release-dist --target x86_64-pc-windows-msvc

# Assemble the app.
mkdir -p tango_win_workdir/app
pushd tango_win_workdir/app

cp ../../target/x86_64-pc-windows-msvc/release-dist/tango.exe .

angle_zip_url="https://github.com/google/gfbuild-angle/releases/download/github%2Fgoogle%2Fgfbuild-angle%2Ff810e998993290f049bbdad4fae975e4867100ad/gfbuild-angle-f810e998993290f049bbdad4fae975e4867100ad-Windows_x64_Release.zip"
curl -L -o angle.zip "${angle_zip_url}"
# Python rather than unzip, which the windows-2022 runner image no longer has.
python3 -m zipfile -e angle.zip angle
mv angle/lib/libEGL.dll angle/lib/libGLESv2.dll .
rm -r angle angle.zip

ffmpeg_version="8.1.2"
curl -L -o ffmpeg.exe "https://github.com/tangobattle/ffmpeg-build/releases/download/ffmpeg-${ffmpeg_version}/ffmpeg-windows-x86_64.exe"
popd

# Build the installer, and the update package and feed the installed app
# downloads.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
vpk pack --packId net.n1gp.Tango --packVersion "$version" --packTitle Tango --packAuthors "The Tango Developers" \
    --packDir tango_win_workdir/app --mainExe tango.exe --icon tango/icon.ico \
    --channel win-x64 --runtime win-x64 --noPortable --outputDir tango_win_workdir/releases
mkdir -p dist
# The package goes up as tango-<version>-<channel>-full.nupkg, and the feed
# says so. (Velopack only finds packages whose names end in -full.nupkg.)
mv "tango_win_workdir/releases/net.n1gp.Tango-${version}-win-x64-full.nupkg" "dist/tango-${version}-win-x64-full.nupkg"
sed 's/"net\.n1gp\.Tango-/"tango-/g' tango_win_workdir/releases/releases.win-x64.json >dist/releases.win-x64.json
# Installed copies from before Velopack look for this file name and run
# it, and the website links it.
mv tango_win_workdir/releases/*-Setup.exe dist/tango-x86_64-windows.exe
# Publish the standalone PDB as a release asset so crash-log
# `module+offset` frames resolve offline (release-dist builds with
# debug = 1).
cp target/x86_64-pc-windows-msvc/release-dist/tango.pdb "dist/tango-x86_64-windows.pdb"
rm -rf tango_win_workdir
