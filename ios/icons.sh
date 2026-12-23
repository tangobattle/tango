#!/bin/bash
# Makes ios/icons from the app's icon, at the sizes Info.plist names, on the
# app's own dark: iOS has no see-through ones, and rounds the corners itself.
# Run it when tango/src/icon.png changes (needs ImageMagick, which the release
# runner would have to compile first).
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p ios/icons
icon() {
    magick tango/src/icon.png -resize "$(($1 * 84 / 100))x" -background '#0e1011' -gravity center -extent "$1x$1" \
        -alpha remove -alpha off -strip "PNG24:ios/icons/$2.png"
}
icon 120 'AppIcon60x60@2x'
icon 180 'AppIcon60x60@3x'
icon 152 'AppIcon76x76@2x~ipad'
icon 167 'AppIcon83.5x83.5@2x~ipad'
