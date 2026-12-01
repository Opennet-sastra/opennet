//! Week grid: rows = periods (with times), columns = Mon–Sat.

use dioxus::prelude::*;

use crate::features::timetable::model::{LocalDateTime, PeriodNo, WeekSchedule, Weekday};

/// Grid of compact cells (course code + room). Highlights today's column
/// and the running cell. Two-hour labs render as one merged cell.
/// Tapping a cell switches to the day view on that day.
#[component]
pub fn WeekView(
    week: WeekSchedule,
    now: LocalDateTime,
    on_open_day: EventHandler<Weekday>,
    on_edit_slot: EventHandler<(Weekday, PeriodNo)>,
) -> Element {
    todo!()
}

/// One grid cell (class, free, lunch or blank padding).
#[component]
fn WeekCell(
    label: String,
    sublabel: Option<String>,
    is_now: bool,
    span: u8,
    onclick: EventHandler<()>,
) -> Element {
    todo!()
}
