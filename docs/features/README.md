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
| Auth and portal login | [auth.md](auth.md) | `src/features/auth/` (working) | sastrakit |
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

## Working today (shown by `src/app/content.rs`)

| Screen | Code |
|---|---|
| Login | `features/auth/ui/login_panel.rs` |
| Campus map | `features/campus_map/` |
| Updates, curriculum, faculty | `features/{news,curriculum,faculty}/ui/` |
| Website calendar | `features/academic_calendar/ui/website_list.rs` |
| Profile | `features/profile/ui/` |
| Attendance, absent hours, hostel | `features/attendance/ui/portal_view.rs`, `absent_hours_view.rs`, `hostel/ui/portal_view.rs` |
| Marks, grades, courses, exams | `portal_view.rs` in `internal_marks`, `cgpa` (+ `courses_view.rs`), `exam_schedule` |

The `portal_view.rs` files show raw portal data and are replaced by each
feature's `screen.rs` once it is implemented.

## Still to do before the skeleton screens are used

- Implement the `ui` primitives, then the feature screens; remove the lint allow per feature.
- Enable the Dioxus `router` feature and derive `Routable` on `ui::layout::Route`
  (the paths are listed on each variant); add an HTTP client for Supabase.
- Add missing routes: `Fees`, `Syllabus`, `SyllabusViewer`.
- Give toasts an optional tap action (fees, marks, exams link to the changed item).
- Mount app-wide providers once: calendar state, fees watcher, new-marks toasts.
