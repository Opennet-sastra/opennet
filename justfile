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

# Build an optimised desktop binary
desktop:
    cargo build --release

# Build a debug Android APK for ARM64 phones (needs the Dioxus CLI and the NDK)
apk:
    dx build --android --target aarch64-linux-android
