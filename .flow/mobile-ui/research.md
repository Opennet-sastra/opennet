# Research: opennet mobile UI (2026-12-23)

Read at `df9fd2e` (feat/map-look). Findings come from the code and the README screenshots.
Those screenshots are older (blue theme); the current default theme has not been rendered yet.

## Rules
- Colours only in `src/ui/theme/palette.rs`; build from `crate::ui`; new icons go in `IconName`.
- Every screen must work in Light, Dark and Auto (22 named themes, 9 typefaces plus Auto).
- Shared files (`src/ui/**`, `route.rs`, `screens.rs`) change in their own commit.
- Conventional Commits, no trailers. The repo ships by feature branch and PR to `main`, never a direct push.
- Never commit student data or the real map. Verify with `just check`; layout with `just ui-check`.

## Navigation
- Five tabs: Timetable, Attendance, Home (centre), Map, More (`src/ui/layout/app_tab.rs`).
- 18 pushed screens hide the tab bar and show Back (`route.rs`, `shell.rs`).
- More lists 14 links in 3 groups, 13 for day scholars (`src/screens.rs`). No search.
- Android back: close sheet, pop, go Home, press twice to exit (`back_nav.rs`).

## Design system
- Space 4/8/12/16/24/32. Radius 6/20/28/full. Type 11/13/15/18/32/40 (`theme/tokens.rs`).
- About 30 primitives and 9 patterns, one global stylesheet, shared motion, reduced motion supported.
- `.ui-fit` shrinks one-line text to fit; `ui-check` tests 280-900 px and font scales 0.85-1.5.
- Not used by any feature: ExpandableCard, KeyValueList, DataTable, GroupedList, AsyncView, DateHeader, Fab.

## Problems found
1. Default dark theme has almost no text hierarchy: text #BCB7AC, secondary #B4B0A7, muted #A4A095.
   Default light is a mid-tone page (#BCB7AC) with close surfaces (#CDC9BF).
2. Type scale jumps 18 to 32, so screens hard-code 17, 20, 24, 26, 28 and 44 px
   (list_row, faculty, mess, exam timeline, planner, onboarding).
3. Home: every block is a similar card. The mess card is the tallest and comes first; today's
   classes sit third. Quick links repeat More.
4. More: 64 px rows with 48 px icon circles make a long scroll. Users and FileText icons repeat.
5. Attendance: summary, planner button and view switch come before the course list.
   Course names are in portal capitals.
6. Timetable top bar has three icon-only actions; Settings means "lab batch". Calendar has four
   actions, which cut the title to "Academic c...".
7. Updates rows use the first letter of the title as an avatar, which carries no information.
8. `TabVisibility.has_attendance` is always true (`shell.rs`), so first-years still see the tab.

## Overlap
- `feat/ux-polish` (pushed, no PR) edits Home, Updates and the CGPA hero: hidden CGPA, skip advice, unread badge.
- PR #28 (`feat/map-look`) edits icons, sheet and gallery.

## Checking the UI
- `src/ui/gallery.rs` renders 18 specimens with fixture data, not whole screens. No Home, More or
  Settings screen can be rendered with data today without a signed-in account.
- Rust is not on the laptop PATH; a portable toolchain is in `../opennet/target/verification`.
  The `flow-opennet` box is available.
