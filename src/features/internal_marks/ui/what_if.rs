//! What-if: inputs for missing mid-term papers (/50) and assignment, predicted total,
//! and `GradeTargets` for the predicted total.

use dioxus::prelude::*;

use crate::features::internal_marks::model::{CourseMarks, WhatIf};

#[component]
pub fn WhatIfSection(
    course: CourseMarks,
    inputs: WhatIf,
    on_change: EventHandler<WhatIf>,
) -> Element {
    todo!()
}
