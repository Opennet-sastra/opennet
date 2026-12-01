//! One course row.

use dioxus::prelude::*;

use crate::features::attendance::bunk_planner::model::CourseBunkPlan;
use crate::features::attendance::model::CourseView;

/// Collapsed: code, name, percent ProgressBar, present/total, Badge
/// ("can skip N" / "attend N to recover"). Expanded: semester plan (or set-up
/// prompt / LabDayPicker), portal vs adjusted numbers, streak chip,
/// "Absent dates" button.
#[component]
pub fn CourseRow(course: CourseView, plan: Option<CourseBunkPlan>) -> Element {
    todo!()
}
