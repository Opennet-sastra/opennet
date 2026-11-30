# Feature designs

Design docs for each planned feature. Each one has a matching skeleton in
`src/features/<name>/` (or `src/ui/` for the app shell): types and function
signatures with a comment saying what each does, bodies left as `todo!()`.
The skeletons are not wired into `main.rs` yet.

All background work (sync, persistence, re-login, fetch order, change
detection) belongs to sastrakit. What the app needs from it is tracked in
[../sastrakit-requirements.md](../sastrakit-requirements.md).

| Feature | Doc | Code | Depends on |
|---|---|---|---|
| App shell + design system | [app-shell.md](app-shell.md) | `src/ui/` | — |
| Auth and portal login | [auth.md](auth.md) | (existing `src/views/portal.rs`) | sastrakit |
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

## Still to do before these compile

- Add `mod ui; mod features;` to `main.rs` and a `src/features/mod.rs`.
- Enable the Dioxus `router` feature; add an HTTP client for Supabase.
- Add missing routes: `Fees`, `Syllabus`, `SyllabusViewer`.
- Give toasts an optional tap action (fees, marks, exams link to the changed item).
- Mount app-wide providers once: calendar state, fees watcher, new-marks toasts.
