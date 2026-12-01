//! Predicted internal total with hypothetical marks for missing components.

use crate::features::internal_marks::model::{CourseMarks, InternalTotal, WhatIf};

/// Number of mid-terms still to be entered (MIDS_PER_COURSE - entered/absent ones).
pub fn missing_mids(_course: &CourseMarks) -> usize {
    todo!()
}

/// Whether the what-if section applies (theory course with something missing).
pub fn applies(_course: &CourseMarks) -> bool {
    todo!()
}

/// Total with each missing paper scaled via `scale_paper`, assignment clamped to its budget,
/// then the normal best-two rule. Entered marks are never replaced.
pub fn predict(_course: &CourseMarks, _inputs: &WhatIf) -> InternalTotal {
    todo!()
}
