//! Current / next class relative to a given `now`.

use crate::features::timetable::model::{
    DaySchedule, LocalDate, LocalDateTime, NowStatus, ResolvedSlot, UpcomingClass, WeekSchedule,
    Weekday,
};

/// Status of "now" against today's schedule (the tab whose date == today).
pub fn now_status(today: &DaySchedule, now: LocalDateTime) -> NowStatus {
    todo!()
}

/// Whether a slot in `day` is the one running at `now` (date must match,
/// so a swapped Saturday highlights the Saturday tab, never Monday's).
pub fn is_now(day: &DaySchedule, slot: &ResolvedSlot, now: LocalDateTime) -> bool {
    todo!()
}

/// The next class starting after `now`, searching forward up to
/// `horizon_days` across weeks (needs the builder to resolve future weeks).
pub fn next_class(
    now: LocalDateTime,
    horizon_days: u16,
    week_for: &dyn Fn(LocalDate) -> WeekSchedule,
) -> Option<UpcomingClass> {
    todo!()
}

/// The tab to open by default: today if Mon–Sat, else Monday.
pub fn default_tab(today: LocalDate) -> Weekday {
    todo!()
}
