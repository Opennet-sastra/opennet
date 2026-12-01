//! End-semester marks needed per grade, given the internal total.

use crate::features::internal_marks::model::{EndSemTarget, GradeThreshold};

/// Overall % = internal(/50) + end_sem(/100) / 2.
pub fn overall(_internal: f32, _end_sem: f32) -> f32 {
    todo!()
}

/// Needed end-sem (/100) for one threshold: 2 * (min_total - round_half_up(internal)) (matches the official lookup table), clamped 0..=100.
pub fn target(_internal: f32, _threshold: GradeThreshold) -> EndSemTarget {
    todo!()
}

/// Targets for every grade in `THRESHOLDS` order.
pub fn targets(_internal: f32) -> Vec<EndSemTarget> {
    todo!()
}

/// Best grade still attainable (first attainable target), if any.
pub fn best_attainable(_internal: f32) -> Option<&'static str> {
    todo!()
}
