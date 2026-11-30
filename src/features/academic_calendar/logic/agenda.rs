//! Agenda list, filters, search and the home "upcoming" summary.

use crate::features::academic_calendar::model::{
    AcademicCalendar, AgendaItem, CalendarEvent, CalendarFilter, LocalDate, MonthCursor,
    UpcomingSummary,
};

/// True when an event belongs under `filter` (`All` matches everything).
pub fn matches_filter(event: &CalendarEvent, filter: CalendarFilter) -> bool {
    todo!()
}

/// Agenda rows for one month under `filter`, sorted by start date, with
/// `days_away` relative to `today`.
pub fn agenda(
    cal: &AcademicCalendar,
    month: MonthCursor,
    filter: CalendarFilter,
    today: LocalDate,
) -> Vec<AgendaItem> {
    todo!()
}

/// Case-insensitive search over titles and notes across the whole track,
/// plus date queries ("14", "14 Jan", "2027-01-14"). Empty query -> every
/// upcoming event. Upcoming first, then past (most recent first).
pub fn search(cal: &AcademicCalendar, query: &str, today: LocalDate) -> Vec<AgendaItem> {
    todo!()
}

/// Next holiday, next exam, next `limit` events from today onward, and
/// instructional days left in the current semester.
pub fn upcoming_summary(cal: &AcademicCalendar, today: LocalDate, limit: usize) -> UpcomingSummary {
    todo!()
}
