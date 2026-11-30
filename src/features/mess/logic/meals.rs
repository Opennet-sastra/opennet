//! Meal windows and "what is being served now / next".

use crate::features::academic_calendar::model::AcademicCalendar;
use crate::features::mess::model::{
    ClockTime, DayMenu, LocalDate, LocalDateTime, Meal, MealPhase, MealSlot, MealTimings,
    MealWindow, MessMenu, WeekParity, Weekday,
};

/// Per user spec, same for every mess and weekday:
/// regular B 07:00-08:45, L 11:45-14:00, S 17:30-18:30, D 19:15-20:45;
/// holiday identical except B 08:00-10:00.
pub fn default_timings() -> MealTimings {
    todo!()
}

/// Holiday timings apply on Sunday or on a published holiday
/// (`academic_calendar::logic::is_holiday`). Unknown calendar = regular.
pub fn uses_holiday_timing(cal: Option<&AcademicCalendar>, date: LocalDate) -> bool {
    todo!()
}

/// The window list to use for a day.
pub fn windows_for(timings: &MealTimings, holiday: bool) -> &[MealWindow] {
    todo!()
}

/// Current-or-next meal at `now`. Inside `[start, end)` -> `Serving`;
/// before a start -> `Upcoming`; after the last window -> tomorrow's first
/// window (tomorrow's holiday flag and parity). Never returns "nothing".
/// Minutes are rounded up so "0 min left" is never shown.
pub fn current_or_next(
    now: LocalDateTime,
    timings: &MealTimings,
    is_holiday: &dyn Fn(LocalDate) -> bool,
    parity: &dyn Fn(LocalDate) -> WeekParity,
) -> (MealSlot, MealPhase) {
    todo!()
}

/// Menu of one weekday in the given week.
pub fn day_menu(menu: &MessMenu, parity: WeekParity, weekday: Weekday) -> Option<&DayMenu> {
    todo!()
}

/// The meal served in `slot` (right parity, weekday of `slot.date`, kind).
pub fn meal_for<'a>(menu: &'a MessMenu, slot: &MealSlot) -> Option<&'a Meal> {
    todo!()
}

/// "7:00 – 8:45 AM" (single meridiem when both ends share it).
pub fn format_window(window: &MealWindow) -> String {
    todo!()
}

/// "45 min", "1 h", "1 h 05 min".
pub fn format_minutes(minutes: u16) -> String {
    todo!()
}

/// Minutes from `a` to `b` on the same day (saturating at 0).
pub(super) fn minutes_between(a: ClockTime, b: ClockTime) -> u16 {
    todo!()
}
