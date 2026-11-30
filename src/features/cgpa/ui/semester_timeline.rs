//! Vertical list of semesters (SGPA, credits, grade pills); tap opens `SemesterSheet`.

use dioxus::prelude::*;

use crate::features::cgpa::model::SemesterResult;

#[component]
pub fn SemesterTimeline(semesters: Vec<SemesterResult>, on_open: EventHandler<u32>) -> Element {
    todo!()
}
