//! Bottom `Sheet` with one semester's courses: code, name, credits, grade badge,
//! re-attempt marker, CIA mark; footer shows credits and credit-points.

use dioxus::prelude::*;

use crate::features::cgpa::model::SemesterResult;

#[component]
pub fn SemesterSheet(semester: Option<SemesterResult>, on_close: EventHandler<()>) -> Element {
    todo!()
}
