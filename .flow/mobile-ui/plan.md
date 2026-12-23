# opennet mobile UI: sizing

Text sizes and spacing follow one small set of rules on every screen, so headings are easy to
find, numbers stop shouting, and groups are clear without extra boxes. This comes before the
component pass, because every component is built from these sizes.

Branch: `feat/mobile-ui`. Colours, typefaces, tabs and layout order do not change.
Already done: `9d2cddc` (16, 22 and 28 px steps, smaller list rows), `c0b72c0` (layout checker).

## Source items

No task register covers this repo.

1. Text sizes: finish the scale and use it everywhere → phases 1 and 3
2. Spacing: one rule for gaps → phase 2
3. Density: number tiles, headings, rows → phases 1 and 2 (rows already done)
4. Top bar, pop-ups, cards, empty states → not here, next plan (component pass)

## The rules

Text, 8 steps:

| px | Token | Use |
|---|---|---|
| 11 | xs | tab captions, table headers, date stamps |
| 13 | sm | subtitles, captions, labels inside cards |
| 15 | md | body text, section headings (semibold) |
| 16 | row | list row titles |
| 18 | lg | card headings, inner screen titles |
| 22 | title | pop-up titles, large section headings |
| 28 | figure | tab screen titles, number tiles, amounts |
| 40 | display | one main number on a screen, never two |

32 px goes away: 28 replaces it. Forced capitals go away for headings and labels; they stay on
date stamps such as WED and AUG and on table headers.

Spacing:

| Where | px |
|---|---|
| Title to its subtitle | 2 |
| Heading to its content, items inside a card | 8 |
| Between separate cards | 12 |
| Card padding, screen edges | 16 |
| Before a new section | 24 |

Rows: 44 px with one line, 56 px with two. Nothing tappable is under 44 px.

## Decisions (defaults)

- Section headings → 15 px semibold in the main text colour. They are 11 px capitals today.
- Labels inside cards → 13 px, normal case. They share the 11 px capitals style today.
- Card gap → stays 12 px. 8 px between separate cards looks crowded.
- Per-screen sizes → fixed here, not later: it is a swap of numbers, and it leaves one rule.
- 9 px holiday-swap marker in the calendar grid → stays; it has to fit in a day cell.

## Likely failures

- Long names or ₹ crores at 280 px and 150% text → no spill or overlap (all phases)
- Labels typed in lower case, hidden by the capitals until now → each one read and corrected (phase 1)
- Sections inside a tighter stack end up with uneven gaps → measured (phase 2)
- Sign-in with the keyboard open → the focused field stays visible (phase 3)

## Phase 1 — Text scale
Status: shipped (669ce18)
Files: `src/ui/theme/tokens.rs`, `src/ui/primitives/{text,section_header,stat_tile,avatar}.rs`,
`src/ui/patterns/link_grid.rs`, `src/features/attendance/ui/bunk_card.rs`, `src/ui/gallery.rs`
Risky: no
Scope: headings are readable and numbers calmer. Number tiles 40 to 28; section headings 11 to 15;
card labels 11 to 13; quick-link names 18 to 16; the 32 px step removed and its two users (bunk planner number, large avatar) moved to 28.
Done when: no `--fs-xl` left in `src`; section headings and labels show in normal case in the gallery;
tests, lint and the layout check pass.

## Phase 2 — Spacing
Status: shipped (802ce49)
Files: `src/ui/primitives/{section,section_header}.rs`, `src/ui/layout/screen.rs`, `src/ui/gallery.rs`
Risky: no, but it moves things on every screen that has sections.
Scope: a clear pause before each new group. Extra space above a section unless it comes first.
Done when: in the gallery the measured gap is 24 px before a section, 8 px under its heading and
12 px between cards; the first section on a screen has no extra gap; checks pass.

## Phase 3 — Screens with their own sizes
Status: shipped (69b56f7)
Files: `src/features/auth/ui/onboarding.rs`, `cgpa/ui/planner.rs`, `exam_schedule/ui/timeline.rs`,
`faculty/ui/screen.rs`, `mess/ui/{meal_items,week_sheet}.rs`
Risky: no; sign-in is styling only.
Scope: these screens match the rest.

| Screen | Now | New |
|---|---|---|
| Sign-in name / title | 32 / 24 (28 and 24 on short screens) | 28 / 22 (22 on the shortest) |
| CGPA planner figure | 28 fixed | 28 token |
| Exam countdown / "Today" / date / title | 44 / 26 / 26 / 16 | 40 / 28 / 28 / 16 token |
| Faculty arrow | 20 text character | the shared arrow icon |
| Mess pills / week date / day and meal / items | 17 / 20 / 18 / 17 | 16 / 22 / 18 token / 16 |

Paddings of 7, 10 and 13 px in Mess and Faculty move to 8 and 12.
Done when: the only hard-coded px text sizes in `src/features` are the calendar marker; the sign-in
keyboard check passes; Mess week and Faculty rows are in the gallery.

## Phase 4 — Shared components
Status: shipped (e7bf117, d07546e, da817d4)
Files: `src/ui/primitives/{card,empty_state,icon,list_row,sheet,skeleton}.rs`, `src/ui/patterns/action_menu.rs`,
Calendar and Timetable top bars, pop-up titles, Courses/Faculty/Updates loading
Risky: no
Scope: short pop-up titles with the course name below, at most two top bar buttons with the rest under
More options, a labelled Today button, one main card style, plain icon rows, smaller empty states, and
loading rows shaped like the list. Section headings use the theme's heading typeface.
Done when: tests, lint and the layout check pass in four themes. Not tapped through in the running app.
