#!/usr/bin/env bash
# Tango for Android 8 and later, on arm64: dist/tango-android.apk.
#
# ANDROID_HOME       the SDK, with platforms;android-36 and build-tools
# ANDROID_NDK_HOME   the NDK, whose clang compiles the emulators
# JAVA_HOME          a JDK 17 or later, for Gradle
# TANGO_ANDROID_KEYSTORE, TANGO_ANDROID_KEYSTORE_PASSWORD, TANGO_ANDROID_KEY_ALIAS
#                    the key to sign with; else a debug key, made once in
#                    target/android. (An APK signed with one key doesn't
#                    install over one signed with another.)
# PROFILE            cargo's (release-dist)
#
# Also needs CMake and ImageMagick.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
: "${ANDROID_HOME:?the Android SDK}" "${ANDROID_NDK_HOME:?the Android NDK}" "${JAVA_HOME:?a JDK 17 or later}"
export ANDROID_HOME ANDROID_NDK_HOME

profile="${PROFILE:-release-dist}"
# As build.gradle.kts's minSdk.
api=26
llvm=$(echo "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*)
export CC_aarch64_linux_android="$llvm/bin/aarch64-linux-android$api-clang"
export CXX_aarch64_linux_android="$llvm/bin/aarch64-linux-android$api-clang++"
export AR_aarch64_linux_android="$llvm/bin/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CMAKE_TOOLCHAIN_FILE_aarch64_linux_android="$PWD/android/toolchain.cmake"

# The app's library, as one Android loads.
messages=$(cargo rustc -p tango --lib --crate-type cdylib --features gamesupport-all \
    --target aarch64-linux-android --profile "$profile" --message-format=json-render-diagnostics)
library=$(grep -o '"[^"]*/libtango\.so"' <<<"$messages" | tail -n 1 | tr -d '"')
# (anypad's Kotlin, kickup's and tayne's are in their source, wherever cargo keeps that.)
anypad=$(sed -n 's|.*"manifest_path":"\([^"]*/anypad[^"]*\)/Cargo\.toml".*|\1|p' <<<"$messages" | head -n 1)/android
[ -f "$anypad/anypad/Gamepads.kt" ] || { echo "anypad's Kotlin isn't in $anypad" >&2; exit 1; }
kickup=$(sed -n 's|.*"manifest_path":"\([^"]*/kickup[^"]*\)/Cargo\.toml".*|\1|p' <<<"$messages" | head -n 1)/android
[ -f "$kickup/kickup/Kickup.kt" ] || { echo "kickup's Kotlin isn't in $kickup" >&2; exit 1; }
tayne=$(sed -n 's|.*"manifest_path":"\([^"]*/tayne[^"]*\)/Cargo\.toml".*"name":"tayne".*|\1|p' <<<"$messages" | head -n 1)/android
[ -f "$tayne/tayne/Files.kt" ] || { echo "tayne's Kotlin isn't in $tayne" >&2; exit 1; }

out="$PWD/target/android"
rm -rf "$out/jniLibs" "$out/assets" "$out/res" "$out/gradle/outputs"
mkdir -p "$out/jniLibs/arm64-v8a" "$out/assets" "$out/res/mipmap-xxxhdpi" dist
"$llvm/bin/llvm-strip" --strip-unneeded -o "$out/jniLibs/arm64-v8a/libtango.so" "$library"
# (The emulators' C++ library: Android has none for apps.)
"$llvm/bin/llvm-strip" --strip-unneeded -o "$out/jniLibs/arm64-v8a/libc++_shared.so" \
    "$llvm/sysroot/usr/lib/aarch64-linux-android/libc++_shared.so"
cp LICENSE "$out/assets/LICENSE"
magick tango/src/icon.png -resize 215x -background '#0e1011' -gravity center -extent 256x256 \
    -alpha remove -alpha off "PNG24:$out/res/mipmap-xxxhdpi/ic_launcher.png"

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' tango/Cargo.toml | head -n 1)
IFS=. read -r major minor patch <<<"${version%%-*}"
code=$((major * 1000000 + minor * 1000 + patch))

if [ -n "${TANGO_ANDROID_KEYSTORE:-}" ]; then
    keystore="$TANGO_ANDROID_KEYSTORE"
    password="${TANGO_ANDROID_KEYSTORE_PASSWORD:?}"
    alias="${TANGO_ANDROID_KEY_ALIAS:?}"
else
    keystore="$out/debug.keystore" password=android alias=tango-debug
    [ -f "$keystore" ] || "$JAVA_HOME/bin/keytool" -genkeypair -keystore "$keystore" -storepass "$password" \
        -alias "$alias" -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Tango debug" >/dev/null
fi

# (By the environment: a command line's arguments are anyone's to read.)
export ORG_GRADLE_PROJECT_tango_keystorePassword="$password"
android/gradlew --project-dir android --project-cache-dir "$out/gradle-cache" --quiet assembleRelease \
    -Pkotlin.project.persistent.dir="$out/kotlin" -Ptango.out="$out" -Ptango.version="$version" \
    -Ptango.versionCode="$code" -Ptango.anypad="$anypad" -Ptango.kickup="$kickup" -Ptango.tayne="$tayne" \
    -Ptango.keystore="$keystore" -Ptango.keyAlias="$alias"
cp "$out"/gradle/outputs/apk/release/*-release.apk dist/tango-android.apk
