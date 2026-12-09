//! Overall attendance summary card; taps through to the attendance tab.

use dioxus::prelude::*;

use crate::features::home::model::AttendanceSummary;

/// Overall %, present / absent / total hours (`crate::ui::Card`).
#[component]
pub fn AttendanceCard(summary: Option<AttendanceSummary>, on_open: EventHandler<()>) -> Element {
    todo!()
}
