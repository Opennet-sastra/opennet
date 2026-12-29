set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

default: check

# Formatting, clippy with warnings denied, and tests
check:
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test

# Layout check: real components with worst-case data, in Chromium at phone
# widths (280-900px) and Android font sizes (85-150%), dark and light.
# Needs Chromium and `npm install` in tools/ui-check once. `--shots DIR` saves screenshots.
ui-check *ARGS:
    cargo test ui_gallery -- --ignored
    node tools/ui-check/check.mjs --themes dark,light {{ARGS}}

# Run the desktop app locally (on Windows build.rs copies WebView2Loader.dll)
run:
    cargo run

# Build an optimised desktop binary
desktop:
    cargo build --release

# Build a debug Android APK for ARM64 phones (needs the Dioxus CLI and the NDK).
apk:
    dx build --android --target aarch64-linux-android
    bash tools/android-stage.sh --debug

# GitHub repo `origin` points at (owner/name).
origin := `git remote get-url origin | sed -E 's#^(https://github.com/|git@github.com:)##; s#\.git$##'`

# Dev build of the current branch on GitHub, one platform: android, windows,
# linux or all. Fast compile profile; `just build android full` for the real
# release profile. A single-platform run never publishes a release.
build platform="android" profile="fast":
    gh workflow run release.yml --ref "$(git branch --show-current)" -R "{{origin}}" -f platforms={{platform}} -f profile={{profile}}

# All three platforms, full release profile (publishes if the version is new).
build-all:
    gh workflow run release.yml --ref "$(git branch --show-current)" -R "{{origin}}" -f platforms=all -f profile=full

# fmt, clippy and tests on GitHub for the current branch (pushed), without a pull request.
ci:
    gh workflow run ci.yml --ref "$(git branch --show-current)" -R "{{origin}}"

# Look for dangerous or sensitive changes in a pull request, on this computer
# (docs/pr-check.md). Never runs its code: `just pr-check 123`, or
# `just pr-check 123 Opennet-sastra/opennet`.
pr-check number repo=origin:
    #!/usr/bin/env bash
    set -euo pipefail
    pr=$(mktemp); trap 'rm -f "$pr"' EXIT
    gh api "repos/{{repo}}/pulls/{{number}}" > "$pr"
    base=$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1]))["base"]["sha"])' "$pr")
    git fetch --quiet --no-tags "https://github.com/{{repo}}.git" "$base" "+refs/pull/{{number}}/head:refs/pr/{{number}}"
    python3 tools/pr-check.py --base "$base" --head "refs/pr/{{number}}" --repo "{{repo}}" --pr "$pr"

# Publish dev `main` to the public repo as one commit (see tools/publish.sh).
publish *ARGS:
    tools/publish.sh {{ARGS}}
