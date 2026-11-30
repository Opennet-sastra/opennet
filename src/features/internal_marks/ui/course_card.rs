//! One course: name, code, "New" badge, rounded internal "38 / 50", component rows,
//! and (expanded) grade targets, CIA planner and what-if sections.

use dioxus::prelude::*;

use crate::features::internal_marks::model::CourseMarks;

#[component]
pub fn CourseCard(
    course: CourseMarks,
    is_new: bool,
    expanded: bool,
    on_toggle: EventHandler<String>,
) -> Element {
    todo!()
}
