//! Month arithmetic and the month grid.

use crate::features::academic_calendar::model::{
    AcademicCalendar, DateNotes, LocalDate, MonthCursor, MonthGrid,
};

/// Month containing `date`.
pub fn month_of(date: LocalDate) -> MonthCursor {
    todo!()
}

/// Shifts a month cursor by `delta` months (handles year roll-over).
pub fn add_months(cursor: MonthCursor, delta: i32) -> MonthCursor {
    todo!()
}

/// Days in a month, leap years included.
pub fn days_in_month(cursor: MonthCursor) -> u8 {
    todo!()
}

/// Monday-first grid for `cursor`: padding cells from neighbouring months,
/// today / selected flags, day kind, Saturday swap, event markers, notes.
pub fn month_grid(
    cal: Option<&AcademicCalendar>,
    notes: &DateNotes,
    cursor: MonthCursor,
    today: LocalDate,
    selected: LocalDate,
) -> MonthGrid {
    todo!()
}

/// Initial month: today's month if the calendar covers it, otherwise the
/// covered month nearest to today (calendar published late / expired).
pub fn nearest_month_with_data(cal: &AcademicCalendar, today: LocalDate) -> MonthCursor {
    todo!()
}
