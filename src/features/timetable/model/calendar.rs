//! Academic calendar facts: which weekday's order a date runs.

use super::time::{LocalDate, Weekday};

/// Why a date has no classes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoClassReason {
    Sunday,
    Holiday(String),
    Exams(String),
    Event(String),
}

/// Which weekday's timetable a given date runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DayOrder {
    /// Normal day, or a Saturday that follows another weekday's order.
    Follows(Weekday),
    NoClasses(NoClassReason),
    /// No data for this date (typical for Saturdays without calendar info).
    Unknown,
}

/// A dated calendar fact (from a calendar source or a user override).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub date: LocalDate,
    pub order: DayOrder,
}
