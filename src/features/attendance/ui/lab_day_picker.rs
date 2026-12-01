//! Lab-day chooser.

use dioxus::prelude::*;

use crate::features::attendance::model::Weekday;

/// SegmentedControl of the lab's scheduled days; saving writes a timetable LabDayPreference (shared with the timetable tab) and recomputes plans.
#[component]
pub fn LabDayPicker(
    course_code: String,
    options: Vec<Weekday>,
    selected: Option<Weekday>,
) -> Element {
    todo!()
}
