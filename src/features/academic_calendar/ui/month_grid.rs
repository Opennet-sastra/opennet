//! Monday-first month grid. Horizontal swipe changes month.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Grid, Text};

use crate::features::academic_calendar::model::{LocalDate, MonthGrid};

/// `Grid { columns: 7 }`: weekday header (Mon..Sun) + 5–6 rows of `DayCellView`. Swipe left/right
/// past a threshold (mostly horizontal) calls `on_swipe(+1 / -1)`.
#[component]
pub fn MonthGridView(
    grid: MonthGrid,
    on_select: EventHandler<LocalDate>,
    on_swipe: EventHandler<i32>,
) -> Element {
    todo!()
}
