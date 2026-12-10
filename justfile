set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

default: check

# Formatting, clippy with warnings denied, and tests
check:
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Run the desktop app locally (on Windows build.rs copies WebView2Loader.dll)
run:
    cargo run

# Build an optimised desktop binary
desktop:
    cargo build --release

# Build a debug Android APK for ARM64 phones (needs the Dioxus CLI and the NDK).
apk:
    dx build --android --target aarch64-linux-android

# Release builds of the current branch on GitHub, in the repo `origin` points at
build-all:
    gh workflow run release.yml --ref "$(git branch --show-current)" -R "$(git remote get-url origin | sed -E 's#^(https://github.com/|git@github.com:)##; s#\.git$##')"

# Publish dev `main` to the public repo as one commit (see tools/publish.sh).
publish *ARGS:
    tools/publish.sh {{ARGS}}
