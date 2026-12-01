# Timetable

The student's weekly class timetable. It has a day view and a week view, shows
the current and next class, finds free slots, lets the user make local edits,
and can send optional class reminders.

> Status: **skeleton only.** Types and signatures are in
> `src/features/timetable/`, with every body still `todo!()`. The module isn't
> wired into `main.rs` yet. This needs `src/features/mod.rs` with
> `pub mod timetable;` and `mod features;` in `main.rs`. It also needs the
> `crate::ui` design system, which is being built in parallel.

---

## Contents

1. [Purpose](#purpose)
2. [Behaviour](#behaviour)
3. [Time logic and edge cases](#time-logic-and-edge-cases)
4. [Data needed and sources](#data-needed-and-sources)
5. [UI tree](#ui-tree)
6. [States](#states)
7. [Interactions](#interactions)
8. [Skeleton file map](#skeleton-file-map)
9. [Room for friends' timetables](#room-for-friends-timetables)
10. [Tests to write](#tests-to-write)
11. [Pitfalls: do not replicate](#pitfalls-do-not-replicate)

---

## Purpose

- Answer "where do I need to be now, and what's next?" in under a second.
- Show the week at a glance.
- Fix what the portal gets wrong without waiting for the portal. This covers
  split-batch labs listed on several days, slots that are wrong, and Saturdays
  that follow another weekday's order.
- Be the single place for all time and slot logic. The home "Today" card,
  reminders and the planned friends' timetables
  ([friends-timetable.md](../friends-timetable.md)) all reuse it.

## Behaviour

### Day view (default)
- Mon–Sat tabs. The view opens on **today**, or on Monday when today is Sunday.
  Swiping changes the day.
- The list shows class cards, plus free and lunch cards. Consecutive free
  periods are merged into one card ("Free · 2:00–4:15").
- The list is trimmed to the span from the first to the last occupied period
  (lunch counts as occupied). A day with no classes shows a reason-aware empty
  state.
- The running slot gets a **Now** badge. This applies only on the tab whose
  date is today.

### Week view
- A grid: rows are periods (with times) and columns are Mon–Sat. Each cell
  shows the course code and room. A two-hour lab is drawn as one merged cell.
- Today's column and the running cell are highlighted. Tapping a cell opens
  the day view for that day.
- The header has ‹ › to change week. Changing week matters because Saturday
  day orders and holidays differ from week to week.

### Current / next class
- The `NowBanner` at the top shows one of these:
  - "In DBMS · ends in 22 min · next: OS at 11:00 (LTC-204)"
  - "Break · OS starts in 9 min"
  - "First class at 8:45"
  - "Done for today · Next: Mon 8:45 DBMS"
  - "Holiday: Pongal"
- The same data drives `TodayCard` on the home screen.
- The ticker re-renders exactly at the next period start or end, and at
  midnight. It doesn't poll. It also refreshes when the app returns to the
  foreground.

### Free slots
- `free_blocks(day)` merges free and lunch periods into blocks. A short break
  between periods doesn't split a block.
- `common_free_blocks(&[days])` and `free_together_at` are written now for
  "free together" with friends. With no friends they are simply unused.

### Edits and overrides (all local, layered on top of portal data)
| Edit | Scope | Effect |
|---|---|---|
| **Lab day preference** | per lab course | A split-batch lab is kept only on the chosen day. Its 2-hour block moves there if needed. |
| **Slot override** | weekly `(day, period)` | Puts a given course in the slot, or marks it Free. Applied last, so it always wins. |
| **Day order** | per date | "This date follows Wed order" or "No classes". Takes precedence over the calendar. |
| **Course note** | per course code | A free text note, such as the faculty cabin. Max 120 chars. Shown as a chip on class cards. |

Order of application: portal entries → infer lab partner hours → lab
preferences → slot overrides → resolve the day order per date → lunch/free →
trim.

**Lab setup prompt.** `labs_needing_choice` lists lab courses that appear on
more than one day and have no **valid** preference. A preference is invalid
when it is missing, or when it names a day the lab never runs on. When the
list is non-empty, show a dismissible card ("Pick your lab days"). Don't
auto-open a modal. Dismissing it is stored in edits, not in timing hacks.

### Reminders (new; opt-in)
- Off by default. The lead time is 5, 10 or 15 minutes before class start.
- `plan_reminders` builds one reminder per **class start**. Consecutive
  periods of the same course, such as a lab block, give only one reminder.
  Planning covers the next N days (7 is suggested), skips no-class and unknown
  days, and drops times already past.
- The service replaces all reminders whenever the inputs change: timetable,
  edits, calendar, or settings. Each reminder id is `date+period`, so
  rescheduling never duplicates.
- Platform support is **missing**. Dioxus mobile has no local notifications
  API, so the sheet shows "Not available on this device" until a
  plugin/bridge exists.

### Out of scope
Club and event integrations, the fresher/orientation timetable, the Android
home-screen widget, and attendance status per slot. Attendance belongs to the
attendance feature, which can join on `(date, PeriodNo)`.

## Time logic and edge cases

All of this lives in `logic/` as pure functions. "Now" comes in as a
`LocalDateTime`; `service::local_now()` is the only place the clock is read.

### Bell schedule (`BellSchedule::standard()`, 1-based periods)
| P | Time | Notes |
|---|---|---|
| 1 | 08:45–09:45 | lab block 1–2 |
| 2 | 09:45–10:45 | |
| — | 10:45–11:00 | break |
| 3 | 11:00–12:00 | lab block 3–4 |
| 4 | 12:00–13:00 | lunch candidate #1 |
| 5 | 13:00–14:00 | lunch candidate #2, lab block 5–6 |
| 6 | 14:00–15:00 | |
| — | 15:00–15:15 | break |
| 7 | 15:15–16:15 | lab block 7–8 |
| 8 | 16:15–17:15 | |

Store times as 24-hour `ClockTime(minutes)`. Never parse "1:00" with
AM/PM guesses. Check this table against the real portal page when the
timetable scraper lands (the friends doc sketch uses different times). If the
portal provides times, prefer them.

### Rules
- **Current period:** `start <= t < end`. At exactly 09:45, P2 is current and
  P1 is not. During a break nothing is current: the status is `Break { next }`
  and must not be blank.
- **Next boundary:** the smallest period start or end greater than `now`,
  otherwise the next midnight. Fire the timer slightly after the boundary, a
  few ms late, never early.
- **Midnight rollover:** "today", the tab dot, `NowStatus` and the displayed
  week (if it was "this week") all change at 00:00.
- **Sunday:** `NoClassesToday(Sunday)`. The default tab is Monday and the
  default week is the *upcoming* week (`teaching_week_start`).
- **Day order per date** (`day_order_for`): user override, then calendar
  source, then default. The default is Mon–Fri following themselves, Sunday
  with no classes, and **Saturday as `Unknown`** (not "no classes"), so the
  UI can ask. The rule applies to weekday holidays and exam days too, not only
  Saturdays.
- **Swapped Saturday:** the Saturday tab renders the followed weekday's slots,
  but its `date` is the Saturday. The "Now" highlight compares **dates**, so
  only the Saturday tab lights up, never the Monday tab.
- **Parsing a weekday label:** match whole words only ("Mon", "Monday",
  "45 - Wed"). "Month" must not count as Monday. Unknown text gives `Unknown`.
- **Lunch:** this is computed *after* lab inference, preferences and
  overrides. Use the first lunch candidate with no class. If both candidates
  have classes there is no lunch slot, which is valid.
- **Trimming:** trim to the first and last occupied period *after*
  resolution, so a lab moved to an early slot isn't cut off.
- **Lab pairs:** a lab listed in only one hour of its block gets its partner
  hour inferred (`SlotSource::InferredLabPair`). This is skipped when the
  partner holds a non-lab class, already holds the same lab, or has a user
  override.
- **Multiple entries in one slot** (split batches): prefer an entry that
  resolves to a known course, then the one matching the lab preference for
  that day, then the first in stable order.
- **Course resolution:** try in order:
  1. The code before a batch suffix ("CSE305R01-A" → "CSE305R01").
  2. A case-insensitive exact name match (some payloads put the name in the
     cell).
  3. A code-shaped token (`[A-Z]{2,}\d{3,}…`).

  Unresolved non-placeholder text still renders as a class titled with the
  raw text. It is never shown as Free.
- **Placeholders:** "", "-", "--", "NIL", "NA", "N/A", "Free", "Free Hour" and
  "Free Period" all count as empty.
- **Per-slot room and faculty** override course defaults, which matters for
  labs.
- **Colours:** `course_color_index(code)` is a stable hash modulo the palette
  size.
- **Countdown rounding:** count minutes up ("ends in 1 min" at 59 s left).
  Never show "0 min".
- **Next class across days:** search forward day by day, resolving each
  week's day order, up to a horizon of 7 days. Return `None` if nothing is
  found, which shows no "Next" line.

## Data needed and sources

At sastrakit rev `28f3083`:

| Data | Needed for | Source |
|---|---|---|
| Timetable cells (day, period, subject, room, faculty) | everything | **missing**: no timetable scraper in sastrakit (see the friends doc table). Add `Timetable`/`TimetableSlot` to `domain` + student-portal scraper + `SyncService` accessor; `service::refresh` returns `NotSupportedYet` until then. |
| Registered courses (code, name) | names, lab detection | Partly available: `PortalData.attendance[*].{code, description}`, or `course_history` filtered to the current semester. Faculty and room per course are **missing**, so take them from the timetable cells. |
| Current semester | rejecting a stale cache | `PortalData.profile.semester` (`StudentProfile`) |
| Period times | bell schedule | **missing** from the portal data. Use the app constant `BellSchedule::standard()`. |
| Day order per date (holidays, exams, Saturday orders) | swapped Saturdays, holidays | **missing**: `PublicData.calendar` is only `CalendarEntry { event, date_range, pdf_url }`, which isn't per-day and isn't structured. Needs a sastrakit calendar parser (PDF/table → `CalendarDay`). Until then the **user day-order override** is the source. |
| Lab preferences, overrides, notes, reminder settings | edits | Local only. Needs persistent app storage: sastrakit `Storage` is in-memory (task 05), so the app must persist `UserEdits` itself, for example as a JSON file in the app data dir. |
| Snapshot cache | offline-first | Same as above. Keep `fetched_at` so the UI can show "updated …". |
| Local date/time + timezone | everything "now" | Needs a clock crate (`chrono` with `clock`, or `time` with `local-offset`). It is used only in `service::local_now()`. |
| Local notifications | reminders | **missing** platform API |

Convert sastrakit's future `Timetable` into `model::Timetable` in
`service.rs`. Keep the app model independent so that friends' timetables from
the parent portal map into the same type.

## UI tree

```text
TimetableScreen                       (provides TimetableState)
├── TimetableHeader                   title, ‹ week ›, Day|Week Tabs (pill), ⟳, ⋮ menu
├── StaleBanner?                      refresh failed, showing cached data
├── NowBanner                         current / break / next / done / holiday
├── LabSetupCard?                     "Pick your lab days" (dismissible) → LabDaysSheet
├── [view = Day]
│   ├── DayTabs                       Mon … Sat, today dot, selected
│   ├── DayOrderNote?                 "Follows Wed order" / "Holiday" / "Unknown — set"
│   └── DayView
│       ├── ClassCard*                name, time, room, faculty, lab tag, Now/Edited badges, note chip
│       ├── FreeCard*                 free / lunch block (+ "free with …" later)
│       └── NoClassesDay              (when empty) reason + "Set day order"
├── [view = Week]
│   └── WeekView → WeekCell*          merged lab cells, today column, running cell
└── ActiveSheet (one of)
    ├── SlotEditorSheet               course list + Free + Reset
    ├── CourseNoteSheet               text field + counter
    ├── LabDaysSheet                  per-lab allowed-day picker
    ├── DayOrderSheet                 Mon..Fri order / No classes / Reset
    └── RemindersSheet                toggle + lead minutes

TodayCard (home screen)               now/next + remaining classes today
```

Design-system parts used (`crate::ui`): Card, ListRow, Badge, Banner, Button,
EmptyState, Skeleton, Sheet, Switch, TextField, and Tabs/TabItem/TabsVariant.
The Day/Week toggle and the lab-day and day-order pickers use `Tabs` with the
`Pill` variant. `DayTabs` uses `Tabs` with `highlight` set to today.

## States

| State (`LoadState`) | UI |
|---|---|
| `Loading` (no cache) | `TimetableLoading` skeleton. No fake "no classes" text. |
| `Ready { refreshing: true }` | Data plus a small spinner in the header. The data is not replaced by a loader. |
| `Ready { last_error: Some }` | Data plus `StaleBanner` ("Couldn't refresh · updated 3 d ago"). |
| `Empty` | `TimetableEmpty` ("No timetable published yet") with Retry. |
| `Failed(NotSupportedYet)` | EmptyState: "Timetable isn't available yet". No retry spam. |
| `Failed(SessionExpired)` | "Session expired" with a Log in button. |
| `Failed(Offline)` | "Can't reach the portal" with Retry. |
| `Failed(Parse)` | "Timetable format changed. Please report." Never show partial data. |
| Day has no slots | `NoClassesDay` with the reason: Sunday, holiday, exams, or unknown Saturday (CTA to set it). |

## Interactions

| Action | Result |
|---|---|
| Tap a day tab or swipe | `select_day`. The selection resets to today when the tab regains focus or the date changes. |
| Day/Week toggle | `set_view`. The choice is remembered for the session. |
| ‹ › week, or tap the week label | `shift_week(±1)` / `shift_week(0)` |
| Refresh button / pull | `refresh`. Cached data stays visible. An empty result never overwrites a non-empty cache. |
| Long-press a card / ⋯ | `SlotEditorSheet` → `set_slot_override` |
| Tap a note chip | `CourseNoteSheet` → `set_course_note`. The note is saved on Done, not on every keystroke. |
| Tap `DayOrderNote` / "Set day order" | `DayOrderSheet` → `set_day_order` |
| Menu → Lab days / Reminders | the matching sheet |
| Tap a week cell | switch to the day view on that day |
| Tap `TodayCard` | open the timetable tab |

Every edit is persisted right away and triggers reminder re-planning.

## Skeleton file map

```text
src/features/timetable/
├── mod.rs            module wiring; re-exports TimetableScreen, TodayCard
├── model/            plain data types (re-exported from model/mod.rs)
│   ├── time.rs       Weekday, TEACHING_DAYS, ClockTime, LocalDate(Time), PeriodNo,
│   │                 PeriodSlot, BellSchedule
│   ├── source.rs     Owner, Course, RawEntry, Timetable
│   ├── calendar.rs   NoClassReason, DayOrder, CalendarDay
│   ├── edits.rs      LabDayPreference, SlotOverride(Kind), UserEdits,
│   │                 ReminderSettings, Reminder
│   ├── schedule.rs   SlotSource, ClassInfo, SlotKind, ResolvedSlot, DaySchedule,
│   │                 WeekSchedule
│   └── derived.rs    NowStatus, UpcomingClass, FreeBlock, LabChoice, ViewMode
├── logic/            pure functions (re-exported from logic/mod.rs)
│   ├── clock.rs      BellSchedule::standard, period_at, next_boundary_after, lab_pair, …
│   ├── dates.rs      weekday_of, add_days, teaching_week_start, parse_weekday_label,
│   │                 day_order_for
│   ├── resolve.rs    placeholder/course resolution, is_lab_course, clean_room,
│   │                 course_color_index, normalize_timetable, sanitize_note
│   ├── build.rs      infer_lab_partners → apply_lab_preferences → apply_slot_overrides
│   │                 → lunch_period / resolve_day → build_week; labs_needing_choice
│   ├── now.rs        now_status, is_now, next_class, default_tab
│   ├── free.rs       free_blocks, common_free_blocks, free_together_at
│   └── reminders.rs  plan_reminders
├── service.rs        TimetableService (sastrakit + local persistence +
│                     notifications), TimetableError, local_now()
├── state.rs          TimetableState signals, LoadState, OpenSheet, provider,
│                     ticker, memos, actions
└── ui/
    ├── mod.rs
    ├── screen.rs             TimetableScreen, ActiveSheet
    ├── header.rs             TimetableHeader
    ├── day_tabs.rs           DayTabs
    ├── day_note.rs           DayOrderNote
    ├── now_banner.rs         NowBanner
    ├── day_view.rs           DayView
    ├── week_view.rs          WeekView, WeekCell
    ├── class_card.rs         ClassCard
    ├── free_card.rs          FreeCard
    ├── states.rs             TimetableLoading/Empty/Failed, StaleBanner, NoClassesDay
    ├── slot_editor_sheet.rs  SlotEditorSheet
    ├── course_note_sheet.rs  CourseNoteSheet
    ├── lab_days_sheet.rs     LabDaysSheet
    ├── day_order_sheet.rs    DayOrderSheet
    ├── reminders_sheet.rs    RemindersSheet
    └── today_card.rs         TodayCard (home)
```

Key `logic` functions (all re-exported from `logic/mod.rs`):

- **Clock:** `period_at`, `next_period_after`, `next_boundary_after`, `lab_pair`
- **Dates:** `weekday_of`, `add_days`, `teaching_week_start`,
  `parse_weekday_label`, `day_order_for`
- **Resolution:** `is_placeholder_subject`, `resolve_course`,
  `course_code_of`, `is_lab_course`, `clean_room`, `course_color_index`,
  `normalize_timetable`
- **Pipeline:** `infer_lab_partners` → `apply_lab_preferences` →
  `apply_slot_overrides` → `lunch_period` / `resolve_day` → `build_week`
- **Now:** `now_status`, `is_now`, `next_class`, `default_tab`
- **Free:** `free_blocks`, `common_free_blocks`, `free_together_at`
- **Setup:** `labs_needing_choice`
- **Reminders:** `plan_reminders`

## Room for friends' timetables

- `Owner::{Me, Friend { reg_no }}` is on `Timetable` and `WeekSchedule`. All of
  the `logic` functions are owner-agnostic.
- A friend's timetable uses the same `build_week` with `UserEdits::default()`
  plus calendar data, because a friend's lab days are unknown. `ClassCard` has
  `read_only` to hide note and edit affordances.
- `FreeCard.free_with`, `free_together_at` and `common_free_blocks` are the
  hooks for the friends doc's "Now" list and "Free together".
- Keep friend state out of `TimetableState`. The friends module builds its own
  `WeekSchedule`s and passes them in.

## Tests to write

These go next to each `logic/*.rs` file, as `#[cfg(test)]` with a fixed clock:

- **`period_at` edges:** 08:44 gives none; 08:45 gives P1; 09:45 gives P2;
  10:50 gives none (break); 17:15 gives none.
- **`now_status`:** before the first class, in a class, in a break, in lunch,
  after the last class, Sunday, holiday, unknown Saturday.
- **`next_boundary_after`:** mid-period, during a break, after the last
  period, which should give midnight.
- **`day_order_for`:** user beats calendar beats default; weekday holiday;
  Saturday "45 - Wed"; "month" is not Monday.
- **Swapped Saturday:** only the Saturday tab is `is_now`.
- **Lunch:**
  - both candidates free → P4
  - P4 taken → P5
  - both taken → none
  - a lab inferred into P4 → P5
- **Lab inference:**
  - a lone lab hour gets its partner
  - no inference over a non-lab class
  - no inference over an override
- **Lab preference:**
  - the lab moves to the preferred day
  - collision with a non-lab class skips the move
  - an invalid preferred day is reported by `labs_needing_choice`
- **Override precedence:** an override beats both the portal and the
  preference.
- **`is_lab_course`:** "Collaborative Robotics" is not a lab; "DBMS
  Laboratory" is.
- **`resolve_course`:** batch suffix, name match, code token; a short code
  doesn't substring-match a longer one.
- **`free_blocks`:** a break doesn't split; lunch is included.
- **`plan_reminders`:**
  - a lab block gives one reminder
  - past times are skipped
  - holidays are skipped
  - ids are stable

## Pitfalls: do not replicate

Requirement: these were observed in prior art and must not come back.

1. **Times as display strings with an AM/PM guess.** For example, "1:00 - 2:00"
   was parsed with "hours 1–5 are PM". Use typed `ClockTime` in 24-hour form.
2. **Breaks treated as nothing.** The current-period lookup returned nothing
   between 10:45–11:00 and 3:00–3:15, so no "now/next" appeared. Model breaks
   explicitly (`NowStatus::Break`).
3. **Mixed 0- and 1-based periods** across timetable and attendance
   (`hour === period + 1` scattered around). This feature uses one convention:
   1-based `PeriodNo`.
4. **Two divergent Saturday day-order parsers.** One used regex word matches;
   the other used `includes("mon")`. One honoured holiday/exam/event types and
   the other only holidays. There must be one `day_order_for`, used everywhere.
5. **Holidays checked only for Saturdays** on the timetable screen. Weekday
   holidays and exam days still showed classes.
6. **The week grid highlighted the followed weekday's column** (Monday on a
   swapped Saturday). On Sunday it fell back to "Mon" and highlighted Monday's
   current period. Compare dates, not weekday keys.
7. **Lunch computed from raw entries** *before* lab inference and moves. A lab
   inferred into the lunch candidate silently removed lunch. Visible-range
   trimming was also done on raw entries, which could cut off moved labs.
8. **Lab detection by substring "lab"** matched "collaborative" and
   "available". Three copies used different keyword sets (with and without
   "practical"). Use one `is_lab_course` with whole-word matching.
9. **Substring course matching** (`raw.includes(code)`) can bind a cell to
   the wrong course. Use the ordered rules above.
10. **Course colour by list position.** Colours shuffled when the order
    changed. Hash the code instead.
11. **Settings auto-prompt built from storage flags, in-memory refs and
    "suppress for 1200 ms" timers** to dodge effect races. Derive "needs lab
    setup" purely, and show a dismissible card instead.
12. **Duplicate lab-filtering logic** for a secondary surface (the widget)
    that filtered without moving labs, so it disagreed with the screen. Every
    surface must consume `build_week`.
13. **Error handling that overwrote messages.** A friendly offline message was
    replaced by the raw exception text. Errors were set even when cached data
    was shown, and an "empty payload → use cache" path reported success. Use
    the `LoadState` and `TimetableError` categories.
14. **Module-level mutable maps** for "selected day per session", and
    `todayDayName` memoised once, so it went stale across midnight. Derive
    from `now`.
15. **"Yay!! No classes Today" for every empty list**, including loading
    failures and unknown Saturdays. Empty states must say why.
16. **A dead `labOverrides` field** was always mapped to `[]` but threaded
    through every function, and a bundled calendar JSON was keyed on a
    multi-line column header string. Don't carry unused inputs or brittle
    keys.
17. **Per-keystroke debounced writes to a remote server** for course
    notes. Notes are local, and are saved on Done.
18. **Polling or coarse intervals for "now".** Keep the single
    boundary-aligned timer. That idea was good.
