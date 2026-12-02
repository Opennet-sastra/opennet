# Academic calendar

Status: skeleton only (`src/features/academic_calendar/`). Every body is `todo!()`. Not wired into `main.rs` or `route.rs` yet.

## Purpose

1. A screen that shows the official academic calendar for the student's programme. It has a month view, an agenda list, filters, search, a highlighted "today", the upcoming events, and private notes per date.
2. **The single source of truth** for:
   - the day order of any date: which weekday's timetable runs, or no classes and why
   - holidays
   - exam days and windows
   - semester start and end dates

   Timetable, attendance (bunk planner, semester progress), home and the hostel/mess features all read this data from here. None of them parse or infer calendar data themselves.

Per user spec, the data comes from **Supabase**, not from sastrakit. It is read over PostgREST over HTTPS with the anon key, and the app caches it locally per calendar track. sastrakit has nothing to do with the calendar (see `docs/sastrakit-requirements.md`).

## User-facing behaviour

- **Programme (track) choice.** Each campus publishes one calendar per group of programmes, for example "B.Tech / M.Tech / MBA / MCA" or "B.Tech I Year". On first run the screen asks the user to "Choose your programme". The choice is pre-selected from the profile: the first-year track for freshers, otherwise the first track of the student's campus. The choice is global, so every consumer uses the same track. It can be changed from the TopBar Settings action.
- **Month view** (default):
  - The grid starts on Monday.
  - The day numbers are tinted by day kind: holiday or vacation, exam, no classes, or instructional.
  - Today has a ring. The selected date is filled.
  - A Saturday that follows another weekday's order shows a small caption, for example "Wed".
  - Each cell shows up to 3 category dots and a dot when it has a note.
  - Prev/next buttons and a horizontal swipe change the month.
  - The initial month is today's month. If the calendar doesn't cover today, the nearest covered month is shown instead.
- **Day detail** (below the grid): the full date and the day status, for example "Classes · follows Wednesday", "Holiday — Pongal" or "No data for this date". It also lists the events on that date (multi-day windows included) and the personal note, with Add/Edit.
- **Agenda mode** (Month / Agenda pill toggle): the month's events in date order, each with "Today", "in 3 days" or "Ongoing". Past rows are muted. Tapping a row selects its date and returns to the month view.
- **Filters** (agenda): All · Exams · Holidays · Fests · Deadlines.
- **Search** (TopBar action): searches titles and notes across the whole track, plus dates ("14", "14 Jan", "2027-01-14"). An empty query lists the upcoming events. Upcoming results come first, then past ones, most recent first. Picking a result selects that date.
- **Today** (TopBar action): jumps to today's month and selects today.
- **Legend** (info action): what each colour, ring, caption and dot means.
- **Notes:** private, device-only, one per date. Saving a blank note deletes it.
- **Home widget `UpcomingCard`:** next holiday, next exam, "N working days left" in the current semester, and up to 3 upcoming events. Tapping it opens the calendar.
- Pull-to-refresh forces a re-download. Coming back to the foreground runs a cheap revision check through the shell's refresh registry.

Excluded: the club/event feed and fee-due merging. Fee dates belong to the fees feature. If fees wants them on the calendar, it passes them in as extra markers.

## Supabase schema (proposal)

> Applied version: [`supabase/migrations/20261202000000_academic_calendar.sql`](../../supabase/migrations/20261202000000_academic_calendar.sql). It differs from the proposal below in three ways: `updated_at` is set by triggers, every child insert/update/delete bumps `calendars.updated_at` (so `calendar_revisions` reads that one column), and RLS allows `select` only, with writes revoked from `anon`/`authenticated`.

Rules:

- Anon access is read-only through RLS (`select` only). Writes go through the dashboard or the service role.
- A date with no `calendar_days` row is **unknown**. It is never an implicit holiday.

```sql
create type calendar_day_kind as enum ('instructional','holiday','exam','no_classes','vacation');
create type calendar_event_category as enum ('exam','holiday','fest','deadline','academic','notice');
create type calendar_exam_kind as enum ('cia1','cia2','cia3','lab','end_semester','arrear','other');
create type calendar_term as enum ('odd','even');

-- One published calendar = one track (several programmes share it).
create table calendars (
  id          text primary key,              -- 'tnj-ug', 'tnj-ug-1', 'kmb-ug'
  campus      text not null check (campus in ('thanjavur','kumbakonam')),
  label       text not null,                 -- 'B.Tech / M.Tech / MBA / MCA'
  audience    text not null,                 -- picker group heading
  first_year  boolean not null default false,
  sort_order  smallint not null default 0,
  active      boolean not null default true,
  updated_at  timestamptz not null default now()
);

-- Teaching status per date (the day-order truth).
create table calendar_days (
  calendar_id          text not null references calendars(id) on delete cascade,
  date                 date not null,
  kind                 calendar_day_kind not null,
  follows_weekday      smallint check (follows_weekday between 1 and 5), -- ISO, Mon=1
  instructional_day_no smallint,
  label                text,                 -- 'Pongal', 'CIA II'
  updated_at           timestamptz not null default now(),
  primary key (calendar_id, date),
  check (kind = 'instructional' or follows_weekday is null)
);

-- Labelled events, single day or window (multiple per date allowed).
create table calendar_events (
  id          bigint generated always as identity primary key,
  calendar_id text not null references calendars(id) on delete cascade,
  title       text not null,
  category    calendar_event_category not null,
  exam_kind   calendar_exam_kind,
  starts_on   date not null,
  ends_on     date not null,
  note        text,
  updated_at  timestamptz not null default now(),
  check (ends_on >= starts_on),
  check ((category = 'exam') = (exam_kind is not null))
);
create index on calendar_events (calendar_id, starts_on);

-- Explicit semester bounds (never inferred).
create table calendar_semesters (
  calendar_id   text not null references calendars(id) on delete cascade,
  academic_year text not null,               -- '2026-27'
  term          calendar_term not null,
  starts_on     date not null,               -- first instructional day
  ends_on       date not null,               -- last instructional day
  exams_start   date,
  exams_end     date,
  updated_at    timestamptz not null default now(),
  primary key (calendar_id, academic_year, term),
  check (ends_on >= starts_on)
);

-- Cheap change detection. Deletions must bump calendars.updated_at
-- (a trigger on delete), otherwise max() can go backwards or miss them.
create view calendar_revisions as
select c.id as calendar_id,
       greatest(c.updated_at,
         coalesce((select max(updated_at) from calendar_days      d where d.calendar_id = c.id), c.updated_at),
         coalesce((select max(updated_at) from calendar_events    e where e.calendar_id = c.id), c.updated_at),
         coalesce((select max(updated_at) from calendar_semesters s where s.calendar_id = c.id), c.updated_at)
       )::text as revision
from calendars c;

-- Whole track in one consistent read.
create function calendar_bundle(p_calendar_id text) returns json
language sql stable as $$
  select json_build_object(
    'revision',  (select revision from calendar_revisions where calendar_id = p_calendar_id),
    'days',      coalesce((select json_agg(d order by d.date) from (select date, kind, follows_weekday, instructional_day_no, label from calendar_days where calendar_id = p_calendar_id) d), '[]'),
    'events',    coalesce((select json_agg(e order by e.starts_on, e.id) from (select id, title, category, exam_kind, starts_on, ends_on, note from calendar_events where calendar_id = p_calendar_id) e), '[]'),
    'semesters', coalesce((select json_agg(s order by s.starts_on) from (select academic_year, term, starts_on, ends_on, exams_start, exams_end from calendar_semesters where calendar_id = p_calendar_id) s), '[]')
  );
$$;
```

Queries (all requests send the `apikey: <anon>` and `Authorization: Bearer <anon>` headers):

| Purpose | Request |
|---|---|
| Track list | `GET /rest/v1/calendars?select=id,campus,label,audience,first_year,sort_order&active=is.true&order=campus,sort_order` |
| Revision check | `GET /rest/v1/calendar_revisions?calendar_id=eq.<id>&select=calendar_id,revision` |
| Full track | `POST /rest/v1/rpc/calendar_bundle` with body `{"p_calendar_id":"<id>"}` |

The app downloads whole snapshots per track, about 365 day rows plus around 100 events, which is a few tens of KB. It doesn't sync incrementally, so deletions need no tombstones.

Sync policy:

1. Show the cache immediately.
2. Then, if the cache is older than 12 h, on foreground, or on pull-to-refresh, check the revision and download only when it changed. Pull-to-refresh always downloads (`force`).
3. A payload that fails validation is rejected whole, and the cache stays as it was.

The Supabase URL and anon key are injected at build time through `option_env!("SUPABASE_URL")` and `option_env!("SUPABASE_ANON_KEY")`. If either is missing, the service returns `CalendarError::NotConfigured`.

## Seed data (Thanjavur 2026-27)

`supabase/seed/calendar_tnj_2026_27.sql` is generated from SASTRA's official calendar PDF (the PDF itself is not committed). To regenerate:

```bash
pip install --user pdfplumber            # only dependency
python3 -I tools/calendar/parse_calendar_pdf.py path/to/T_Calendar-2627U1.pdf --out supabase/seed/calendar_tnj_2026_27.sql
python3 -I tools/calendar/parse_calendar_pdf.py path/to/T_Calendar-2627U1.pdf --check   # report only
python3 -I -m unittest discover -s tools/calendar                                      # cell classifier tests
```

The script prints a validation report (per-track counts, semester bounds, numbering gaps, unmapped cells). Load the seed after the migration by pasting it into the Supabase SQL editor (or `psql "$DATABASE_URL" -f ...`) as the postgres role. It is idempotent: it deletes the nine `tnj-*` calendars (children cascade) and re-inserts them in one transaction.

Mapping rules: blank cells produce no row (unknown); a bare number is an instructional day; `N - Mon` sets `follows_weekday`; CIA days are `exam` days with `exam_kind` `cia1..3` (consecutive days of one track form one event window); holidays are `holiday` days; fests are `no_classes` days plus a `fest` event; exam "Starts" milestones are `exam` days plus a single-day event (the PDF gives no end date, so `exams_end` stays null). CIA days consume numbers from the instructional-day counter, so `instructional_day_no` jumps across a CIA window.

## Consumer API

Pure functions live in `academic_calendar::logic::query` and all take `&AcademicCalendar`. Reactive access goes through `academic_calendar::use_calendar().calendar` (`Signal<Option<AcademicCalendar>>`), which is provided once in `AppShell` by `use_calendar_provider`.

| Function | Returns | Notes |
|---|---|---|
| `day_order_for(cal, date)` | `timetable::model::DayOrder` | Calendar only, no user overrides. If there's no row for the date: Sunday → `NoClasses(Sunday)`, any other day → `Unknown`. |
| `is_holiday(cal, date)` / `is_instructional(cal, date)` | `bool` | |
| `semester_for(cal, date)` | `Option<&Semester>` | Between semesters, returns the next one. |
| `semester_bounds(cal, date)` | `Option<SemesterBounds>` | Instruction start and end. |
| `calendar_days(cal, from, to)` | `Vec<timetable::model::CalendarDay>` | Adapter for the existing `&[CalendarDay]` signatures. |
| `working_days_between(cal, from, to)` | `u16` | |
| `events_on(cal, date)` / `events_between(cal, from, to)` | `Vec<&CalendarEvent>` | Windows included. |
| `logic::agenda::upcoming_summary(cal, today, n)` | `UpcomingSummary` | Used by the home widget. |
| `CalendarService::cached(track)` | `Option<AcademicCalendar>` | Synchronous; for other features' services. |

### Which existing skeleton functions should delegate

| Existing function | Change |
|---|---|
| `timetable::service::TimetableService::calendar_days()` | Return `academic_calendar::logic::calendar_days(cal, sem.start, sem.end)` from the app-wide calendar, or drop it and have `TimetableState.calendar` read `use_calendar()`. |
| `timetable::logic::day_order_for(date, user_overrides, calendar)` | Keep the user-override layer. The "calendar source" step becomes `academic_calendar::logic::day_order_for`. The signature can stay the same by feeding it `calendar_days(..)`. |
| `attendance::bunk_planner::logic::semester_bounds(calendar, today)` | Replace with `academic_calendar::logic::semester_bounds(cal, today)`. These are explicit rows, so there's no gap-inference heuristic. |
| `attendance::bunk_planner::model::SemesterBounds` | Make it `pub use crate::features::academic_calendar::model::SemesterBounds`. |
| `attendance::bunk_planner::logic::exam_kind(label)` + `model::ExamKind` | Use `academic_calendar::model::{EventCategory::Exam, ExamKind}`. Exams come structured from the schema, with no label parsing. |
| `attendance::bunk_planner::logic::count_working_days` | Can stay as is (fed by `calendar_days`), or delegate to `working_days_between` plus a per-weekday split. |
| `attendance::semester_progress` markers | `events_between(cal, sem.start, sem.end)` filtered to `Exam(_)` and `Fest`. |
| `home::service::today_info(public, today)` | Take `Option<&AcademicCalendar>` and use `day_order_for` + `events_on`. Home's own `Weekday` / `Today` types duplicate the timetable ones and should be converted at the edge. |
| `bunk_planner::service` doc comment ("calendar comes from `TimetableService::calendar_days()`") | Point it at the calendar feature instead. |

The hostel/mess "is it a holiday today" check (mess menu) should use `is_holiday` too.

## UI tree

```
AcademicCalendarScreen
└─ Screen { header, on_refresh → state.refresh(true) }
   ├─ header: CalendarHeader → TopBar { "Academic calendar", subtitle: track | "Updating…", back,
   │                                    actions: Search · Today · Settings(track) }
   ├─ StaleBanner                (Ready + last_error)
   ├─ [NeedsTrack | CalendarLoading | CalendarFailed]   (per LoadState)
   └─ Ready:
      ├─ MonthNav                (‹ January 2027 › + Tabs{Pill}: Month | Agenda)
      ├─ Month mode:
      │  ├─ MonthGridView        (Grid{columns:7}: weekday header + DayCellView × 35/42, swipe)
      │  └─ DayDetail            (Section: status row, event rows w/ Badge, note + Edit)
      ├─ Agenda mode:
      │  ├─ FilterTabs           (Chip × 5)
      │  └─ AgendaList → AgendaRow* | EmptyState
      └─ ActiveSheet: TrackSheet | SearchSheet | NoteSheet | LegendSheet

Home: UpcomingCard (Section → Card → ListRow*)
```

Only `crate::ui` names are used: `TopBar, Screen, Section, Card, ListRow, Badge, Chip, Tabs, TabItem, Grid, Stack, Text, Icon, IconName, Button, Sheet, TextField, EmptyState, Skeleton, Banner, Tone`. The category and day-kind → `Tone` mapping lives only in `ui/tone.rs`: exam = Danger, holiday = Info, fest = Success, deadline = Warning, academic = Primary, notice = Neutral. Raw colours are never used.

## States

| State | Render |
|---|---|
| `NeedsTrack` | `EmptyState` "Choose your programme" + button → `TrackSheet` (not dismissible) |
| `Loading` (no cache) | `CalendarLoading` grid-shaped `Skeleton` |
| `Ready { refreshing }` | Content. TopBar subtitle shows "Updating…" while refreshing. |
| `Ready { last_error }` | Content + `StaleBanner` (Warning, "Couldn't refresh · updated 2 d ago") |
| `Failed(NotConfigured)` | `EmptyState` Danger "Calendar isn't available in this build" (no retry) |
| `Failed(Offline / Http / Parse)` | `EmptyState` Danger + Retry |
| Month without data | Grid renders; DayDetail says "No data for this date" |
| Agenda empty | `EmptyState` Neutral "Nothing in this month" |
| Consumers, no calendar | `day_order_for` is unavailable, so consumers fall back to their own defaults (weekday follows itself, Saturday `Unknown`). They must never treat a missing calendar as a holiday. |

## Skeleton file map

```
src/features/academic_calendar/
├─ mod.rs              layering doc + re-exports (screen, UpcomingCard, use_calendar*)
├─ model/
│  ├─ mod.rs           re-exports + timetable LocalDate/Weekday/DayOrder/CalendarDay/NoClassReason
│  ├─ track.rs         Campus, TrackId, CalendarTrack
│  ├─ day.rs           DayKind, DayEntry
│  ├─ event.rs         EventId, ExamKind, EventCategory, CalendarEvent
│  ├─ semester.rs      Term, SemesterBounds, Semester
│  ├─ snapshot.rs      Revision, AcademicCalendar, DateNotes
│  └─ view.rs          MonthCursor, CalendarFilter, DayCell, MonthGrid, AgendaItem, UpcomingSummary
├─ logic/
│  ├─ mod.rs
│  ├─ query.rs         consumer API (day_order_for, is_holiday, semester_bounds, ...)
│  ├─ month.rs         month_of, add_months, days_in_month, month_grid, nearest_month_with_data
│  ├─ agenda.rs        matches_filter, agenda, search, upcoming_summary
│  └─ parse.rs         ParseError, parse_date/format_date, enum mapping, bundle → AcademicCalendar
├─ service/
│  ├─ mod.rs           CalendarError, CalendarService (cached / tracks / refresh)
│  ├─ supabase.rs      SupabaseConfig, SupabaseClient (tracks, revision, bundle RPC)
│  ├─ dto.rs           serde row shapes (TrackDto, DayDto, EventDto, SemesterDto, BundleDto)
│  ├─ cache.rs         per-track bundle + track list files, atomic writes, prune
│  ├─ prefs.rs         selected track, suggest()
│  └─ notes.rs         date notes file
├─ state.rs            LoadState, CalendarState (app-wide), CalendarView (screen), BodyMode, OpenSheet
└─ ui/
   ├─ mod.rs  screen.rs  header.rs  month_nav.rs  month_grid.rs  day_cell.rs
   ├─ day_detail.rs  filter_tabs.rs  agenda_list.rs  search_sheet.rs
   ├─ track_sheet.rs  note_sheet.rs  legend_sheet.rs  states.rs  tone.rs
   └─ upcoming_card.rs
```

Wiring notes:

- Add an HTTP client to `Cargo.toml`, for example `reqwest` with `default-features = false, features = ["json", "rustls-tls"]`. Alternatively, reuse sastrakit's client if it exposes one. Keep it inside `service/supabase.rs`.
- Call `use_calendar_provider(CalendarService::new()?)` in `AppShell`, above the outlet, so every tab can read it. Add `Route::AcademicCalendar`. Add a home quick link, and `UpcomingCard` on home.
- Register the refresher key `"academic_calendar"` with `use_refresh`.
- `logic::parse` imports `service::dto` types. These are plain serde structs with no IO, so this is the only allowed `logic → service` edge.

## Tests to write (logic)

- `day_order_for`:
  - instructional with no `follows` → own weekday
  - Saturday `follows = Wed` → `Follows(Wed)`
  - holiday label carried into `NoClassReason::Holiday`
  - no row on Sunday → `NoClasses(Sunday)`
  - no row on Saturday → `Unknown`
- `semester_for`: inside instruction, inside the exam window, in the gap between semesters (returns the next one), after the last semester (`None`).
- `month_grid`:
  - Monday-first padding
  - leap February
  - a month starting on Monday (no leading padding)
  - 6-week months
  - `swapped_to` is set only when it differs from the date's own weekday
- `events_on`: a multi-day window covers its middle date.
- `search`: case-insensitive matching; date queries; ordering puts upcoming before past.
- `parse::bundle`:
  - rejects a duplicate date
  - rejects `ends_on < starts_on`
  - rejects unknown enum values
  - rejects overlapping semesters
  - `parse_date` never involves a timezone

## Pitfalls — do not replicate

- **Spreadsheet columns as the schema.** The source calendar was keyed on multi-line programme column headers with embedded `\n` and slashes, matched by normalised string and then by a chain of per-programme `includes(...)` fallbacks. Use stable track ids instead.
- **Classifying days by keyword guessing.** A long `includes("pongal" | "deepavali" | ...)` list decided holiday vs event vs exam. The source data spelt "Chritmas", so Christmas was never classified as a holiday, and a fest name was misspelt in the keyword list. Make the kind and category explicit columns.
- **Empty cell = holiday.** Blank Saturdays, meaning no data, were rendered as holidays, and a regular day whose value wasn't numeric was also re-tinted as a holiday in the grid. A missing row is *unknown*.
- **Semester split by a magic string.** Semesters were split at the first "CIA III", and the counter only knew Mon–Fri keys, so a "45 - Sat"-style value would crash or miscount. Publish semester bounds explicitly.
- **Saturday order parsed from text** (`"45 - Wed"`, with a fallback to the last 3 characters). Store `follows_weekday` as a number.
- **Exam type from `includes("cia")` / `includes("exam")`.** "CIA II · Last date for exam fee" became an exam day, and "release of exam schedule" was "important". Use a structured `exam_kind`.
- **UTC keys for local dates.** Notes were keyed by `toISOString().split("T")[0]` of a local-midnight date. In IST that is the *previous* day, so notes landed on the wrong date and the "has note" dots were shifted by one day. Key everything by `LocalDate`.
- **Per-day storage reads.** The month view read 28–31 storage keys one by one to find which days had notes. Load one notes file.
- **Linear lookup per cell.** Every grid cell did `events.find(...)` over the whole year. Index by date (`BTreeMap`).
- **Two cache layers with separate TTLs**, raw API data and processed events, that could disagree. In dev builds the processed cache was bypassed, so behaviour differed between dev and release. Keep one cache with a revision check.
- **Silent fallback to a bundled JSON** when the API failed. Stale bundled data silently gave wrong day orders after the calendar changed. Show "Couldn't refresh" over the cache, or a failure state with no cache, and never ship a calendar inside the binary.
- **Separate hook instances per consumer.** The timetable screen, the home timetable card, the home state and the mess holiday check each instantiated the calendar loader and fetched and processed independently. Provide it once, app-wide.
- **Campus guessed from the first digit of the registration number** (`startsWith("2")`). Use the profile's campus as a *suggestion* only, and keep the user's explicit track choice.
- **Fee dues mutated into calendar events**, with the label rewritten to `"...\nFee Due: ₹..."`. That made the calendar depend on fees data and polluted search. Keep fees in the fees feature.
- **Hard-coded hex colours per type**, duplicated in three components (grid, month view, search) with slightly different values. Map to `Tone` once in `ui/tone.rs`.
- **Bespoke walkthrough overlay and floating FABs** for today and search. Use TopBar actions, and use the shell's generic "seen" Sheet pattern if onboarding is wanted.
- **Debug logging of every processing step in production.** Don't do this.
