//! Screen header: title + week label, Day/Week toggle, refresh and menu.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, TabItem, Tabs, TabsVariant};

use crate::features::timetable::model::{LocalDate, ViewMode};

/// Header row. Day/Week toggle = `Tabs` (`Pill`, `equal_width`).
/// `week_label` e.g. "This week" / "1–6 Dec"; menu opens
/// lab days, reminders and "fix a day order".
#[component]
pub fn TimetableHeader(
    view: ViewMode,
    week_start: LocalDate,
    refreshing: bool,
    on_view: EventHandler<ViewMode>,
    on_refresh: EventHandler<()>,
    on_shift_week: EventHandler<i32>,
    on_open_menu: EventHandler<()>,
) -> Element {
    todo!()
}
