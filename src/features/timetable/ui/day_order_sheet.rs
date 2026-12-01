//! Sheet to correct a date's day order (follows weekday X / no classes).

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, Sheet, TabItem, Tabs, TabsVariant};

use crate::features::timetable::model::{DayOrder, LocalDate};

/// Options: Mon..Fri order, "No classes", "Reset" (use calendar).
#[component]
pub fn DayOrderSheet(
    date: LocalDate,
    current: DayOrder,
    on_save: EventHandler<Option<DayOrder>>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
