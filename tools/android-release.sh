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
#   2. sets versionCode from Cargo.toml (major*10000 + minor*100 + patch),
#   3. declares the background receivers and job service (android/MainActivity.kt,
#      src/background/), which dx has no setting for,
#   4. runs `assembleRelease`: R8 with wry's and our keep rules, not debuggable,
#   5. zip-aligns the result into the given path.
# The Rust library is not rebuilt: Gradle packs the .so dx already built.
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "android-release: $*" >&2; exit 1; }
out="${1:-}"
[[ -n "$out" ]] || die "usage: tools/android-release.sh <out.apk>"
[[ -n "${ANDROID_HOME:-}" ]] || die "ANDROID_HOME is not set"

gradlew=$(find target/dx -path '*/release/android/*' -name gradlew -type f 2>/dev/null | head -1)
[[ -n "$gradlew" ]] || die "no Gradle project under target/dx: run dx build --android --release first"
root=$(dirname "$gradlew")
res="$root/app/src/main/res"
gradle_file="$root/app/build.gradle.kts"
[[ -d "$res" && -f "$gradle_file" ]] || die "unexpected Gradle project layout in $root"

# 1. Launcher icons.
cp -R android/res/. "$res/"

# 2. versionCode.
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
IFS=. read -r major minor patch <<<"$version"
[[ "$major" =~ ^[0-9]+$ && "$minor" =~ ^[0-9]+$ && "$patch" =~ ^[0-9]+$ ]] || die "version $version is not X.Y.Z"
((minor < 100 && patch < 100)) || die "minor and patch must stay below 100 for versionCode"
code=$((major * 10000 + minor * 100 + patch))
sed -i -E "s/^([[:space:]]*versionCode = )[0-9]+$/\1$code/" "$gradle_file"
grep -qE "^[[:space:]]*versionCode = $code$" "$gradle_file" || die "could not set versionCode in $gradle_file"

# 3. Background components, inside <application>.
manifest="$root/app/src/main/AndroidManifest.xml"
[[ -f "$manifest" ]] || die "no $manifest"
if ! grep -q 'dev.dioxus.main.BgJobService' "$manifest"; then
    components='        <receiver android:name="dev.dioxus.main.BgReceiver" android:exported="false">\
            <intent-filter>\
                <action android:name="android.intent.action.BOOT_COMPLETED" />\
                <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />\
            </intent-filter>\
        </receiver>\
        <receiver android:name="dev.dioxus.main.CampusReceiver" android:exported="false" />\
        <service android:name="dev.dioxus.main.BgJobService" android:exported="false"\
            android:permission="android.permission.BIND_JOB_SERVICE" android:process=":bg" />'
    sed -i "s|^\([[:space:]]*\)</application>|$components\n\1</application>|" "$manifest"
fi
grep -q 'dev.dioxus.main.BgJobService' "$manifest" || die "could not add the background components to $manifest"
# Permissions the background code needs (Dioxus.toml [android.raw]); a
# missing one fails at run time only, on the phone. ACCESS_NETWORK_STATE:
# JobScheduler throws for network-constrained jobs without it (Android 14+).
for perm in ACCESS_NETWORK_STATE POST_NOTIFICATIONS RECEIVE_BOOT_COMPLETED \
            ACCESS_COARSE_LOCATION ACCESS_BACKGROUND_LOCATION; do
    grep -q "android.permission.$perm\"" "$manifest" || die "$manifest lacks android.permission.$perm"
done

# 4. Release build.
(cd "$root" && chmod +x gradlew && ./gradlew --no-daemon --quiet assembleRelease)
apk="$root/app/build/outputs/apk/release/app-release-unsigned.apk"
[[ -f "$apk" ]] || die "Gradle produced no $apk"

# 5. Align (apksigner needs it before signing).
zipalign=$(ls -d "$ANDROID_HOME"/build-tools/*/zipalign | sort -V | tail -1)
mkdir -p "$(dirname "$out")"
"$zipalign" -p -f 4 "$apk" "$out"
echo "android-release: $out (version $version, versionCode $code, unsigned)"
