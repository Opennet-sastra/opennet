//! Mon–Sat chips for the day view; marks today and the selected day.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{TabItem, Tabs};

use crate::features::timetable::model::Weekday;

/// Horizontal day selector built on `Tabs` (`highlight` = today key). `today` is `None` when the displayed week is
/// not the current week (no "today" dot then). Swiping the day list also
/// changes `selected` via `on_select`.
#[component]
pub fn DayTabs(
    selected: Weekday,
    today: Option<Weekday>,
    on_select: EventHandler<Weekday>,
) -> Element {
    todo!()
}
