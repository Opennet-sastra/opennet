<div align="center">

# opennet

**An open-source student app for SASTRA, built on [sastrakit](https://github.com/Opennet-sastra/sastrakit).**
Attendance, marks, grades, exams and campus updates. Everything runs on your
phone. No servers, no tracking.

![Status](https://img.shields.io/badge/status-alpha-yellow.svg)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)

</div>

> `opennet` is a working name; the app's final name isn't decided yet.

## What it does

| Portal (login) | Public website (no login) |
|---|---|
| Profile · Attendance · Internal marks · Grades & GPA · Exam schedule · Hostel · Absent hours · Course history | Academic updates · News & events · Curriculum · Faculty directory · Academic calendar |

The captcha is solved on the device. If that fails, you type it in yourself.
Your register number and password are only ever sent to SASTRA's own portal.

## How it's built

This repository is **only the UI**. Login, captcha solving, scraping and
caching all live in the [sastrakit](https://github.com/Opennet-sastra/sastrakit)
library, which any app can use.

```text
opennet (this repo, Dioxus UI)  ──depends on──▶  sastrakit (Rust library)
```

- UI: [Dioxus](https://dioxuslabs.com/) 0.7, targeting Android and desktop.
- Data: `sastrakit::SyncService`. The app depends on nothing else from the
  library.
- If the app needs data or behaviour the library doesn't have, open an issue
  or PR in **sastrakit**, not here.

## Project layout

```text
src/
├── main.rs            entry point: logging + launch
├── app/               root: AppState, navigation (Tab), header, current screen
├── core/              platform services: captcha OCR, logging
├── ui/                design system: theme, primitives, patterns, layout
│   └── legacy.rs      inline-styled helpers used by today's views (to be replaced)
└── features/          one folder per feature
    ├── auth/          login: state, actions (captcha, login, logout), login panel
    ├── campus_map/    offline map: zones, GPS tracker, map screen
    ├── news/ curriculum/ faculty/ profile/      public-website and profile screens
    └── attendance/ timetable/ cgpa/ ...         designed features (skeletons + current views)
assets/map/            map data (campus.geojson), map.js, vendored MapLibre + fonts
tools/                 campus_geojson.py (map data), fetch-ort-android.ps1
docs/                  one doc per topic, see docs/README.md
docs/features/         one design doc per feature, see docs/features/README.md
FEATURES.md            feature list and status
```

Each feature folder is split by concern, so a bug has one obvious home:

| File | Holds | Never contains |
|---|---|---|
| `model.rs` | data types | logic, IO, UI |
| `logic.rs` | pure functions (unit-tested) | IO, signals, UI |
| `service.rs` | calls to sastrakit / Supabase / storage | UI |
| `state.rs` | signals and hooks for the screens | rendering |
| `ui/` | one component per file, built from `crate::ui` | business logic |

To add a feature: create `src/features/<name>/`, add `pub mod <name>;` to
`src/features/mod.rs`, write `docs/features/<name>.md`, and add a `Tab` (in
`src/app/nav.rs`) plus a match arm in `src/app/content.rs` to show it.

## Building

**Prerequisites**

- Rust stable (pinned in `rust-toolchain.toml`; `rustup` picks it up).
- [`just`](https://github.com/casey/just) for the shortcuts below (optional).
- **Windows desktop:** nothing extra. `build.rs` copies `WebView2Loader.dll`
  next to the binary.
- **Linux desktop:** WebKitGTK and friends, e.g. on Ubuntu:
  `sudo apt install pkg-config libssl-dev libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev`
- **Android:** the [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started)
  (`dx`) and the Android NDK (r26 or r27).

```bash
just run      # run the desktop app
just desktop  # optimised desktop build
just apk      # Android APK for ARM64 phones
just check    # fmt + clippy + tests, the same gate as CI
```

Logs: the library logs through the `log` crate. Run with `RUST_LOG=debug` on
desktop, or read them with `adb logcat` on Android.

**Captcha auto-solve** needs the ONNX Runtime shared library on the device
(see [sastrakit task 03](https://github.com/Opennet-sastra/sastrakit/blob/main/docs/tasks/03-onnx-runtime.md)).
Without it, the app falls back to manual captcha entry.

- **Android:** run `just ort-android` (Windows without `just`:
  `powershell -ExecutionPolicy Bypass -File tools\fetch-ort-android.ps1`) once
  before `just apk`. `build.rs` then bundles the library into the APK. See
  [docs/captcha-onnx-android.md](docs/captcha-onnx-android.md).
- **Linux desktop:** `just ort` downloads it into `.ort/lib`, and `just run`
  picks it up automatically (or point `ORT_DYLIB_PATH` at your own
  `libonnxruntime.so`).

### Campus map

An offline campus map with on-device "which building am I in" detection. See
[docs/campus-map.md](docs/campus-map.md).

### Working on the library at the same time

`Cargo.toml` pins sastrakit to a commit. To try local library changes,
clone sastrakit next to this repository and uncomment the `[patch]` section at
the bottom of `Cargo.toml`.

## Roadmap

All features, done and planned, are tracked in **[FEATURES.md](FEATURES.md)**.

## Contributing

Small, focused PRs with [conventional commit](https://www.conventionalcommits.org/)
messages, please. Run `just check` before opening one. **Never commit
credentials, session cookies or real student data.**

## Disclaimer

This is an unofficial, independent community project. It is **not affiliated
with, endorsed by, or supported by SASTRA Deemed University**. It only shows
data you can already see with your own login.

## License

Dual-licensed under [MIT](https://opensource.org/licenses/MIT) or
[Apache-2.0](http://www.apache.org/licenses/LICENSE-2.0), at your option.
