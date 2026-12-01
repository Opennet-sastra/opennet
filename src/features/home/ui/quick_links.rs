//! Grid of navigation tiles (marks, exam schedule, syllabus, hostel attendance...).

use dioxus::prelude::*;

use crate::features::home::model::{HomeTarget, QuickLink};

/// Quick-link grid built from `crate::ui::ListRow` tiles.
#[component]
pub fn QuickLinkGrid(links: Vec<QuickLink>, on_open: EventHandler<HomeTarget>) -> Element {
    todo!()
}
