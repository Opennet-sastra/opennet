#!/usr/bin/env bash
# Turn the Gradle project that `dx build --android --release` generated into a
# real release APK, zip-aligned and unsigned (the caller signs it).
#
#   dx build --android --release --target aarch64-linux-android
#   tools/android-release.sh dist/opennet.apk
#
# Why: dx 0.7.10 runs Gradle's *debug* build unless a keystore is configured in
# Dioxus.toml (debuggable app, no R8), always writes the Dioxus template
# launcher icon (its `icon` setting is ignored on Android) and fixes
# versionCode at 1. This script fixes all three in the generated project and
# re-runs Gradle:
#   1. copies our launcher icons from android/res/ over dx's,
#   2. sets versionCode from Cargo.toml (major*10000 + minor*100 + patch,
#      then four digits: 9999, or OPENNET_BUILD_NUMBER for a test build. So a
#      test build is newer than the last version and older than its own),
#   3. declares the background receivers and job service (android/MainActivity.kt,
#      src/background/), which dx has no setting for,
#   4. runs `assembleRelease`: R8 with wry's and our keep rules, not debuggable,
#   5. zip-aligns the result into the given path.
#
# With --play it makes the Google Play bundle instead (docs/google-play.md):
#
#   tools/android-release.sh --play dist/opennet.aab
#
# What Play needs beyond the APK: a target API level it accepts (the APK stays
# on dx's default), a CameraX whose library supports 16 KB pages, only the CPU
# the Rust library is built for (else Play offers the app to phones where it
# can't start), and `bundleRelease`. R8's mapping lands next to the bundle as
# <name>.mapping.txt. tools/play-bundle.sh signs and checks the bundle.
# The Rust library is not rebuilt: Gradle packs the .so dx already built.
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "android-release: $*" >&2; exit 1; }
# Google Play raises the lowest target every August: change it here.
PLAY_SDK=36
PLAY_AGP=8.13.0     # first to know SDK 36: 8.9.1
PLAY_CAMERAX=1.4.2  # 16 KB pages; needs compileSdk 35+

play=false
if [[ "${1:-}" == --play ]]; then play=true; shift; fi
out="${1:-}"
[[ -n "$out" ]] || die "usage: tools/android-release.sh [--play] <out.apk|out.aab>"
[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"

gradlew=$(find target/dx -path '*/release/android/*' -name gradlew -type f 2>/dev/null | head -1)
[[ -n "$gradlew" ]] || die "no Gradle project under target/dx: run dx build --android --release first"
root=$(dirname "$gradlew")
res="$root/app/src/main/res"
gradle_file="$root/app/build.gradle.kts"
[[ -d "$res" && -f "$gradle_file" ]] || die "unexpected Gradle project layout in $root"

# 1 and 3. Icons, background components and home-screen widgets.
bash tools/android-stage.sh "$root"

# 2. versionCode.
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
IFS=. read -r major minor patch <<<"$version"
[[ "$major" =~ ^[0-9]+$ && "$minor" =~ ^[0-9]+$ && "$patch" =~ ^[0-9]+$ ]] || die "version $version is not X.Y.Z"
((minor < 100 && patch < 100)) || die "minor and patch must stay below 100 for versionCode"
build="${OPENNET_BUILD_NUMBER:-9999}"
[[ "$build" =~ ^[1-9][0-9]{0,3}$ ]] || die "OPENNET_BUILD_NUMBER must be 1 to 9999"
code=$(((major * 10000 + minor * 100 + patch) * 10000 + build))
sed -i -E "s/^([[:space:]]*versionCode = )[0-9]+$/\1$code/" "$gradle_file"
grep -qE "^[[:space:]]*versionCode = $code$" "$gradle_file" || die "could not set versionCode in $gradle_file"

if $play; then
    # Edits a generated file and fails if dx's template no longer has the line.
    set_line() { # <file> <sed -E pattern> <replacement> <text that must be there>
        sed -i -E "s|$2|$3|" "$1"
        grep -qF -- "$4" "$1" || die "could not set '$4' in $1 (did dx's template change?)"
    }
    set_line "$gradle_file" 'compileSdk = [0-9]+' "compileSdk = $PLAY_SDK" "compileSdk = $PLAY_SDK"
    set_line "$gradle_file" 'targetSdk = [0-9]+' "targetSdk = $PLAY_SDK" "targetSdk = $PLAY_SDK"
    set_line "$root/build.gradle.kts" 'com.android.tools.build:gradle:[0-9.]+' \
        "com.android.tools.build:gradle:$PLAY_AGP" "com.android.tools.build:gradle:$PLAY_AGP"
    set_line "$gradle_file" '(androidx\.camera:camera-[a-z0-9]+):[0-9.]+' "\\1:$PLAY_CAMERAX" \
        "androidx.camera:camera-view:$PLAY_CAMERAX"
    abi='ndk { abiFilters += "arm64-v8a" }'
    grep -qF "$abi" "$gradle_file" ||
        set_line "$gradle_file" '^([[:space:]]*)(versionCode = .*)$' "\\1\\2\n\\1$abi" "$abi"
    # Apps targeting Android 16 no longer get the back key; wry and the app's
    # own navigation work with it, so keep it.
    manifest="$root/app/src/main/AndroidManifest.xml"
    grep -q 'enableOnBackInvokedCallback' "$manifest" ||
        set_line "$manifest" '<application ' '<application android:enableOnBackInvokedCallback="false" ' \
            'enableOnBackInvokedCallback="false"'

    (cd "$root" && chmod +x gradlew && ./gradlew --no-daemon --quiet bundleRelease)
    aab="$root/app/build/outputs/bundle/release/app-release.aab"
    mapping="$root/app/build/outputs/mapping/release/mapping.txt"
    [[ -f "$aab" && -f "$mapping" ]] || die "Gradle produced no bundle or no R8 mapping"
    mkdir -p "$(dirname "$out")"
    cp "$aab" "$out"
    cp "$mapping" "${out%.aab}.mapping.txt"
    echo "android-release: $out (version $version, versionCode $code, unsigned)"
    exit 0
fi

# 4. Release build.
(cd "$root" && chmod +x gradlew && ./gradlew --no-daemon --quiet assembleRelease)
apk="$root/app/build/outputs/apk/release/app-release-unsigned.apk"
[[ -f "$apk" ]] || die "Gradle produced no $apk"

# 5. Align (apksigner needs it before signing).
zipalign=$(ls -d "$ANDROID_HOME"/build-tools/*/zipalign | sort -V | tail -1)
mkdir -p "$(dirname "$out")"
"$zipalign" -p -f 4 "$apk" "$out"
echo "android-release: $out (version $version, versionCode $code, unsigned)"
