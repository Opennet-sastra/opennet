//! Internal total out of 50. Formulas in docs/features/internal-marks.md.

use crate::features::internal_marks::model::{Component, CourseKind, InternalTotal};

/// Per user spec: max internal = 50.
pub const INTERNAL_MAX: f32 = 50.0;

/// Default recorded max of one mid-term when the portal omits it.
pub const DEFAULT_MID_MAX: f32 = 20.0;

/// Theory: best two mid-terms (ranked by fraction scored/max) + assignment component(s).
/// Lab: sum of all counted components. Both capped at `INTERNAL_MAX`; Absent counts 0.
pub fn total(_kind: CourseKind, _components: &[Component]) -> InternalTotal {
    todo!()
}

/// Best `n` mid-terms by scored/max (entered or absent ones only).
pub fn best_mids(_components: &[Component], _n: usize) -> Vec<&Component> {
    todo!()
}

/// Recorded max per mid-term for this course (first entered mid's max, else default).
pub fn mid_max(_components: &[Component]) -> f32 {
    todo!()
}

/// Assignment budget: 50 - 2 * mid_max, never negative.
pub fn assignment_max(_mid_max: f32) -> f32 {
    todo!()
}

/// Mid-term paper mark (out of 50) -> recorded mark: paper * mid_max / 50.
pub fn scale_paper(_paper: f32, _mid_max: f32) -> f32 {
    todo!()
}

/// Integer internal shown to the user: round-half-up of the total.
pub fn rounded(_total: InternalTotal) -> u8 {
    todo!()
}
