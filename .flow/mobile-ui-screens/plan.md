# opennet mobile UI: the screens

Each screen opens with one clear answer, then its content, then the controls. This uses the sizes and
components from `.flow/mobile-ui`. The order is More, Attendance and Timetable, the remaining screens,
and Home last.

Branch: `feat/mobile-ui-screens`, stacked on `feat/mobile-ui` (PR #29). Never pushed to `main`.

## Source items

No task register covers this repo.

1. More: plain rows, a different icon per item, short descriptions only where needed, every link kept → phase 1
2. Attendance: courses sooner, course names in normal case, compact planner → phase 2
3. Timetable: one bold card for the current or next class, useful row starts → phase 2
4. Remaining screens: letter circles that say nothing, wrong icons, names in capitals → phase 3
5. Home: a "Now" card first, then attendance, mess, figures, quick links → phase 4

## Rules

- Palettes, typefaces, the five tabs, themes and features stay as they are.
- Hex colours only in `palette.rs`; new icons only in `IconName`; build from `crate::ui`.
- `src/ui/**` and `src/screens.rs` change in their own commit where the build allows it.
- No student data, credentials or the real map in code, tests or screenshots.

## Decisions (defaults, chosen while the user is away)

- One `Main` card per screen at most.
- Letter circles stay for people and accounts, and go for courses and announcements.
- Course names: normal case, joining words in lower case, Roman numerals and known short forms kept.
- Bunk planner: a one-line row with its answer; tapping opens the same planner as before.
- Mess card on Home keeps its content and moves below attendance.

## Likely failures

- Long course names at 280 px and 150% text → no spill (all phases)
- No timetable, holiday, Sunday, exams, classes over → the Now card still says something true (phase 4)
- Two-hour labs → one class with its real end time (phases 2 and 4)
- Day scholars → no Hostel or mess anywhere (phases 1 and 4)
- Names matched by title somewhere → display only, matching stays on codes (phase 2)

## Phase 1 — More
Status: shipped (e0f3bed, pull request only)
Files: `src/screens.rs`, `src/ui/primitives/icon.rs`, `src/ui/gallery.rs`
Risky: no
Scope: shorter menu that is quicker to scan. `ListRow plain`, new icons for Faculty, Fees and Report a problem.
Done when: all 14 links (13 for day scholars) are there, no icon repeats, layout check passes.

## Phase 2 — Attendance and Timetable
Status: shipped (302246e, pull request only)
Files: `src/features/attendance/ui/*`, `src/features/timetable/{logic/resolve.rs,ui/*}`, `src/ui/primitives/list_row.rs`
Risky: no
Scope: attendance leads with how many hours can be skipped; the current class stands out in the timetable and rows start with their time.
Done when: names are in normal case; the first course is visible on a 390x844 phone; the class name is not repeated in the live card; tests cover the new wording.

## Phase 3 — Remaining screens
Status: shipped (d88c53e, pull request only)
Files: Updates, Courses, Internal marks, Exam schedule, Fees, Faculty
Risky: no
Scope: same rows, icons and name style as the rest.
Done when: no letter circle outside people and accounts; layout check passes.

## Phase 4 — Home
Status: shipped (672b3a1, pull request only)
Files: `src/features/home/ui/screen.rs`, `src/features/home/logic.rs`
Risky: no
Scope: the first thing on Home is what is happening now. The card updates every minute.
Done when: each state above has a test for its wording; order is Now, attendance, mess, figures, links.

## Result

- 774 tests, lint, formatting and the layout check (four themes, 280 to 900 px, text 85 to 150%) pass.
- Settings, Friends, Profile, Hostel, Share, About, Report a problem and the syllabus viewer have only the
  shared changes: they need a signed-in account to render, so they were not looked at one by one.
- Not done: running the app, tapping through it, a real phone.
- Left as is: labs split by a gap in the bell count as two classes on Home, as on the Timetable tab.
- Later, from the design review: outlined exam and grade cards could be filled like the rest, and the
  attendance target button could move to the card's corner.
