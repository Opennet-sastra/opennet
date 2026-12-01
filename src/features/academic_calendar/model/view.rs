//! Derived, render-ready values built by `logic` for the UI.

use super::{CalendarEvent, DayKind, EventCategory, LocalDate, Weekday};

/// Displayed month (1-based month).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MonthCursor {
    pub year: i32,
    pub month: u8,
}

/// Agenda / search filter chips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalendarFilter {
    #[default]
    All,
    Exams,
    Holidays,
    Fests,
    Deadlines,
}

/// One cell of the month grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayCell {
    pub date: LocalDate,
    /// False for leading/trailing days of neighbouring months.
    pub in_month: bool,
    pub is_today: bool,
    pub is_selected: bool,
    pub kind: Option<DayKind>,
    /// Set only when the date follows a *different* weekday (Saturday swap).
    pub swapped_to: Option<Weekday>,
    /// Distinct categories on this date, priority-ordered, at most 3 dots.
    pub markers: Vec<EventCategory>,
    pub has_note: bool,
}

/// Monday-first grid of 5 or 6 weeks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthGrid {
    pub cursor: MonthCursor,
    pub weeks: Vec<[DayCell; 7]>,
}

/// One agenda row (an event plus distance from today).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendaItem {
    pub event: CalendarEvent,
    /// Days from today to `starts_on` (negative = past, 0 = today/ongoing).
    pub days_away: i32,
    pub ongoing: bool,
}

/// Compact "what's next" for the home widget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpcomingSummary {
    pub next_holiday: Option<AgendaItem>,
    pub next_exam: Option<AgendaItem>,
    /// Next few events of any category (already filtered to today onward).
    pub next: Vec<AgendaItem>,
    /// Instructional days left in the current semester, if inside one.
    pub working_days_left: Option<u16>,
}
