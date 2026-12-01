//! Root calendar screen (route: Home quick link / More → Academic calendar).

use dioxus::prelude::*;

/// Layout: `Screen { header: CalendarHeader, on_refresh }` then, per
/// `LoadState`: picker prompt / skeleton / failed, or MonthNav +
/// (MonthGrid + DayDetail | FilterTabs + AgendaList). Sheets on top.
#[component]
pub fn AcademicCalendarScreen() -> Element {
    // Reads `use_calendar()`, gets today from `timetable::service::local_now`,
    // creates `use_calendar_view`, renders the body and `ActiveSheet`.
    todo!()
}

/// Renders whichever sheet `view.sheet` holds (or nothing).
#[component]
fn ActiveSheet() -> Element {
    todo!()
}
