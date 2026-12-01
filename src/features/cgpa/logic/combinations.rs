//! Grade combinations reaching a target SGPA for a given credit mix.

use crate::features::cgpa::model::{CombinationStrategy, GradeCombination};

/// Multiset of course credits for next semester, e.g. [4, 4, 3, 3, 2]; zeros dropped.
pub fn credit_mix(_credits: &[u32]) -> Vec<u32> {
    todo!()
}

/// One combination for `strategy`: greedy smallest grade >= remaining ideal points,
/// then tighten (downgrade while still >= target). `None` if even all-S misses target.
pub fn combination(
    _target_sgpa: f32,
    _mix: &[u32],
    _strategy: CombinationStrategy,
) -> Option<GradeCombination> {
    todo!()
}

/// Up to `max` distinct combinations across all strategies, closest to target first.
pub fn combinations(_target_sgpa: f32, _mix: &[u32], _max: usize) -> Vec<GradeCombination> {
    todo!()
}
