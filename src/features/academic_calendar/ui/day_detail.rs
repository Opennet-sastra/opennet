//! Card under the grid for the selected date.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Button, Card, ListRow, Section, Text};

use crate::features::academic_calendar::model::{CalendarEvent, DayEntry, LocalDate};

/// Section titled with the full date ("Thu, 14 Jan"). Rows: day status
/// ("Classes · follows Wednesday", "Holiday — Pongal", "No data"), each
/// event (`Badge` by category, window dates), then the personal note with
/// an Add/Edit button opening the note sheet.
#[component]
pub fn DayDetail(
    date: LocalDate,
    entry: Option<DayEntry>,
    events: Vec<CalendarEvent>,
    note: Option<String>,
    on_edit_note: EventHandler<LocalDate>,
) -> Element {
    todo!()
}
