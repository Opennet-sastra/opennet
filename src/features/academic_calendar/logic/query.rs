//! Consumer API: the single source of truth for day order, holidays and
//! semester bounds. Every function is pure over an `AcademicCalendar`.

use crate::features::academic_calendar::model::{
    AcademicCalendar, CalendarDay, CalendarEvent, DayEntry, DayOrder, LocalDate, Semester,
    SemesterBounds,
};

/// Row for `date`, if the calendar has one.
pub fn day_entry(cal: &AcademicCalendar, date: LocalDate) -> Option<&DayEntry> {
    todo!()
}

/// Calendar-only day order (no user overrides; timetable layers those on
/// top). Instructional -> `Follows(follows or own weekday)`; holiday / exam /
/// no-classes / vacation -> `NoClasses(..)` with the row's label; no row ->
/// Sunday = `NoClasses(Sunday)`, otherwise `Unknown`.
pub fn day_order_for(cal: &AcademicCalendar, date: LocalDate) -> DayOrder {
    todo!()
}

/// True when the date is a published holiday (not Sunday, not unknown).
pub fn is_holiday(cal: &AcademicCalendar, date: LocalDate) -> bool {
    todo!()
}

/// True when classes are published to run on `date`.
pub fn is_instructional(cal: &AcademicCalendar, date: LocalDate) -> bool {
    todo!()
}

/// Semester whose instruction..exam window contains `date`; between
/// semesters, the next one to start (so "semester starts in N days" works).
pub fn semester_for(cal: &AcademicCalendar, date: LocalDate) -> Option<&Semester> {
    todo!()
}

/// Instruction bounds of `semester_for(date)`. Replaces the inferred
/// `bunk_planner::logic::semester_bounds`.
pub fn semester_bounds(cal: &AcademicCalendar, date: LocalDate) -> Option<SemesterBounds> {
    todo!()
}

/// Day orders for every date in [from, to] as timetable `CalendarDay`s
/// (dates without a row are omitted, so callers keep their own default).
pub fn calendar_days(cal: &AcademicCalendar, from: LocalDate, to: LocalDate) -> Vec<CalendarDay> {
    todo!()
}

/// Instructional days in [from, to] (inclusive).
pub fn working_days_between(cal: &AcademicCalendar, from: LocalDate, to: LocalDate) -> u16 {
    todo!()
}

/// Events covering `date` (multi-day windows included), sorted.
pub fn events_on(cal: &AcademicCalendar, date: LocalDate) -> Vec<&CalendarEvent> {
    todo!()
}

/// Events overlapping [from, to], sorted by start date.
pub fn events_between(
    cal: &AcademicCalendar,
    from: LocalDate,
    to: LocalDate,
) -> Vec<&CalendarEvent> {
    todo!()
}
