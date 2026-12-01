//! "What do I need on the next mid-term to reach internal T?"

use crate::features::internal_marks::model::{Component, NextCia};

/// Number of mid-terms a theory course has (3; best two count).
pub const MIDS_PER_COURSE: usize = 3;

/// Required next paper mark for internal target `target` (integer, rounded total):
/// need x >= target - 0.5 - other - assignment (x recorded scale), then
/// paper = ceil(x * 50 / mid_max). `assignment` overrides a missing assignment mark.
pub fn next_cia(_components: &[Component], _target: u8, _assignment: Option<f32>) -> NextCia {
    todo!()
}

/// Highest integer internal reachable if every remaining paper scores 50/50.
pub fn max_reachable(_components: &[Component], _assignment: Option<f32>) -> u8 {
    todo!()
}
