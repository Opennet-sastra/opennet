//! One date cell in the month grid.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Stack, Text};

use crate::features::academic_calendar::model::{DayCell, LocalDate};

/// Day number, tinted by `kind` (holiday / exam / no classes via `tone`);
/// ring for today, filled for selected; tiny "Wed" caption on a Saturday
/// swap; up to 3 category dots; note dot. Out-of-month cells are muted.
/// Accessible label: "14 January, Pongal, holiday".
#[component]
pub fn DayCellView(cell: DayCell, on_select: EventHandler<LocalDate>) -> Element {
    todo!()
}
