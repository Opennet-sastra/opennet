# sastrakit — what the app needs from it

Single checklist of everything the app expects sastrakit to own. The app does
**no** background work, scraping, persistence or fetch ordering itself — it
calls sastrakit and renders results. Update this list as features are planned.

**Status key:** ✅ done · 🔨 in progress · 📋 needed

## Session & auth

| # | Need | Status | Used by |
|---|---|---|---|
| 1 | Typed errors instead of empty data: `SessionExpired`, `InvalidCredentials` (password changed), `Network`, `PortalDown` — `fetch_portal_data` currently turns every page error into empty data (`crates/scraper/src/portal/student.rs` `fetch_portal_data`) | 📋 | all |
| 2 | Silent background re-login on pull-to-refresh / session expiry (captcha auto-solve, no UI) | 🔨 | auth, all |
| 3 | Distinct failure when stored credentials are no longer valid, so the app can show the "Log out" prompt | 📋 | auth |
| 4 | Secure credential storage (OS keystore) — password must be stored (silent re-login needs it); never log secrets | 📋 | auth |
| 5 | Logout = wipe everything sastrakit stores (one call, no hand-kept key list) | 📋 | auth, settings |

## Sync engine

| # | Need | Status | Used by |
|---|---|---|---|
| 6 | Persistent storage (currently in-memory only) — cached data shown instantly on launch, offline-first | 🔨 | all |
| 7 | Background sync with a priority list (attendance first, rest after); each source fails independently, never blocks the others | 🔨 | home, all |
| 8 | Per-source "last updated" timestamp and status (fresh / stale / failed) | 📋 | home, offline banner |
| 9 | Change detection per source: report *what* is new (new fee demand, new marks, new exam dates) so the app can toast it | 📋 | fees, marks, exams |
| 10 | Correct cache invalidation (content hash, not entry count) | 📋 | attendance, timetable |
| 11 | Online/offline signal | 📋 | app shell |

## Data sources (scrapers / domain types)

| # | Need | Status | Used by |
|---|---|---|---|
| 12 | Timetable (course, slot, day, period, room, faculty) | 📋 | timetable, home, attendance |
| 13 | Period/bell times (or confirm a fixed bell schedule) | 📋 | timetable |
| 14 | Hour-wise attendance grid (per date × period) | 📋 | attendance |
| 15 | Monthly cumulative attendance table | 📋 | attendance |
| 16 | Hostel check-in log | 📋 | attendance/hostel |
| 17 | Fee data: demands, paid, due dates, receipts | 📋 | fees, home |
| 18 | Internal marks (CIA components) with stable ids for change detection | 📋 (check existing `marks`) | internal marks |
| 19 | Grades / GPA per semester | ✅ partly (`grades`, `gpa`) | CGPA |
| 20 | Exam schedule with stable ids | ✅ partly (`exams`) | exam schedule, home |
| 20a | Exam type (CIA / end-sem / lab), CIA exam dates, venue/seat | 📋 | exam schedule |
| 20b | Credits for current-semester courses keyed by course code; course category (core/elective/non-credit) | 📋 | CGPA |
| 20c | Raw mark cells kept as text (absent/blank ≠ 0) | 📋 | internal marks |

## Files (syllabus and other documents)

Details: [features/syllabus.md](features/syllabus.md) (S1–S8).

| # | Need | Status | Used by |
|---|---|---|---|
| 23 | Syllabus index scraper: course code + title + attachment id per course | 📋 | syllabus |
| 24 | Authenticated streaming download (session attached, size cap, content check) | 📋 | syllabus |
| 25 | Persistent file store in app data dir (not the OS-purgeable cache dir), atomic writes, hash index | 📋 | syllabus |
| 26 | Background download stage for current-semester syllabi; network type (Wi-Fi / metered) | 📋 | syllabus |
| 27 | Update events when a file's id/ETag/size changes; "open with" system viewer | 📋 | syllabus |

Not sastrakit's job: academic calendar / day order (comes from Supabase),
theme preference, local user edits (notes, overrides) — those stay in the app.

## Platform services (could live in sastrakit or a small app crate — decide)

| # | Need | Status | Used by |
|---|---|---|---|
| 21 | Local notifications (class reminders, new-data alerts) | 📋 | timetable, fees |
| 22 | Clock/timezone helpers (IST, local date) | 📋 | timetable, attendance |
