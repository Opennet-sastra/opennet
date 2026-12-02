# Mess menu

Shows students what their hostel mess is serving. Per user spec, this is the
most important daily-use feature: open the app and see the current or next meal
on the home dashboard, without hunting for it.

- **No screen and no tab.** The primary UI is one card on the home dashboard
  (`MessCard`). Tapping it opens a bottom sheet with the whole week
  (`MessWeekSheet`).
- The hard part is the **odd/even week rotation**. Each mess has two weekly
  menus, and the app has to know which one applies to a given date. The rule is
  in "Week parity" below.

Skeleton: `src/features/mess/` (not yet wired into `main.rs` or the home screen).

## Data model (`model.rs`, `model/view.rs`)

| Type | Meaning |
|------|---------|
| `MessId(String)` | Server id (`boys_mess`, `girls_mess`). Opaque. Never parsed for meaning. |
| `MessInfo { id, name, match_keywords }` | One selectable mess, plus the lowercase keywords that map portal hostel or mess names to it. |
| `WeekParity { Odd, Even }` | Which of the two menus applies. |
| `WeekAnchor { monday, parity }` | "The Mon–Sun week starting `monday` is `parity`." |
| `RemoteAnchors { anchors, published_on }` | Anchors published by the server (more than one is allowed, e.g. a reset each semester). |
| `UserPin { anchor, set_on }` | The user's correction, with a date so that a later server fix takes over. |
| `AnchorSource { Remote, UserPin, BuiltIn }` | Where the effective anchor came from. |
| `MealKind { Breakfast, Lunch, Snacks, Dinner }` | The four meals, in serving order. |
| `MealWindow { kind, start, end }` | Serving window `[start, end)` as `ClockTime` (IST). |
| `MealTimings { regular, holiday }` | Two window sets (see the table below). |
| `Diet { Veg, Egg, NonVeg, Unknown }` | Marker for each item. `Unknown` until the data source provides it. |
| `MenuItem { name, diet }` | One dish. Kept as a list entry, never a joined string. |
| `Meal { kind, items }` | Kept even when `items` is empty (shown as "Not listed"). |
| `DayMenu { weekday, meals, special }` | One weekday of one parity, with an optional "special" line. |
| `MessMenu { mess, odd, even, timings, anchors, revision }` | Full snapshot for one mess. Both weeks are fetched together. |
| `MessPrefs { mess_override, pin }` | Persisted user choices. |
| `MealSlot { date, window, parity, holiday_timing }` | One concrete meal occurrence. |
| `MealPhase { Serving{minutes_left}, Upcoming{minutes_until} }` | Where `now` sits relative to a slot. |
| `MessCardView`, `MessCardState` | What the home card renders. |

Dates and times reuse `timetable::model::{LocalDate, LocalDateTime, ClockTime, Weekday}`.
Day arithmetic reuses `timetable::logic::{weekday_of, add_days, clock, format_clock}`.
Holidays come from `academic_calendar::logic::is_holiday`.

## Meal windows

Per user spec, these are the same for every mess and every weekday. The only
variation is between regular days and holidays.

| Meal | Regular day | Holiday (Sunday or published holiday) |
|------|-------------|----------------------------------------|
| Breakfast | 07:00 – 08:45 | **08:00 – 10:00** |
| Lunch | 11:45 – 14:00 | 11:45 – 14:00 |
| Snacks | 17:30 – 18:30 | 17:30 – 18:30 |
| Dinner | 19:15 – 20:45 | 19:15 – 20:45 |

Rules:

- A day is a **holiday for timing purposes** if it is a Sunday, or if
  `academic_calendar::logic::is_holiday(cal, date)` is true
  (`DayKind::Holiday`). If the calendar is not loaded or has no row for that
  date, use regular timings.
  - **Open question:** should `Vacation` days also use holiday timings? The
    previous behaviour only looked at holidays. Confirm before changing this.
- Windows are `[start, end)`: start inclusive, end exclusive, the same as
  `timetable::logic::period_at`. At 20:45 dinner is over.
- Timings are part of the server bundle (`MessMenu.timings`), so a mess can
  change them without an app release. `logic::default_timings()` is the bundled
  fallback.
- Each day's timing set is resolved **for that day's own date**. After Saturday
  dinner, Sunday's breakfast is shown as 08:00, not 07:00.
- The previous behaviour had no per-weekday or per-mess differences in timing.
  Menus differ per mess and per parity only.

## Week parity (the hard part)

### How the previous behaviour worked (and why it was fragile)

There were **three different week calculations, and they disagreed with each other**:

1. **Calendar formula (app).** `week = ceil((dayOfYear + jan1Weekday − 1) / 7)`,
   where `jan1Weekday` counts Sunday as 0. This gives Monday-start weeks, and
   week 1 is the week containing 1 January. The parity was **inverted**: an even
   week number meant the "odd" menu. The code comment claimed the opposite.
   When 1 January falls on a Sunday, that day is "week 0".
2. **Calendar formula (Android widget).** It used Java `WEEK_OF_YEAR` with
   `Locale.US`, which gives Sunday-start weeks, and the last days of December
   count as week 1 of the next year. Same inversion. So it disagreed with (1) on
   Sundays and around New Year.
3. **Pinned week (what was actually used).** On first launch the app silently
   pinned the week as **"even", whatever the real week was**. After that it
   counted week boundaries from the pin's timestamp, using
   `floor((utcDays + 4) / 7)` (Sunday-start weeks in **UTC**), plus 1 if the
   **local** time was Sunday at or after 20:45. The calendar formula was only
   used after the user unpinned, and by the global refresh.

The intent is clear from (3): **the mess week runs Monday to Sunday and switches
after Sunday dinner.** The implementation did not do that:

- **(3) double-counts the switch on Sunday.** In IST the index changes at
  Sunday 05:30 (UTC midnight), again at 20:45, and then goes back by one at
  Monday 00:00. Simulated for 5–7 Dec 2026: Sat N → Sun 05:30 N+1 → Sun 20:45
  N+2 → Mon 00:00 N+1. As a result, **all three Sunday meals showed next week's
  menu**, and from 20:45 until midnight "tomorrow's breakfast" came from the
  wrong week. Every flip also overwrote the pin timestamp, so the errors built
  on each other.
- **(1) breaks at some year boundaries,** because week numbers restart on
  1 January. Simulated:
  - In the week of 26 Dec 2022, Mon–Sat showed one parity and Sunday 1 Jan 2023
    showed the other. The week after repeated the parity.
  - 25–31 Dec 2028 and 1–7 Jan 2029 both come out "even".
  - The same thing happens again around 2033/34.
- Everything used **device-local time** (and UTC in one place), not IST.
- The default "even" pin was never reconciled with anything authoritative. A
  user who never touched the toggle was right or wrong depending on the week
  they installed the app.

### New rule (per user spec)

```
mess week     = Monday 00:00 .. Sunday 23:59, IST
week_parity(date, anchor) =
    anchor.parity            if weeks_between(anchor.monday, date) is even
    anchor.parity.flip()     otherwise
weeks_between(a, d) = (day_number(monday(d)) − day_number(monday(a))) / 7   // exact
parity uses rem_euclid(2), so dates before the anchor work too
```

- **No week-of-year numbers.** The rotation is continuous across year
  boundaries and leap years.
- **No time of day.** "Switches after Sunday dinner" follows from computing the
  parity from the **date of the meal being shown**. After Sunday 20:45 the next
  meal is Monday breakfast, and Monday is in the new week. Nothing is served
  between 20:45 and midnight, so no special case is needed.
- **Sunday belongs to the week that started on the Monday before it.** This is
  `mess_week_monday`. It is *not* `timetable::logic::teaching_week_start`, which
  jumps forward on Sundays.
- **Holidays, exams and vacations do not shift the rotation.** The previous
  behaviour never shifted it either. If a mess restarts the cycle (for example
  at the start of a semester), the server publishes an extra anchor; no code
  change is needed.
- **IST only.** `service::now_ist()` is UTC + 5:30 and does not depend on the
  device timezone. It is the only clock read in the feature.

### Choosing the anchor (`effective_anchor`)

Checked in this order:

1. **User pin**, if `pin.set_on >= remote.published_on` (or there is no remote
   anchor). The pin records the week the user was **looking at** in the sheet,
   not "now". So a correction made on Sunday night while viewing Monday's
   breakfast pins the correct week.
2. **Remote anchors** (`MessMenu.anchors`): use `governing_anchor`. That is the
   latest anchor whose week starts on or before the date's week. If every anchor
   is later than the date, use the earliest one.
3. **Built-in anchor**: Monday **2026-11-30 = Even**. This anchor reproduces the
   previous calendar formula exactly for every date from 2023-01-01 to
   2028-12-31 (checked by simulation). The two rules first diverge on
   2029-01-01, where the old formula repeats "even". **Confirm with the real
   mess before release.**

A newer remote anchor always wins over an older pin. This way a server fix
reaches everyone, and a stale pin never sticks around forever.

### Edge cases

| Case | Behaviour |
|------|-----------|
| Sunday (any time) | Same parity as the Monday–Saturday before it. |
| Sunday after 20:45 | The card shows Monday breakfast with **Monday's** parity (flipped). |
| Mid-week | No change; parity is constant within a week. |
| Year boundary (31 Dec → 1 Jan on any weekday) | Continuous. Same parity if both dates are in the same Mon–Sun week, otherwise flipped. |
| 1 January on a Sunday | No "week 0"; it belongs to the week of 26 December. |
| Leap day | Plain day arithmetic; 29 Feb has the same parity as the Monday before it. |
| Semester start or reset | A new remote anchor. Without one, the rotation continues. |
| Holidays and vacation | Do not affect parity. They affect breakfast timing only. |
| Date before the anchor | Works, because of `rem_euclid`. |
| Device timezone not IST, or clock near midnight | All values derive from `now_ist()`. |
| Pin older than the remote anchor | The remote anchor wins. The sheet shows the source as "Automatic". |
| Remote anchor not on a Monday | Rejected by `parse_bundle`, and the previous cache is kept. |

## Test cases (pure; `logic`)

The week tests use the built-in anchor (2026-11-30 Even) unless stated otherwise.

**`day_number` / `mess_week_monday` / `weeks_between`**

- `day_number(1970-01-01) = 0`
- `day_number(2026-11-30) = 20787`
- `mess_week_monday(2026-12-06 Sun) = 2026-11-30`
- `mess_week_monday(2026-11-30 Mon) = 2026-11-30`
- `mess_week_monday(2027-01-01 Fri) = 2026-12-28`
- `mess_week_monday(2023-01-01 Sun) = 2022-12-26`
- `weeks_between(2026-11-30, 2026-11-23) = -1`
- `weeks_between(x, x) = 0`
- `weeks_between` is exact across 29 Feb 2028.

**`week_parity`**

| Date | Weekday | Expected |
|------|---------|----------|
| 2026-11-23 | Mon | Odd |
| 2026-11-29 | Sun | Odd |
| 2026-11-30 | Mon | Even |
| 2026-12-06 | Sun | Even |
| 2026-12-07 | Mon | Odd |
| 2026-12-31 | Thu | Even |
| 2027-01-03 | Sun | Even |
| 2027-01-04 | Mon | Odd |
| 2028-02-28 | Mon | Odd |
| 2028-02-29 | Tue | Odd |
| 2028-03-06 | Mon | Even |
| 2028-12-31 | Sun | Even |
| 2029-01-01 | Mon | Odd (the old formula said Even here; this is a regression guard) |
| 2022-12-31 | Sat | Odd |
| 2023-01-01 | Sun | Odd (same week as 2022-12-31) |
| 2023-01-02 | Mon | Even |
| 2099-12-31 | Thu | Odd |

Property tests:

- For any date `d`, `week_parity(d + 7 days) == flip(week_parity(d))`.
- All seven days of a Mon–Sun week have the same parity.

**`governing_anchor` / `effective_anchor`**

- Anchors `[2026-07-06 Odd, 2027-01-04 Odd]`:
  - date 2026-12-31 uses the first anchor (→ Even).
  - date 2027-01-05 uses the second (→ Odd).
- All anchors after the date: the earliest is used.
- An empty list returns `None`.
- Pin `set_on` 2026-12-02 vs remote `published_on` 2026-12-01: the pin wins.
- Same pin vs remote `published_on` 2026-12-03: the remote wins.
- Neither a pin nor a remote anchor: `BuiltIn`.
- `pin_for(2026-12-06 Sun, Odd, today)` has `anchor.monday = 2026-11-30`.

**`current_or_next`** (regular day unless marked holiday)

| Now | Expected |
|-----|----------|
| 06:30 | Breakfast, `Upcoming{30}`, today |
| 07:00 | Breakfast, `Serving{105}` |
| 08:44 | Breakfast, `Serving{1}` |
| 08:45 | Lunch, `Upcoming{180}` (end is exclusive) |
| 10:00 | Lunch, `Upcoming{105}` |
| 13:59:30 (minute 13:59) | Lunch, `Serving{1}`; minutes are rounded up, never `0` |
| 18:30 | Dinner, `Upcoming{45}` |
| 20:45 | Tomorrow's breakfast, `Upcoming{615}` (when tomorrow is a regular day) |
| Sat 21:00, Sunday next | Sunday breakfast at **08:00**, `Upcoming{660}` |
| Sun 21:00 | Monday breakfast, with Monday's parity (flipped from Sunday's) |
| Holiday 07:30 | Breakfast `Upcoming{30}` (holiday breakfast starts at 08:00) |
| Holiday 09:59 | Breakfast `Serving{1}` |
| 23:59 | Tomorrow's breakfast |
| 00:00 | Today's breakfast |

**`meal_for` / `day_menu`**

- Chooses the `odd` or `even` list by `slot.parity`, and the day by `weekday_of(slot.date)`.
- A missing day or meal returns `None`, which the card shows as "Not listed".

**`resolve_mess` / `chosen_mess`**

- Mess name "VINAYA MESS" → boys.
- Mess name "MH MESS" → girls.
- Empty mess name with hostel "Rajalakshmi Vihar" → girls.
- Hostel "Anasuya" → boys.
- Both empty → `None`.
- Unknown hostel → `None` (never defaults to boys).
- An override always wins.
- No portal hostel and no override → `None`.

**`next_refresh_at`**

- 10:00 → 10:45 (60 minutes before lunch, when the countdown starts).
- 12:00 → 12:01.
- 20:44 → 20:45.
- 21:00 → 00:00 (next day).
- On a holiday at 06:00 → 07:00 (60 minutes before the 08:00 breakfast).

**Formatting**

- `format_window(07:00–08:45)` = "7:00 – 8:45 AM"
- `format_window(11:45–14:00)` = "11:45 AM – 2:00 PM"
- `format_minutes(5)` = "5 min"
- `format_minutes(60)` = "1 h"
- `format_minutes(65)` = "1 h 05 min"

**`parse_bundle`** (service; pure function)

- Rejects 6 days, overlapping windows, or an anchor on a Wednesday.
- Accepts a meal with no items.
- An unknown diet string becomes `Unknown`.

## Home card spec (`ui::card::MessCard`)

Placement: on the home dashboard, directly **below "Today's classes"** (the most
time-sensitive widgets go first). The card is shown to everyone. Day scholars
see the compact "choose" state, not a blank space.

States, derived by `logic::card_state(now, …)`:

| Time / condition | Header | Body |
|------------------|--------|------|
| No cache and fetching | Skeleton, same height | – |
| No cache and fetch failed | "Mess menu unavailable" | Short reason and a Retry button |
| No mess known (day scholar or unmapped hostel) | "Mess menu" | "Choose your mess" row; tap opens `MessPickerSheet` |
| 00:00 → breakfast start | **Breakfast** · badge "In 1 h 20 min", or "At 7:00 AM" when more than 60 minutes away | Window line, then items |
| During a meal | **Lunch** · badge **"Now serving"** (Success tone) · "25 min left" | Window "11:45 AM – 2:00 PM", then items |
| Between meals | **Next: Snacks** · "In 40 min" / "At 5:30 PM" | Window, then items |
| After dinner (≥ 20:45) | **Breakfast · Tomorrow** · "At 7:00 AM", or 8:00 if tomorrow is a holiday | Tomorrow's items, using tomorrow's parity |
| Meal has no items | As above | "Not listed" in muted text |

Every ready card shows:

- the mess name;
- a small parity badge ("Even week");
- up to 6 items with diet dots, then "+N more";
- the day's `special` line, if there is one.

Tapping the card opens the week sheet on `slot.date`.

**Refresh:** the card text depends only on `now`. `use_mess_ticker` arms **one**
timer for `logic::next_refresh_at` and re-arms it each time it fires:

- every minute only while a meal is being served, or within 60 minutes of a
  meal starting;
- otherwise at the next meal start, meal end, or midnight.

It also updates when the app returns to the foreground. There is no fixed
polling interval, which respects the home pitfall "don't add timers to home
widgets".

**Integration with home** (home files are not edited here; do this when wiring):

- Provide `use_mess_provider(MessService::new()?, portal)` at the app root,
  next to the calendar provider.
- Render `crate::features::mess::MessCard {}` in `HomeScreen` after
  `TodayClassesCard`. It reads its own state through `use_mess()`.
- `HomeSummary` does not need a mess field. The card is self-contained and
  always time-derived, like the calendar's `UpcomingCard`.
- Add `MessWeekSheet {}` once, in the home screen tree. Only one overlay is
  open at a time, as the app shell rule requires.
- Pull-to-refresh on home also calls `use_mess().refresh(false)`, concurrently
  with the portal sync.
- The home model has its own `Weekday` type. The mess feature uses the
  timetable `Weekday`, so convert at the boundary if needed.

## Full-week view

Per user spec, keep it simple. Here are two options.

**A. Day-picker sheet (recommended).** This is a bottom `Sheet` with:

- Title: "Mess menu · Boys Mess". Subtitle: "Week of 30 Nov · Even week".
- A `Tabs` (Pill) row Mon–Sun, labelled with the dates of that mess week.
  - The default tab is the card's slot date: today, or tomorrow after dinner.
  - On Sunday night it opens on Monday of the next week.
- The body: four meal sections for the selected day. Each shows:
  - the meal name;
  - the time window for **that date**, so holiday breakfast appears where it
    applies;
  - the items, with diet dots;
  - a "Now" or "Next" badge, on today only.
- Header buttons `‹ ›` step one week at a time. The parity is re-derived; there
  is no separate odd/even toggle to get out of sync.
- A small "Wrong week?" link opens `ParityFix`. It pins the shown week to the
  other parity, or resets to automatic when a pin exists.

This option suits phones, supports one-handed use, reuses `Tabs`, `Sheet` and
`Section`, and shows real dates, so holidays read correctly.

**B. Compact grid sheet.** A `DataTable` with 7 rows (days) × 4 columns (meals).
Each cell is a 2-line ellipsis, and tapping a cell expands it. The whole week
is visible at once, but item lists are long and the grid is cramped below
400 px. Consider it later for wide layouts only.

**Recommendation: A.** It is clear on phones, has the fewest components, and the
parity is always derived from the dates shown, so the user never chooses
odd/even by hand except to make a correction.

## Data source and caching

**Previous behaviour:**

- REST: `GET /mess/v2/menu/{hostel}/{week}` returned
  `{ hostel, week, total_items, menu }`. `menu` was either:
  - an object `day → meal → { food: [..] }`, with an optional per-day `special`; or
  - an array of `{ hostel, week, day, meal, food[], global_rating?, total_ratings?, updatedAt? }`.
- One week was fetched at a time, and cached per `(mess, week)`.
- The cache was "fresh" for only 2 minutes, then refreshed in the background
  (stale-while-revalidate). On a network error it fell back to the stale cache.
- There was **no veg/non-veg data** (only dish names) and no ratings in the UI.

**New design (per user spec): Supabase, the same project as the academic calendar.**

- Schema (applied):
  [`supabase/migrations/20261202010000_mess_menu.sql`](../../supabase/migrations/20261202010000_mess_menu.sql).
  It is read-only for the anon key (RLS `select` only, writes revoked), and it
  tracks changes the same way as the academic calendar.
  - `messes(id, name, mess_keywords[], hostel_keywords[], timings jsonb, sort_order, active, updated_at)`.
    `timings` is `{"regular": {"breakfast": ["07:00","08:45"], …}, "holiday": {…}}`.
  - `mess_week_anchors(mess_id, monday, parity)`. The database rejects an
    anchor that isn't a Monday. Seeded with the built-in anchor, 2026-11-30 = even.
  - `mess_menu(mess_id, parity, weekday 1..7 ISO, meal, items jsonb)`.
    `items` is `[{"name": "Idly"}, …]` in serving order. An optional `"diet"`
    (`veg` | `egg` | `non_veg`) is filled in over time; a missing diet means `Diet::Unknown`.
  - `mess_revisions(mess_id, revision)`: a view over `messes.updated_at`. Any
    change to a mess's menu or anchors bumps it.
  - There is no per-day `special` column yet (the source CSVs have none), so
    `DayMenu.special` stays `None`.
- RPC `mess_bundle(p_mess_id)` returns **one mess: both parities, the timings and
  the anchors in one snapshot**:
  `{revision, mess: {id, name}, timings, anchors: [{monday, parity}], menu: [{parity, weekday, meal, items}]}`.
  The menu is tiny (2 × 7 × 4 lists), and each mess is pulled on its own.
- Seed data: `supabase/seed/mess_menu.sql`, generated from the CSVs in
  `tools/mess/data/` by `python3 -I tools/mess/menu_csv_to_sql.py tools/mess/data --out supabase/seed/mess_menu.sql`
  (tests: `python3 -m unittest discover -s tools/mess`). To change a menu, edit
  the CSV, regenerate, and run the seed as the postgres role. The seed is
  idempotent. Items are split on `|`, trimmed, and kept in order.
  `python3 -I tools/mess/compact_seed.py tools/mess/data --out /tmp/mess_compact.sql`
  writes a seed half the size, for the SQL editor or the Supabase MCP server. It also
  prints a verification query and the md5 and count the query must return.
- **Refresh:** on app start and on pull-to-refresh, read the one-row revision
  first. Download the bundle only when the revision has changed (the same
  pattern as the calendar). There is no 2-minute TTL, and no refetch when the
  week changes, because both weeks are already cached.
- **Offline:**
  - The file cache `mess/<mess_id>.json` renders on first paint.
  - Writes are atomic.
  - If parsing fails, the previous cache is kept.
  - With no cache and no network, the card shows its error state.
- **Veg / non-veg:** `Diet` on each item, defaulting to `Unknown` (no dot). The
  data entry side fills it in over time.

### Choosing the user's mess

1. `MessPrefs.mess_override`, set in `MessPickerSheet`.
2. The portal: `PortalData.hostel: Option<HostelDetails>`. Match
   `resolve_mess(mess_name, hostel_name, directory)` against `mess_name` first,
   then against `hostel_name`.
3. Otherwise `None`. Day scholars and unknown hostels see "Choose your mess".
   **Never silently default to the boys' mess.**

### Mess directory

This is the bundled default; the server list replaces it. The keywords come
from the previous mapping.

| Mess id | Name | Mess-name keywords | Hostel-name keywords |
|---------|------|--------------------|----------------------|
| `boys_mess` | Boys Mess | `vinaya`, `boys` | `vinaya`, `anasuya`, `sadananda`, `ahalya`, `arundhathi` |
| `girls_mess` | Girls Mess | `mh`, `girls`, `ladies` | `paramanand`, `rajalakshmi`, `sandipani`, `kamadhenu`, `vashista` |

Match whole words or prefixes, case-insensitive. `mh` must not match inside
another word.

### Out of scope

- The meal feedback portal link.
- Ratings.
- The Android home-screen widget. A later widget must call the same `logic`
  functions and must not re-implement them.

## Skeleton file map

| File | Contents |
|------|----------|
| `src/features/mess/mod.rs` | Module wiring; re-exports `MessCard`, `MessWeekSheet`, `MessState`, providers |
| `model.rs` | Ids, parity, anchors, pin, meal kinds and windows, timings, diet, items, day/week menu, prefs |
| `model/view.rs` | `MealSlot`, `MealPhase`, `MessCardView`, `MessCardState` |
| `logic.rs` | Re-exports of the pure logic |
| `logic/week.rs` | `day_number`, `mess_week_monday`, `week_dates`, `weeks_between`, `week_parity`, `governing_anchor`, `builtin_anchor`, `effective_anchor`, `parity_on`, `pin_for` |
| `logic/meals.rs` | `default_timings`, `uses_holiday_timing`, `windows_for`, `current_or_next`, `day_menu`, `meal_for`, `format_window`, `format_minutes` |
| `logic/card.rs` | `card_state`, `next_refresh_at` |
| `logic/pick.rs` | `default_directory`, `resolve_mess`, `chosen_mess` |
| `service.rs` | `MessService` (Supabase + file cache), `parse_bundle`, prefs load/save, `now_ist` |
| `state.rs` | `MessState` signals, provider, `use_mess_card`, `use_mess_ticker`, and the actions refresh / choose_mess / pin_week / clear_pin / open_sheet |
| `ui/card.rs` | `MessCard` (home), `ReadyBody`, `PhaseBadge` |
| `ui/week_sheet.rs` | `MessWeekSheet`, `DayMeals`, `ParityFix` |
| `ui/meal_items.rs` | `MealItems`: item list with diet dots |
| `ui/mess_picker.rs` | `MessPickerSheet` |

## Pitfalls — do not replicate

Week parity:

- **Several independent week calculations** (the app formula, the widget's
  `WEEK_OF_YEAR`, and the pin propagation) that disagreed on Sundays and around
  New Year. Keep one pure function, used by everything.
- **Week-of-year parity**, which restarts every 1 January and breaks the
  alternation in some years (2022/23, 2028/29, 2033/34). It also had a
  "week 0" when 1 January is a Sunday.
- **Inverted parity with a comment saying the opposite.** Name the anchor
  explicitly instead.
- **Mixing a UTC day count with a local Sunday-20:45 check.** Sunday's meals
  showed next week's menu, and the week flipped three times between Sunday
  05:30 and Monday 00:00.
- **Silently pinning "even" on first launch**, and re-stamping the pin every
  time it flipped. A pin is a dated user correction. Stale pins lose to newer
  server anchors.
- **"Now/next" highlights hidden unless the viewed week equalled the pinned
  week.** Highlights depend only on the date.

Time:

- **Device-local time.** Use IST throughout.
- **End-inclusive windows.** At exactly 20:45 dinner showed as "now".
- **After dinner, the screen returned "nothing".** Meanwhile a separate preview
  card switched to the next day only at 22:00, so it showed *today's* breakfast
  as "next" from 20:45 to 22:00.
- **A "smart" 60-second interval that only started if the screen mounted near a
  meal,** leaving a stale status otherwise. Use one re-armed timer from
  `next_refresh_at`.
- **The holiday check mapped a weekday name onto a Sunday-start "current
  week",** so a day picked on Sunday resolved to the wrong date. Work with real
  dates everywhere.

Data:

- **A zoo of hostel ids** (`vinaya_boys`, `girls`, `''`, `boys_mess`,
  `girls_mess`) with three different normalisers. Unknown hostels and day
  scholars **silently got the boys' menu**. Use one `MessId`, one resolver, and
  return `None` when unknown.
- **The cache hydration step tried "any likely key"** (both messes, both weeks)
  to avoid a spinner, and could flash another mess's menu.
- **A 2-minute cache freshness window,** so almost every open hit the network.
  There was also cache-shape migration code. Use a revision check.
- **Items flattened into one comma-joined string.** Meals with no items were
  dropped, which shifted the index-based meal matching.
- **A dead home preview card** that read a cache key nothing wrote. Don't ship
  widgets that have no data path.
