# Feature designs

Design docs for each planned feature. Each one has a matching skeleton in
`src/features/<name>/` (or `src/ui/` for the app shell): types and function
signatures with a comment saying what each does, bodies left as `todo!()`.
Skeletons are compiled (lints relaxed in `src/features/mod.rs` until each is
implemented) but not shown yet; the app still renders the current views
listed below.

All background work (sync, persistence, re-login, fetch order, change
detection) belongs to sastrakit. What the app needs from it is tracked in
[../sastrakit-requirements.md](../sastrakit-requirements.md).

| Feature | Doc | Code | Depends on |
|---|---|---|---|
| App shell + design system | [app-shell.md](app-shell.md) | `src/ui/` (shell live; placeholders in `src/screens.rs`) | — |
| Auth and portal login | [auth.md](auth.md) | `src/features/auth/` (sign-in working) | sastrakit |
| Home dashboard | [home.md](home.md) | `src/features/home/` | timetable, attendance, cgpa, exam_schedule, fees, mess, academic_calendar |
| Timetable | [timetable.md](timetable.md) | `src/features/timetable/` | academic_calendar |
| Attendance (+ hostel) | [attendance.md](attendance.md) | `src/features/attendance/` | timetable, academic_calendar |
| Academic calendar | [academic-calendar.md](academic-calendar.md) | `src/features/academic_calendar/` | Supabase |
| CGPA | [cgpa.md](cgpa.md) | `src/features/cgpa/` | sastrakit |
| Internal marks | [internal-marks.md](internal-marks.md) | `src/features/internal_marks/` | sastrakit |
| Exam schedule | [exam-schedule.md](exam-schedule.md) | `src/features/exam_schedule/` | timetable, `ui::DataTable` |
| Fees | [fees.md](fees.md) | `src/features/fees/` | sastrakit |
| Syllabus (offline) | [syllabus.md](syllabus.md) | `src/features/syllabus/` | timetable, internal_marks, sastrakit |
| Mess menu (home card) | [mess.md](mess.md) | `src/features/mess/` | academic_calendar, timetable |
| Settings | [settings.md](settings.md) | `src/features/settings/` | ui |
| Friends on the map | [map-friends.md](map-friends.md) | `supabase/migrations/*_map_friends.sql` | campus map, Supabase Auth (Google) |

## Working today (launched by `src/main.rs`)

| Screen | Code |
|---|---|
| Campus map | `features/campus_map/` |
| Sign in, session redirect, sign out, hard-failure dialog | `features/auth/` |
| Sync status (debug, Settings → Developer) | `features/auth/ui/sync_status.rs` |
| Student details sheet (after sign-in; Settings → Your details) | `features/student_details/` ([doc](student-details.md)) |

Everything else is a skeleton (`todo!()` bodies, new sastrakit types) behind
the placeholder screens in `src/screens.rs`. The old raw-data views (login,
profile, news, curriculum, faculty, attendance, marks, grades, exams) were
removed with `src/app/`; each feature's `screen.rs` replaces them.

## Still to do before the skeleton screens are used

- Implement the `ui` primitives, then the feature screens; remove the lint allow per feature.
- Enable the Dioxus `router` feature and derive `Routable` on `ui::layout::Route`
  (the paths are listed on each variant); add an HTTP client for Supabase.
- Add missing routes: `Fees`, `Syllabus`, `SyllabusViewer`.
- Give toasts an optional tap action (fees, marks, exams link to the changed item).
- Mount app-wide providers once: calendar state, fees watcher, new-marks toasts.
