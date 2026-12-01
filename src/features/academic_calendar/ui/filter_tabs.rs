//! Agenda filter chips.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Chip, Stack};

use crate::features::academic_calendar::model::CalendarFilter;

/// Horizontal `Stack` of single-select `Chip`s: All · Exams · Holidays ·
/// Fests · Deadlines (`tone` per category via `tone::category_tone`).
#[component]
pub fn FilterTabs(selected: CalendarFilter, on_change: EventHandler<CalendarFilter>) -> Element {
    todo!()
}
