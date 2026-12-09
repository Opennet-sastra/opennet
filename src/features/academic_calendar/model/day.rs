//! Per-date teaching status (at most one row per track + date).

use super::{LocalDate, Weekday};

/// How a date is classified for teaching.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayKind {
    /// Classes run (the official calendar prints a working-day number);
    /// see `DayEntry::follows` for Saturday swaps.
    Instructional,
    Holiday,
    /// No classes: blank days, CIA days, fests, between semesters.
    NoClasses,
}

/// One dated row of the calendar. Every date the official calendar covers has
/// a row; a date with no row is *unknown*, never implicitly a holiday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayEntry {
    pub date: LocalDate,
    pub kind: DayKind,
    /// Weekday order followed; `None` on an instructional day = its own weekday.
    pub follows: Option<Weekday>,
    /// Running instructional-day counter printed on the official calendar.
    pub instructional_day_no: Option<u16>,
    /// Holiday / event name ("Pongal", "CIA II").
    pub label: Option<String>,
}
