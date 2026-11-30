//! One-line banner explaining a non-standard day: "Follows Wednesday
//! order", "Holiday: Pongal", "Saturday schedule unknown — set it".

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::Banner;

use crate::features::timetable::model::{DayOrder, LocalDate, Weekday};

/// Shown above the day's slots when `order` is not "follows itself".
/// Tapping opens the day-order sheet for `date`.
#[component]
pub fn DayOrderNote(
    weekday: Weekday,
    date: LocalDate,
    order: DayOrder,
    on_edit: EventHandler<LocalDate>,
) -> Element {
    todo!()
}
