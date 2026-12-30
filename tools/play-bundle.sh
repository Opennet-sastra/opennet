#!/usr/bin/env bash
# Sign the Google Play bundle (from tools/android-release.sh --play) with the
# upload key and check everything Play would refuse it for.
#
#   tools/play-bundle.sh dist/opennet.aab
#
# Key: KEYSTORE_B64 / KEYSTORE_PASSWORD / KEY_ALIAS / KEY_PASSWORD, as in
# tools/android-sign.sh. Without them it signs with a throwaway key: fine for
# a test, refused by Play. REQUIRE_KEY=1 makes that an error.
# BUNDLETOOL: path to bundletool's jar.
set -euo pipefail
cd "$(dirname "$0")/.."

die() { echo "::error::play-bundle: $*" >&2; exit 1; }
aab="${1:-}"
[[ -f "$aab" ]] || die "usage: tools/play-bundle.sh <bundle.aab>"
[[ -f "${BUNDLETOOL:-}" ]] || die "BUNDLETOOL is not set to bundletool's jar"
package=io.github.opennet_sastra.opennet
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# ── Sign ────────────────────────────────────────────────────────────────────
if [[ -n "${KEYSTORE_B64:-}" ]]; then
    echo "$KEYSTORE_B64" | base64 -d > "$tmp/key" || die "the keystore secret is not base64"
    export KEY_PASSWORD="${KEY_PASSWORD:-${KEYSTORE_PASSWORD:-}}"
    alias=${KEY_ALIAS:?KEY_ALIAS is not set}
elif [[ -n "${REQUIRE_KEY:-}" ]]; then
    die "no upload key: set the PLAY_UPLOAD_* secrets (docs/google-play.md)"
else
    echo "::warning::No upload key: signed with a throwaway key, only good for testing."
    export KEYSTORE_PASSWORD=throwaway KEY_PASSWORD=throwaway
    alias="test"
    keytool -genkeypair -keystore "$tmp/key" -storetype PKCS12 -storepass:env KEYSTORE_PASSWORD \
        -alias "$alias" -keyalg RSA -keysize 2048 -validity 30 -dname "CN=opennet test" 2>/dev/null
fi
jarsigner -keystore "$tmp/key" -storepass:env KEYSTORE_PASSWORD -keypass:env KEY_PASSWORD \
    -sigalg SHA256withRSA -digestalg SHA-256 "$aab" "$alias" >/dev/null || die "signing failed: wrong password or alias?"
jarsigner -verify "$aab" | grep -q "jar verified" || die "$aab does not verify"
echo "Signed with this certificate (Play Console → App signing → Upload key certificate must match):"
keytool -printcert -jarfile "$aab" | grep -E "SHA-?(1|256):" | sort -u

# ── Check ───────────────────────────────────────────────────────────────────
java -jar "$BUNDLETOOL" validate --bundle="$aab" >/dev/null || die "bundletool finds $aab invalid"
java -jar "$BUNDLETOOL" dump manifest --bundle="$aab" > "$tmp/manifest.xml"
attr() { grep -oE "$1=\"[^\"]*\"" "$tmp/manifest.xml" | head -1 | cut -d'"' -f2; }

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
IFS=. read -r major minor patch <<<"$version"
code=$(((major * 10000 + minor * 100 + patch) * 10000 + ${OPENNET_BUILD_NUMBER:-9999}))
want=$(sed -nE 's/^PLAY_SDK=([0-9]+).*/\1/p' tools/android-release.sh)
[[ "$(attr package)" == "$package" ]] || die "package is $(attr package), not $package"
[[ "$(attr android:versionCode)" == "$code" ]] || die "versionCode is $(attr android:versionCode), not $code"
[[ "$(attr android:versionName)" == "$version" ]] || die "versionName is $(attr android:versionName), not $version"
[[ "$(attr android:targetSdkVersion)" == "$want" ]] || die "targetSdkVersion is $(attr android:targetSdkVersion), not $want"
[[ "$(attr android:debuggable)" != true ]] || die "the bundle is debuggable"

unzip -qo "$aab" 'base/lib/*' -d "$tmp/x"
[[ "$(ls "$tmp/x/base/lib")" == arm64-v8a ]] || die "native code for: $(ls "$tmp/x/base/lib" | tr '\n' ' ')(expected arm64-v8a only)"
[[ -f "$tmp/x/base/lib/arm64-v8a/libmain.so" ]] || die "libmain.so (the app itself) is missing"
for lib in "$tmp"/x/base/lib/*/*.so; do
    while read -r align; do
        ((align >= 16384)) || die "$(basename "$lib") is not aligned for 16 KB pages ($align)"
    done < <(readelf -lW "$lib" | awk '$1 == "LOAD" { print $NF }')
done
echo "play-bundle: $aab is fine: $package $version ($code), target SDK $want, 16 KB pages, $(du -h "$aab" | cut -f1)"
