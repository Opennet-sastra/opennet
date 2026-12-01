//! Month title with prev/next buttons and the Month/Agenda toggle.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, Stack, TabItem, Tabs, Text};

use crate::features::academic_calendar::model::MonthCursor;
use crate::features::academic_calendar::state::BodyMode;

/// "January 2027" between Back/ChevronRight icon buttons; below it a
/// `Tabs { Pill }` switching Month / Agenda.
#[component]
pub fn MonthNav(
    cursor: MonthCursor,
    mode: BodyMode,
    on_shift: EventHandler<i32>,
    on_mode: EventHandler<BodyMode>,
) -> Element {
    todo!()
}
