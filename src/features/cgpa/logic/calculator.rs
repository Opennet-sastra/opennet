//! Evaluate the running-semester SGPA calculator.

use crate::features::cgpa::model::{CalcOutcome, CalcRow};

/// SGPA over included rows; MissingCredits before MissingGrades; projects CGPA with
/// `logic::planner::projected_cgpa` when `credits_now > 0`, else projected = sgpa.
pub fn evaluate(_rows: &[CalcRow], _cgpa_now: Option<f32>, _credits_now: u32) -> CalcOutcome {
    todo!()
}

/// Merge fresh registered courses into an existing draft: keep the user's grade/credit
/// edits and manual rows (matched by code), drop registered rows no longer present.
pub fn merge_registered(_draft: &[CalcRow], _fresh: &[CalcRow]) -> Vec<CalcRow> {
    todo!()
}
