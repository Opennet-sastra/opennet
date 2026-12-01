# Home dashboard

The home tab is the landing screen after login. It is a **read-only summary** of
data owned by other features (attendance, timetable, grades, fees, calendar,
notifications) plus a grid of quick links. It owns almost no data itself.

The visual layout will be redesigned from scratch. This doc records only **what**
the home shows, **where the data comes from**, **where each widget navigates**, and
**how important** it is.

Skeleton: `src/features/home/` (not yet wired into `main.rs`).

## Widget inventory

Ranked by importance. "Source" names the owning feature's service; the
sastrakit field is given where one exists today.

| # | Widget | Info shown | Data source | Target screen | Importance |
|---|--------|-----------|-------------|---------------|------------|
| 1 | Today's classes | Today's subject periods in order: time label, course name/code, and per-hour mark (Present / Absent / On-duty / Not entered). Hidden on Sunday and holidays. A Saturday with a day-order event ("Monday order") uses that weekday's slots. | Timetable feature (no sastrakit field yet, **gap**). Hour marks from `PortalData.absent_hours`, OD from the attendance feature's OD store. Calendar from the academic calendar feature. | Timetable tab | high |
| 2 | Attendance summary | Overall %, hours present, absent, total | `PortalData.attendance` (summed over courses) | Attendance tab | high |
| 3 | Stat tile: CGPA | CGPA, or a masked value when the user has hidden it (privacy preference) | `PortalData.gpa.cgpa`, `HomePrefs.show_gpa` | CGPA / grades screen | high |
| 4 | Stat tile: Today | Day status: Holiday / Exam / short event name / Saturday / Sunday / Class day | Academic calendar feature (`PublicData` calendar). Weekday fallback. | Academic calendar | medium |
| 5 | Stat tile: Fee due | Total outstanding fee in INR (0 when nothing is due) | Fees feature (no sastrakit field yet, **gap**) | Fee screen | medium |
| 6 | Greeting | "Hello, {name}" and register number | `PortalData.profile` (`name`, `student_id`) | none (profile editing belongs in Settings) | medium |
| 7 | Header actions | Notification bell with unread count (notifications + pending friend requests, shown as "9+" above 9), refresh button, menu button | Notifications / friends feature (backend) | Notifications screen; side menu | medium |
| 8 | Quick links grid | See below | `PortalData.hostel` decides whether hostel links show | Various | medium |
| 9 | Info ticker | Rotating one-line announcements | `PublicData.academic_updates` / `news_events` (previously server-driven flag content) | Item URL if present | low |
| 10 | Promo banner | One tappable promotion line (was a Lost and Found launch banner) | Static or remote config | Lost and Found | low |
| 11 | Cafe promo card | Pre-order promotion, shown only when the promotion is enabled | Remote config flag | Cafe screen | low |
| 12 | Footer | "A legacy of N students" | Backend user count endpoint | none | low |

### Side menu (opened from the header)

Not part of the dashboard body, but launched from it:

- **Explore**: Cafe pre-order, Lost and Found, campus marketplace, Know your roommates, study materials (external link). An item can be flagged "under maintenance" remotely and is then disabled.
- **Preferences**: Show GPA on home (toggle), Themes.
- **About**: settings / about screen with the app version.

### Excluded from this extraction

Stories rail, club hub, clubs, recruitment banner/modal, colosseum live card,
alumni connect card (was already disabled), marketplace bento card, themed
touch effects, first-run walkthrough overlay.

### First-year variant (deferred)

Requirement: users who log in through the first-year (orientation) portal get a
different home: greeting with program, "Join fresher group" CTA, "Know your
roommates" CTA, marketplace CTA, orientation timetable, fresher checklist and
fresher guide. Pick this as its own feature later; choose the variant **at the
route level**, not inside the regular home component.

## Quick-link grid

Requirement: these are plain navigation tiles, no data.

| Link | Target | Condition |
|------|--------|-----------|
| Internal marks | Marks screen | always |
| End-semester exam schedule | Exam schedule screen | always |
| Course syllabus | Syllabus screen | always |
| Hostel attendance | Hostel attendance screen | hostellers only |
| CGPA | CGPA screen | wide layouts only (already a stat tile on phones) |
| Academic calendar | Calendar screen | wide layouts only (already a stat tile on phones) |

Hosteller vs day scholar: derive once from `PortalData.hostel.is_some()`. Do not
guess from cached fee rows (see pitfalls).

## Refresh and caching behaviour

Per user spec:

1. **Cache first.** Render immediately from `Storage::get_portal_data()` /
   `get_public_data()`. Never block the first paint on the network.
2. **Pull-to-refresh and the header refresh button** run one
   `SyncService::refresh()` (portal) and update the shared portal signal. Every
   widget re-derives from it. The previous behaviour ran a long sequential chain;
   don't copy that.
3. **Preferences** (`show_gpa`) are read once from local storage into a signal.
   Server sync, if added, runs in the background and only writes the signal.
4. **Inbox count** is fetched on screen mount and on refresh. Keep the last
   value if a fetch fails instead of clearing the badge.
5. **User count** (footer) is fetched at most once per app run. Show nothing
   until it arrives, not a made-up number.
6. **Public data** (ticker, calendar) is network-heavy and is refreshed by the
   app shell in the background, not by the home screen.
7. When the screen regains focus, only cheap local state is re-read (prefs, OD
   toggles), never the network.

## Pitfalls — do not replicate

Performance:

- **Request waterfall on refresh.** Refresh awaited a marketplace product fetch
  (unrelated to home) first, then ran attendance, CGPA, fees, marks, hostel,
  syllabus and timetable strictly one after another, and skipped every later
  stage if attendance failed. Run one portal sync. Anything independent runs
  concurrently and failures are per-widget.
- **The same heavy data hook was mounted twice.** Merged attendance and the
  academic calendar were each subscribed both in the screen state and inside
  the timetable card, so they parsed and re-rendered twice. Derive everything
  once in `service::build_summary` and pass plain values down.
- **The whole week's timetable was built to show one day.** The card computed
  slots for every weekday and then picked today. Compute only today.
- **A refresh-tick counter in state** was bumped on every refresh, which
  re-rendered the whole home tree, and nothing read it.
- **Day-scholar detection on every focus** ran 3–4 sequential storage reads and
  inferred hostel status from cached fee rows. Derive it once from `PortalData.hostel`.
- **Show-GPA had three sources of truth**: a storage read on mount, another on
  every focus, a global event emitter, and a server sync. Use one signal.
- **The profile card held a full edit form** (personal email, LinkedIn) with a
  height animation that ran on the JS thread, on the landing screen. Move editing to Settings.
- **Infinite animation loops** (attendance-card blink, header tooltip pulse)
  were gated on version-specific storage keys left over from a single release.
  Don't ship one-off migration UI in home widgets.
- **Touch capture on the whole tree.** A responder on the root view ran on
  every touch only to drive a theme effect.
- **Two separate layout trees** (phone and wide) were built side by side, with
  tiles styled by array index for corner radii. Use one tree with responsive styling.
- **Dead polling component.** A mess-menu preview polled local cache every 60 s
  and was never mounted. Don't add timers to home widgets. Derive from the clock
  when rendering.

Correctness / UX:

- **Hooks called after a conditional early return.** The first-year branch
  returned before the rest of the hooks ran. Choose the variant at the route level.
- **Two different "today" calculations.** The Today tile and the timetable card
  each formatted `dd-mm-yyyy` strings and matched calendar events separately, and
  they disagreed (one truncated event names under 20 characters, the other handled
  day-order swaps). Use one `TodayInfo` computed in the service.
- **Hard-coded fallback user count** (a fixed five-digit number) was shown as
  if it were real.
- **Module-level mutable flags** (`hasFetchedUserCount`, keep-panel-open) held
  cross-screen state. Use app state or signals.
- **The timetable card returned nothing** on Sundays, holidays or before data
  loaded, so the layout jumped. Render an explicit empty or skeleton state
  (`crate::ui::EmptyState` / `Skeleton`).
- **Campus-specific routing used a register-number prefix** read asynchronously
  from storage, so the target flickered. If campuses differ, carry it in the
  profile and decide synchronously.
- **An inbox fetch error cleared the badge to 0.** Keep the last known count.
- Large commented-out blocks (recruitment, alumni) were left in the screen file.
  Remove them, don't port them.
