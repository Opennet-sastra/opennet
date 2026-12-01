//! Vertical list of one day's slots (class, free, lunch cards).

use dioxus::prelude::*;

use crate::features::timetable::model::{DaySchedule, LocalDateTime, PeriodNo, Weekday};

/// Day list. Empty slots list -> `NoClassesDay` (reason-aware). Long-press
/// / overflow on a card opens the slot editor. Supports horizontal swipe
/// to the neighbouring day.
#[component]
pub fn DayView(
    day: DaySchedule,
    now: LocalDateTime,
    on_edit_slot: EventHandler<(Weekday, PeriodNo)>,
    on_edit_note: EventHandler<String>,
    on_swipe: EventHandler<i32>,
) -> Element {
    todo!()
}
