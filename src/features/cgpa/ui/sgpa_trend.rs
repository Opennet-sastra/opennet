//! SGPA per semester as a small bar/line chart (ascending semester, value labels 2 dp).

use dioxus::prelude::*;

use crate::features::cgpa::model::SemesterResult;

#[component]
pub fn SgpaTrend(semesters: Vec<SemesterResult>, on_select: EventHandler<u32>) -> Element {
    todo!()
}
