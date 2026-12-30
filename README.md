<div align="center">

<img src=".github/assets/banner.svg" alt="opennet: the open-source student app for SASTRA, shown in six of its themes in turn" width="100%">

<br>

[![Latest release](https://img.shields.io/github/v/release/Opennet-sastra/opennet?style=flat-square&color=E95D57&label=release)](https://github.com/Opennet-sastra/opennet/releases/latest)
[![CI](https://img.shields.io/github/actions/workflow/status/Opennet-sastra/opennet/ci.yml?branch=master&style=flat-square&label=CI)](https://github.com/Opennet-sastra/opennet/actions/workflows/ci.yml)
[![Downloads](https://img.shields.io/github/downloads/Opennet-sastra/opennet/total?style=flat-square&color=E95D57)](https://github.com/Opennet-sastra/opennet/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-E95D57?style=flat-square)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20Dioxus-E95D57?style=flat-square&logo=rust)](https://dioxuslabs.com/)

**[Download](#download)** · **[Features](#features)** · **[Privacy](#privacy)** · **[Build from source](#building-from-source)** · **[Website](https://opennet.punith.tech)**

</div>

---

opennet puts everything a SASTRA student checks every day into one fast,
offline-first app: attendance, marks, grades, timetable, exams, fees, the mess
menu and a live campus map. It logs in to the student portal for you (the
captcha is solved on your phone) and keeps your data on your device.

<div align="center">
<img src=".github/assets/screens/home.svg" width="32%" alt="Home in the Stormforge theme: next class, attendance, lunch and quick links">
<img src=".github/assets/screens/attendance.svg" width="32%" alt="Attendance in the Tidebreaker theme: overall percentage, hours you can skip and each course">
<img src=".github/assets/screens/timetable.svg" width="32%" alt="Timetable in the Sakura Night theme">
<br><br>
<img src=".github/assets/screens/map.svg" width="32%" alt="The campus map in the Hidden Leaf theme, with friends who are there now">
<img src=".github/assets/screens/friends.svg" width="32%" alt="Friends in the Grand Voyage theme">
<img src=".github/assets/screens/themes.svg" width="32%" alt="The Themes page in the Cursed Void theme">
<br>
<sub>The app in six special themes, with sample data. The map is the app's own.</sub>
</div>

## Special themes

<img src=".github/assets/special-themes.svg" alt="All 23 special themes: Webline, Stormforge, Arc Core, Sanctum, Gamma, Vanguard, Night Claw, Tidebreaker, Trickster, Merc, Red Vault, Feral, Chaos, Hidden Leaf, Cursed Void, Shadow Rank, Grand Voyage, Outer Wall, Manga Ink, Sakura, Sakura Night, Aura and Ronin" width="100%">

Pick one in **More → Themes → Special**. Motion and sound have their own
switches: motion is on and follows the phone's reduced-motion setting, sound is
off until you turn it on. The background holds still while you scroll, and
slower phones draw the effects at a lower resolution.

## Download

| Platform | Official store | Direct download (latest, from GitHub) |
|---|---|---|
| **Android** (arm64 phones) | Google Play: *coming soon* | [opennet-arm64.apk](https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-arm64.apk) |
| **Windows** 10/11 | [Microsoft Store](https://apps.microsoft.com/detail/9MV67H69PP6L) | [opennet-windows-x86_64-setup.exe](https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-windows-x86_64-setup.exe) |
| **Linux** (Debian, Ubuntu) | – | [opennet-linux-amd64.deb](https://github.com/Opennet-sastra/opennet/releases/latest/download/opennet-linux-amd64.deb) |

<!-- When Google Play is live, replace "Google Play: *coming soon*" with:
[Google Play](https://play.google.com/store/apps/details?id=io.github.opennet_sastra.opennet) -->

What changed in each version: [latest release](https://github.com/Opennet-sastra/opennet/releases/latest). A new version can reach
the stores a little later than GitHub.

With a direct download, the app tells you when an update is out. On Android,
allow installing from your browser or file manager the first time.

**Release schedule:** new versions come out four times a year, in
**December, April, July and September**, with the fixes and ideas collected
since the last one. Found a problem? Use **More → Report a problem** in the app
(no GitHub account needed), or open an issue here.

## Features

| | |
|---|---|
| **Attendance** | Per-course attendance, your target percentage, and a bunk planner for how many classes you can miss |
| **Timetable** | Today's classes with the day order from the academic calendar, the whole week in one table, friends' timetables side by side |
| **Marks & grades** | CIA and assignment scores, results, SGPA/CGPA and a target planner |
| **Exams** | Upcoming exams and halls |
| **Courses & syllabus** | This semester's courses with their syllabus PDFs, saved for offline reading; curriculum by semester |
| **Notifications** | Hostel roll-call reminder (time from your hostel and gender, only if the hostel log doesn't show you in), an evening summary of today's present, absent and not-updated classes, and a heads-up when new marks, exam changes or fee dues arrive |
| **Campus map** | Offline 3D campus map (opens tilted, full-screen mode, place search) that knows which building you're in; optional friends on the map, even with the app closed |
| **Campus life** | Mess menu (next meal on Home), academic calendar, news and circulars, faculty directory |
| **Friends** | Add friends by register number or QR (up to 5, or 10 for supporters), see their timetables and who is free, and, if they share, where they are on campus or were last. One switch turns friends and the live map off |
| **Widgets** | Android home-screen widgets: attendance, current class, timetable and mess menu |
| **You** | Profile, hostel in/out logs, fee dues and receipts |
| **Themes** | 23 special themes with scenery, motion and sound, and 22 plain ones, picked on first start or any time in More, applied in one tap; can follow the phone's light or dark setting, and on Android the app icon can match |
| **Offline** | Everything you have synced stays readable without a connection |

## How it works

<img src=".github/assets/architecture.svg" alt="opennet uses the sastrakit library on the phone to talk to the SASTRA portal; Supabase serves the calendar, mess menu, Google sign-in and feedback; friends and campus presence use a small Cloudflare Worker with MongoDB" width="100%">

The app is the UI. Logging in, solving the captcha, scraping and caching all
live in **[sastrakit](https://github.com/Opennet-sastra/sastrakit)**, an
open-source Rust library that any SASTRA app can use.

## Privacy

- **Your portal login and data** go only to SASTRA's portal. Never to us.
  The password is kept in the OS credential vault.
- **Academic calendar, mess menu and feedback** use the project's Supabase
  backend. The calendar and menu are downloaded read-only; a problem report
  contains only what you type, the app version and platform.
- **Friends and the map (optional, needs Google sign-in with your SASTRA
  student account):** a small Cloudflare Worker with MongoDB stores your
  register number (from your email), name and photo, your friends and
  requests, and your approximate location on campus (a *grid spot*
  rounded to about 10 m, not coordinates). Friends you added see where you are for 30 minutes and, if they
  tap your name, where you last were for up to a day; then it is deleted.
  Ghost mode, turning sharing off or signing out deletes it at once, and you
  can hide it from one friend. Raw GPS
  coordinates never leave the phone. With the app closed this needs location
  "Allow all the time"; it only runs inside the campus geofence, and you can
  turn it off in More → Notifications. Timetables are still read from SASTRA's
  parent portal on each phone; the server only holds your register number and
  date of birth sealed so it cannot open them.
- **Support payments** go from your UPI app straight to opennet's UPI ID;
  nothing passes through opennet.
- **Notifications** are worked out on the phone: the background jobs talk
  only to SASTRA's portal (your attendance and hostel log) and the calendar.
- No ads, no analytics, no third-party trackers.

## Project layout

```text
src/
├── main.rs        entry point
├── ui/            design system: theme, primitives, patterns, layout (router, shell)
├── screens.rs     one component per route
├── core/          logging, Supabase client config, portal-sync worker thread
├── background/    notifications and campus sharing while the app is closed
└── features/      one folder per feature: attendance/ timetable/ cgpa/ campus_map/ ...
android/           MainActivity.kt: Google sign-in, PDF, alarms, background jobs, geofence, UPI;
                   widgets/ for the home-screen widgets
assets/            fonts, icons, map renderer (MapLibre) and sample map
supabase/          database migrations, seed data, RLS tests
services/          presence-worker/: Cloudflare Worker + MongoDB for friends and presence
tools/             calendar and mess-menu data pipelines, UI checks, fetch-map.sh, publish.sh
docs/              campus map, friends, background jobs, feedback, migrations, releasing
```

Each feature folder is split by concern: `model.rs` (types), `logic.rs` (pure,
unit-tested), `service.rs` (sastrakit / Supabase calls), `state.rs` (signals)
and `ui/` (one component per file).

## Building from source

### 1. Install what your platform needs

You always need [Rust](https://rustup.rs) (`rustup` picks the right version by
itself) and, for the short commands below, [`just`](https://github.com/casey/just).

| To build for | Also install |
|---|---|
| **Windows** | Nothing else |
| **Linux** (Ubuntu, Debian) | `sudo apt install pkg-config libssl-dev libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev` |
| **Android** | [Dioxus CLI](https://dioxuslabs.com/learn/0.7/getting_started) (`dx`, the same version as `dioxus` in `Cargo.toml`), Android SDK, NDK r26 or r27, a JDK and Python 3 |

### 2. Get the code and run it

```bash
git clone https://github.com/Opennet-sastra/opennet
cd opennet
just run
```

| Command | Does |
|---|---|
| `just run` | Runs the desktop app |
| `just desktop` | Optimised desktop build |
| `just apk` | Android APK for ARM64 phones |
| `just check` | Formatting, lints and tests, the same as CI |

### Good to know

- **The campus map looks almost empty.** The real map data is private, so your
  build uses a small sample with only the campus outline. Everything else
  works. Maintainers get the real map with `tools/fetch-map.sh`.
- **Android build fails with `os error 1314` on Windows.** Turn on Developer
  Mode in Settings → System → For developers.
- **`JAVA_HOME` is not set.** Point it at Android Studio's `jbr` folder.
- **Seeing logs.** Desktop: run with `RUST_LOG=debug`. Android: `adb logcat`.
- **Changing [sastrakit](https://github.com/Opennet-sastra/sastrakit) too.**
  Clone it next to this folder and uncomment `[patch]` at the end of
  `Cargo.toml`.
- **Publishing a version** is for maintainers: see
  [docs/releasing.md](docs/releasing.md).

## Contributing

Bug reports and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first; for security issues see
[SECURITY.md](SECURITY.md). **Never commit credentials, session cookies or
real student data.**

## Contributors

opennet was built by:

| | Contributor | Work |
|---|---|---|
| <a href="https://github.com/megabyte44"><img src="https://github.com/megabyte44.png?size=80" width="48" alt="megabyte44"></a> | **[Punith](https://github.com/megabyte44)** | The app, design system, campus map, Supabase backend, Google sign-in, releases |
| <a href="https://github.com/SURYA-91234"><img src="https://github.com/SURYA-91234.png?size=80" width="48" alt="SURYA-91234"></a> | **[SURYA-91234](https://github.com/SURYA-91234)** | Attendance: hour-wise view, semester progress and the academic calendar data layer, OD / manual-absent marking, streaks and absent dates |
| <a href="https://github.com/Indrajitvp"><img src="https://github.com/Indrajitvp.png?size=80" width="48" alt="Indrajitvp"></a> | **[Indrajit](https://github.com/Indrajitvp)** | Android home-screen widgets, the mobile UI refresh (shared sizes and components, every screen and pop-up), the campus map's new look and place search, the mess menu, and the calmer labels and animated bottom bar |

The repository was published as a single `v1.0.0` commit, so GitHub's
contributor list shows only one author; this table records everyone's work
from the development history. Portal and scraping work also lives in
[sastrakit](https://github.com/Opennet-sastra/sastrakit#contributors).

## Disclaimer

opennet is an unofficial, independent community project. It is **not
affiliated with, endorsed by, or supported by SASTRA Deemed University**. It
only shows data you can already see with your own login.

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at
your option. Bundled fonts, MapLibre and map data keep their own licenses; see
[LICENSE](LICENSE).

Campus map credits: map data © OpenStreetMap contributors (ODbL); building
footprints from Overture Maps Foundation (ODbL), incl. Google Open Buildings
and Microsoft ML Building Footprints; tree canopy contains modified Copernicus
Sentinel data. About opennet in the app links to these credits in
[LICENSE](LICENSE) (the map itself has no credit button).
