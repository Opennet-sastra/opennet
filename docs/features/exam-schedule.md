# Exam schedule

One clean, sortable, groupable table of the student's exams. It shows which
exam is today or next, and how many days are left.

> Status: **skeleton only.** Types and signatures live in
> `src/features/exam_schedule/`, and every body is `todo!()`. The feature is
> not wired into `main.rs` / `app.rs` yet.

## Contents

1. Purpose
2. Table spec
3. Behaviour
4. Data and where it comes from
5. UI tree
6. States
7. Interactions
8. Skeleton file map
9. `DataTable` props this feature needs
10. Testing
11. Pitfalls — do not replicate
12. Open questions

---

## 1. Purpose

Per user spec, the screen must be a **super clean table**. It answers three questions:

1. When is my next exam, and how many days are left?
2. What is the full list, by date or by exam type?
3. Did anything change since I last looked? (A toast tells the user when it does.)

The screen also gives the Home "Today" tile an **exam today / next exam** hint
(`exam_schedule::use_exam_hint()` → `ExamHint`).

---

## 2. Table spec

### Columns

| # | Column (`ExamColumn`) | Content | Align | Width | Sort key | Notes |
|---|---|---|---|---|---|---|
| 1 | `Date` | `08 Dec` (tabular numerals) | left | fixed 64 px | `SortKey::Date` (default, asc) | Hidden when `GroupBy::Date`, because the sticky header already shows the date. "TBA" if unparsable. |
| 2 | `Day` | `Mon` | left | fixed 40 px | — | Computed from the date (`logic::weekday_of`), never taken from the portal. |
| 3 | `Time` | `10:00–13:00` + muted `FN`/`AN` | left | fixed 104 px | (part of Date sort) | Falls back to the raw portal string if parsing fails. |
| 4 | `Course` | **code** (mono, bold) on line 1, name on line 2 (1 line, ellipsis) | left | flex 1, min 140 px | `SortKey::Course` | The only flexible column. |
| 5 | `Kind` | `Badge` (CIA = Info, End-sem = Primary, Lab = Warning, Other = Neutral) | center | fixed 72 px | `SortKey::Kind` | Hidden when `GroupBy::Kind`. |
| 6 | `Venue` | `Hall 3 · Seat 41` | left | fixed 96 px | — | **Hidden while no row has a venue or seat.** sastrakit doesn't provide these yet. |
| 7 | `Countdown` | `Today` / `Tomorrow` / `in 5 d` / `3 d ago` / `TBA` | right | fixed 72 px | — | Uses `CountdownCell` tones (see below). |

Only the column headers sort, and only `Date`, `Course` and `Kind` are
sortable. Tapping the active header flips the direction. Tapping another
header switches to it in ascending order. Every sort is stable, and ties
break by date, then start time, then course code. **Undated rows always sort
last**, whatever the direction.

### Grouping (`GroupBy`, toolbar pills: Date | Type | None)

- **Date** (default): one group per calendar date. The header reads
  `Mon, 08 Dec · in 8 days`. Several exams on the same day share one header.
- **Type**: groups always appear in the order CIA → End-sem → Lab → Other,
  whatever the sort. The header reads `End-sem · 6 exams`. Inside each group,
  rows follow the current sort.
- **None**: a flat table. The Date and Day columns are visible.
- Group headers are **sticky** (`position: sticky; top: 0` inside the table
  scroller, below the TopBar). They have an opaque `surface_alt` background
  so rows don't show through.
- The group-by choice is remembered per device (per-viewer convenience).

### Row tones

| `ExamStatus` | Treatment |
|---|---|
| `Past` | Text `text_muted` at about 55 % opacity, no badges in colour. **Collapsed by default** behind a "Show past (n)" chip. When shown, past rows are listed after the upcoming ones in date-asc mode. |
| `Today` | `primary` tinted row background, a 3 px left accent bar and a solid `Today` countdown pill. The header group gets the same accent. |
| `Next` | Every exam on the **earliest date after today**. The row gets a subtle `surface_alt` background and a `Primary` outline countdown. |
| `Upcoming` | Default. |
| `Undated` | Default, with "TBA" in the Date and Countdown columns. |

Countdown pill tones: Today = Primary solid, Tomorrow = Warning, ≤ 7 days =
Info, otherwise muted text with no pill.

### Responsive rules

Breakpoint: the table's **own width** (measured), not the window width.
Compact applies below **480 px**.

| Width | Changes |
|---|---|
| ≥ 720 px | All visible columns. Course name gets its own line under the code with no truncation. |
| 480–719 px | Venue folds under the course name as a muted third line (if present). |
| < 480 px (compact) | `Day` merges into `Date` (`Mon 08`). `Time` shows only `FN`/`AN` (the full time appears in the row's expanded detail). `Kind` becomes a 6 px coloured dot before the code. The countdown is shortened (`5d`, `Today`). Venue only appears in the expanded detail. Horizontal page scroll is never allowed. |

In compact mode, tapping a row expands it in place to show the full time,
venue/seat, the raw portal status note and the kind label. Only one row is
expanded at a time.

---

## 3. Behaviour

- **Normalisation** (`logic::normalize`):
  - Trim every field.
  - Parse the date as `dd-mm-yyyy`, `dd/mm/yyyy` or `yyyy-mm-dd`. Never use a
    locale parser.
  - Parse the time into `ExamTime`. The session (FN/AN) comes from the start
    time when the portal has no label.
  - Drop exact duplicate rows and rows with no course code.
  - Classify each exam with `ExamKind`.
- **Classification**:
  - Use the explicit kind from sastrakit once it provides one (missing).
  - Otherwise, if the code is a lab course in the timetable, the exam is `Lab`.
  - Otherwise it is `EndSem`.
  - The portal page that sastrakit scrapes (`scrape_exam_schedule`) is the
    end-semester schedule. CIA rows will only appear once sastrakit scrapes a
    CIA source.
- **Status**:
  - `days_left = date − today`.
  - 0 means `Today`.
  - Below 0 means `Past`.
  - All exams on the minimum positive date are `Next`.
  - "Today" is a signal that ticks at local midnight, so the highlight moves
    without a refresh.
- **Changes → toast**:
  - On each sastrakit update with non-empty `changes`, show a toast
    (`use_toast().show(.., Tone::Info)`).
  - If one change happened: `"MA101 moved to Mon 08 Dec"`, `"New exam: CS204 on Tue 09 Dec"`
    or `"PH102 removed from schedule"`.
  - If several happened: `"3 exam dates changed"`.
  - No toast on first load, and no toast when only unchanged rows reordered.
  - Changed rows get a small `Updated` badge until the screen is next opened.
- **Home hint** (`logic::exam_hint`):
  - `Today(exams)` if any exam is today.
  - Otherwise `Next { exam, days_left }`.
  - Otherwise `None`.
  - Home renders: Today tile = "Exam today" (status `DayStatus::Exam`), and a
    sub-line with "Next exam in N days".
- **Refresh**:
  - Pull-to-refresh calls `service::request_refresh`, which asks sastrakit to
    prioritise the exams slice.
  - Registered under the refresh key `"exams"`.
  - The feature never fetches, caches or retries on its own.

---

## 4. Data and where it comes from

| Need | Source | Status |
|---|---|---|
| Date, time, course code, course name | `sastrakit::PortalData.exams: Vec<ExamScheduleItem { date, time, code, description, status }>` | **available** (strings, unparsed) |
| Portal 5th column (`status`) | same | Available. Meaning unclear (shown as a muted note in the detail, never as a kind). |
| Exam kind (CIA / End-sem / Lab) | — | **missing**: sastrakit needs `kind` on `ExamScheduleItem`, or one list per source. Interim: timetable lab codes + default `EndSem`. |
| CIA exam dates | — | **missing**: no CIA schedule scraper. The academic calendar (`PublicData.calendar`) only has CIA *windows*, not per-course dates. |
| Venue / seat | — | **missing** from the portal scrape. The column is hidden until it exists. |
| Persistence across launches | sastrakit `Storage` | **missing**: `Storage` is in-memory only. Per user spec, sastrakit must persist. |
| Change events (added / rescheduled / removed) | — | **missing**: needs `Storage::subscribe()` (or a `SyncService` event stream) that emits per-slice diffs. Interim: re-read after `SyncService::refresh()` and run `logic::diff`. |
| Refresh priority | — | **missing**: needs a sastrakit priority hint. Interim: `SyncService::refresh()`. |
| Lab course codes | timetable feature (`Course` / lab slots) | available once timetable lands |
| Today's date | device clock at the edge → `LocalDate` (timetable model) | — |

---

## 5. UI tree

```
ExamScheduleScreen                      ui/screen.rs
└─ Screen { title: "Exam schedule", back, on_refresh, subtitle: "Updating…"? }
   ├─ ExamBanners                       ui/banners.rs   (Banner Warning / Danger)
   ├─ NextExamCard                      ui/next_card.rs (Card + Text + Badge)
   ├─ ExamToolbar                       ui/toolbar.rs   (Tabs Pills + Chip "Show past (n)")
   └─ ExamTable                         ui/table.rs
      └─ crate::ui::DataTable
         ├─ header row  ← columns::visible_columns / header_label / sort_key
         ├─ group header (sticky) × ExamGroup
         └─ row × ExamRow  (tone from ExamStatus)
            └─ ExamCell × column        ui/cells.rs (CountdownCell, Badge)
```

---

## 6. States

| State | Render |
|---|---|
| `Loading` (sastrakit has nothing yet) | A `Skeleton` table: header plus 5 rows shaped like real rows. No spinner. |
| `Ready`, rows present | Table |
| `Ready`, 0 exams | `EmptyState { Neutral, icon: calendar, "No exams scheduled", "Dates appear here as soon as the portal publishes them." }` |
| `Ready`, all exams past | `EmptyState { Neutral, "No upcoming exams" }` with a "Show past (n)" action. Past rows stay collapsed until it is tapped. |
| Refreshing with data | Keep the table. TopBar subtitle shows "Updating…". |
| Refresh failed, data present | Table + `Banner { Warning, "Couldn't refresh" }` |
| Failed, no data | `EmptyState { Danger, action_label: "Retry" }` |
| No session | `Banner { Danger, "Log in" }` → `Route::Login` |
| Offline | Shell `OfflineBanner` only. Show cached rows and no error. |

---

## 7. Interactions

| Action | Result |
|---|---|
| Tap a sortable header | Sort by that column, or flip the direction if it is already active. |
| Group pills | Change `group_by` (remembered). |
| "Show past (n)" chip | Toggle `show_past`. |
| Tap row (compact) | Expand or collapse the detail for that row. |
| Tap `NextExamCard` | Scroll that row into view and flash its highlight. |
| Pull down | `state::refresh` → sastrakit priority refresh. |

---

## 8. Skeleton file map

```
src/features/exam_schedule/
├─ mod.rs          layering doc; re-exports ExamScheduleScreen, use_exam_hint
├─ model.rs        ExamKind, Session, ExamTime, ExamKey, Exam, ExamStatus, ExamRow,
│                  GroupBy, SortKey, SortDir, ExamGroup, ExamChange, ExamHint
│                  (reuses timetable LocalDate / ClockTime / Weekday)
├─ logic.rs        parse_date, parse_time, weekday_of, classify, normalize,
│                  days_between, build_rows, sort_rows, group_rows,
│                  countdown_label, exam_hint, change_toast, diff (interim)
├─ service.rs      ExamScheduleError, ExamUpdate, read_exams, subscribe,
│                  request_refresh, Subscription
├─ state.rs        LoadState, ExamScheduleState, ExamScheduleDerived,
│                  use_exam_schedule_provider, use_exam_schedule, use_exam_hint, refresh
└─ ui/
   ├─ mod.rs
   ├─ screen.rs     ExamScheduleScreen
   ├─ banners.rs    ExamBanners
   ├─ next_card.rs  NextExamCard
   ├─ toolbar.rs    ExamToolbar
   ├─ table.rs      ExamTable (DataTable wiring)
   ├─ columns.rs    ExamColumn, visible_columns, sort_key, header_label
   └─ cells.rs      ExamCell, CountdownCell
```

Wiring (later): add `pub mod exam_schedule;` in `src/features/mod.rs`, a
`Route::ExamSchedule`, call `use_exam_schedule_provider()` once at the shell
(so Home can read `use_exam_hint()`), and point `HomeTarget::ExamSchedule` at it.

---

## 9. `DataTable` props this feature needs

`crate::ui::DataTable` is being added by another task. This feature relies on:

| Prop | Type (sketch) | Why |
|---|---|---|
| `columns` | `Vec<ColumnDef { key, label, align: Start/Center/End, width: Fixed(px)/Flex(min_px), sortable: bool }>` | Column spec above |
| `groups` | `Vec<RowGroup<K> { key, title, subtitle: Option<String>, tone: Option<Tone>, rows: Vec<K> }>` (or a flat `rows` when ungrouped) | Grouping |
| `sticky_group_headers` | `bool` | Sticky date/type headers |
| `sticky_header` | `bool` | The column header stays visible |
| `render_cell` | `Callback<(RowKey, ColumnKey), Element>` | Feature-owned cells |
| `row_tone` | `Callback<RowKey, RowTone { Default, Dimmed, Highlight(Tone), Accent(Tone) }>` | Past dimmed, Today/Next highlight |
| `sort` / `on_sort` | `Option<(ColumnKey, SortDir)>` / `EventHandler<ColumnKey>` | Header-tap sorting (state stays in the feature) |
| `expanded` / `on_row_click` / `render_expanded` | `Option<RowKey>` / `EventHandler<RowKey>` / `Callback<RowKey, Element>` | Compact row detail |
| `on_width` (or a `compact: bool` driven by a `use_element_width` hook) | `EventHandler<f64>` | The breakpoint is the table width |
| `scroll_to` | `Option<RowKey>` | NextExamCard tap |
| `loading_rows` | `Option<usize>` | Skeleton table |
| `dense` | `bool` | Mobile row height ≈ 44 px |

The table must use tokens only (`surface`, `surface_alt`, `border`, `Space`,
`FontSize`) and must never scroll horizontally on a phone.

---

## 10. Testing

The `logic.rs` functions are pure, so unit-test them with these cases:

- **Date formats:** all three formats, plus junk input. Junk must give `None`, not a panic.
- **Time parsing:** `"10:00 AM - 01:00 PM"`, `"FN"`, `"2.00 PM to 5.00 PM"`, and an empty string.
- **Midnight rollover:** a Today exam becomes Past.
- **`Next` ties:** several exams on the same next date must all be `Next`.
- **Stable sorting:** undated rows must stay last in both sort directions.
- **Grouping order:** Type grouping follows CIA → End-sem → Lab → Other.
- **`diff`:** added, removed, rescheduled and time-only changes.
- **`change_toast`:** one-change and many-change wording.

---

## 11. Pitfalls — do not replicate

1. **Treating an empty response as a session error.** The old flow treated
   "0 exams, but the cache had some" as session expiry. It threw, then
   swallowed the error and returned the cache. A genuinely cleared schedule
   (end of semester) could never show. Session detection belongs in sastrakit,
   not in a heuristic on row count.
2. **Three overlapping caches.** There was a module-level preload, an
   in-hook cache read and a service fallback. All three read the same key and
   raced to set state. Per user spec there is one source: sastrakit storage.
3. **Errors that both return data and throw.** The service returned the
   cache on any failure, and *also* threw on session errors. Callers could not
   tell stale data from fresh. Use `stale_error` alongside the data instead.
4. **Double fetch on open.** The hook fired a background load on mount, and
   the screen *also* called `refresh()` on mount, which forced a network hit
   every time the screen opened. Here, opening the screen only reads storage.
5. **Locale and `new Date(str)` fallback.** Unknown formats went through the
   platform date parser, which is timezone-shifted and engine-dependent. Use
   explicit formats only. Never let a bad date drop or misplace a row.
6. **Portal order shown as-is.** Rows were never sorted, grouped or compared
   with today. There was no past dimming, no next highlight and no countdown.
7. **`"-"` placeholders as data.** Missing fields became the string `"-"`,
   which then flowed into keys and the widget. Keep `Option` and render "TBA"
   at the edge.
8. **Mislabelled column.** The portal's 5th column was shown as "session".
   Its meaning is unverified. Don't present it as the FN/AN session or the
   exam type.
9. **Index-based row keys** (`code-idx`). Reordering re-mounted rows. Key rows
   by `ExamKey`.
10. **Hard-coded `examType: "End Semester"`** for a payload shape that never
    occurs. Kind must come from data, or be classified explicitly.
11. **Debug logging and emoji logs in the data path,** an unused imported
    error reporter, and a deprecated wrapper export nobody called. Leave
    these out.
12. **Platform-specific header refresh button on web only,** with a 500 ms
    fake delay before the refresh flag cleared. Use the shell's
    `Screen { on_refresh }` everywhere.
13. **A widget-promotion modal pushed from inside the feature screen.**
    Promotion prompts, if ever wanted, belong to the shell.

---

## 12. Open questions

- What does the portal's 5th column contain in practice ("Regular" /
  "Arrear"?). If it marks arrear exams, it should become an `Arrear` badge.
- Will sastrakit expose CIA schedules (per course), or only CIA windows from
  the calendar? If only windows, should those show as one "CIA I week" group row?
- Should past exams auto-hide entirely after the semester ends (all past for more than 14 days)?
