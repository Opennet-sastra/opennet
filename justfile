set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

# Point `ort` at the ONNX Runtime fetched by `just ort`, unless one is already set.
ort_lib := justfile_directory() / ".ort/lib/libonnxruntime.so"
export ORT_DYLIB_PATH := env_var_or_default("ORT_DYLIB_PATH", if path_exists(ort_lib) == "true" { ort_lib } else { "" })

default: check

# Formatting, clippy with warnings denied, and tests
check:
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Run the desktop app locally (on Windows build.rs copies WebView2Loader.dll)
run:
    cargo run

# Fetch the ONNX Runtime shared library for captcha auto-solve into .ort/lib (Linux x86_64)
[unix]
[script("bash")]
ort version="1.32.0":
    set -euo pipefail
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    url=$(curl -fsS https://pypi.org/pypi/onnxruntime/{{version}}/json | python3 -I -c 'import json,sys; print(next(u["url"] for u in json.load(sys.stdin)["urls"] if "manylinux" in u["filename"] and u["filename"].endswith("x86_64.whl")))')
    curl -fsSL -o "$tmp/ort.whl" "$url"
    python3 -I -m zipfile -e "$tmp/ort.whl" "$tmp/x"
    mkdir -p .ort/lib
    cp "$tmp"/x/onnxruntime/capi/libonnxruntime.so.* "$tmp"/x/onnxruntime/capi/libonnxruntime_providers_shared.so .ort/lib/
    ln -sf "$(basename .ort/lib/libonnxruntime.so.*)" .ort/lib/libonnxruntime.so
    echo "ONNX Runtime {{version}} installed in .ort/lib"

# Fetch ONNX Runtime for Android into .ort/android/<abi>; build.rs bundles it into the APK
[unix]
[script("bash")]
ort-android version="1.32.0" sha256="8e8dbb412ed4939675a157702f0c1e3621b436a645af7f7244536ac20bfad628" abis="arm64-v8a":
    # Keep version/sha256 in sync with tools/fetch-ort-android.ps1.
    set -euo pipefail
    tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
    curl -fsSL --retry 5 --retry-all-errors -o "$tmp/ort.aar" "https://repo1.maven.org/maven2/com/microsoft/onnxruntime/onnxruntime-android/{{version}}/onnxruntime-android-{{version}}.aar"
    echo "{{sha256}}  $tmp/ort.aar" | sha256sum -c --quiet
    python3 -I -m zipfile -e "$tmp/ort.aar" "$tmp/x"
    for abi in {{abis}}; do
        mkdir -p ".ort/android/$abi"
        cp "$tmp/x/jni/$abi/libonnxruntime.so" ".ort/android/$abi/"
        echo "ONNX Runtime {{version}} ($abi) installed in .ort/android/$abi"
    done

[windows]
ort-android:
    powershell -NoLogo -ExecutionPolicy Bypass -File tools/fetch-ort-android.ps1

# Build an optimised desktop binary
desktop:
    cargo build --release

# Build a debug Android APK for ARM64 phones (needs the Dioxus CLI and the NDK).
# Run `just ort-android` once first so captcha auto-solve works on the phone.
apk:
    dx build --android --target aarch64-linux-android
