//! Calendar dates, weekdays and per-date day order.

use crate::features::timetable::model::{CalendarDay, DayOrder, LocalDate, Weekday};

/// Weekday of a calendar date (pure arithmetic, no timezone).
pub fn weekday_of(date: LocalDate) -> Weekday {
    todo!()
}

/// Adds (or subtracts) whole days to a date.
pub fn add_days(date: LocalDate, days: i32) -> LocalDate {
    todo!()
}

/// Monday of the week containing `date`; on Sunday, the *next* Monday
/// (the upcoming teaching week is what users want to see).
pub fn teaching_week_start(date: LocalDate) -> LocalDate {
    todo!()
}

/// Parses a weekday from free text ("Wednesday order", "45 - Wed",
/// "Monday"). Whole-word match only, so "month" is not Monday.
pub fn parse_weekday_label(text: &str) -> Option<Weekday> {
    todo!()
}

/// Day order for a date. Precedence: user `day_orders` override, then the
/// calendar source, then the default (weekday follows itself Mon–Fri,
/// Sunday = no classes, Saturday = `Unknown`). Applies to every date, not
/// only Saturdays, so weekday holidays are respected too.
pub fn day_order_for(
    date: LocalDate,
    user_overrides: &[CalendarDay],
    calendar: &[CalendarDay],
) -> DayOrder {
    todo!()
}
