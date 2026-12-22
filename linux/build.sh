#!/usr/bin/env bash
set -euo pipefail

cleanup() {
    rm -rf tango_linux_workdir
}
trap cleanup EXIT
cleanup

# Build Linux binaries.
target_arch="x86_64"
cargo build --bin tango --features gamesupport-all --target="${target_arch}-unknown-linux-gnu" --profile release-dist

# Assemble AppImage stuff. Velopack takes a folder named .AppDir as it
# is, and adds its updater beside the binary in usr/bin.
appdir=tango_linux_workdir/Tango.AppDir
mkdir -p "${appdir}/usr/bin"
cp tango/src/icon.png "${appdir}/tango.png"
cp tango/src/icon.png "${appdir}/.DirIcon"
cp linux/AppRun "${appdir}/AppRun"
cp linux/tango.desktop "${appdir}/tango.desktop"
cp "target/${target_arch}-unknown-linux-gnu/release-dist/tango" "${appdir}/usr/bin/tango"

# Split the DWARF (release-dist builds with debug = 1) out of the
# shipped binary into a sidecar release asset — the ELF analogue of
# the Windows .pdb — so users don't download line tables with every
# update but crash-log module+offset frames still resolve offline.
mkdir -p dist
objcopy --only-keep-debug "${appdir}/usr/bin/tango" "dist/tango-${target_arch}-linux.debug"
objcopy --strip-debug --add-gnu-debuglink="dist/tango-${target_arch}-linux.debug" "${appdir}/usr/bin/tango"

# Bundle ffmpeg.
ffmpeg_version="8.1.2"

wget "https://github.com/tangobattle/ffmpeg-build/releases/download/ffmpeg-${ffmpeg_version}/ffmpeg-linux-x86_64" -O "${appdir}/usr/bin/ffmpeg"
chmod a+x "${appdir}/usr/bin/ffmpeg"

# Build the AppImage, and the update package and feed the installed app
# downloads. vpk defaults to gzip squashfs; xz roughly halves the
# download for a modest first-access decompression cost (blocks land in
# the page cache after that), and the AppImage runtime decompresses it
# natively.
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
vpk pack --packId net.n1gp.Tango --packVersion "$version" --packTitle Tango --packAuthors "The Tango Developers" \
    --packDir "$appdir" --mainExe tango --icon tango/src/icon.png --compression xz \
    --channel linux-x64 --runtime linux-x64 --outputDir tango_linux_workdir/releases
# The package goes up as tango-<version>-<channel>-full.nupkg, and the feed
# says so. (Velopack only finds packages whose names end in -full.nupkg.)
mv "tango_linux_workdir/releases/net.n1gp.Tango-${version}-linux-x64-full.nupkg" "dist/tango-${version}-linux-x64-full.nupkg"
sed 's/"net\.n1gp\.Tango-/"tango-/g' tango_linux_workdir/releases/releases.linux-x64.json >dist/releases.linux-x64.json
# Installed copies from before Velopack look for this file name, and so
# does the website.
mv tango_linux_workdir/releases/*.AppImage "dist/tango-${target_arch}-linux.AppImage"
rm -rf tango_linux_workdir
