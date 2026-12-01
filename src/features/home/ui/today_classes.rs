//! Today's classes with per-hour attendance marks; taps through to the timetable.

use dioxus::prelude::*;

use crate::features::home::model::{ClassSlot, TodayInfo};

/// Today's subject list; shows `crate::ui::EmptyState` on Sunday/holiday instead of disappearing.
#[component]
pub fn TodayClassesCard(
    info: TodayInfo,
    slots: Vec<ClassSlot>,
    on_open: EventHandler<()>,
) -> Element {
    todo!()
}
