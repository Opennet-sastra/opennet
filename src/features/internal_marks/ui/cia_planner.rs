//! Next-CIA planner: `Stepper` for target internal (0..=50), assignment input when the
//! portal has none, result line from `logic::cia_plan::next_cia`.

use dioxus::prelude::*;

use crate::features::internal_marks::model::CourseMarks;

#[component]
pub fn CiaPlanner(course: CourseMarks, target: u8, on_target: EventHandler<u8>) -> Element {
    todo!()
}
