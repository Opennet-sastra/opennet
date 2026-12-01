//! Target planner math. C = credits, G = GPA. See docs/features/cgpa.md.

use crate::features::cgpa::model::{Projection, RequiredSgpa, SemesterResult};

/// New CGPA after a semester: (G_now*C_now + sgpa*C_next) / (C_now + C_next).
/// `None` when C_now + C_next == 0.
pub fn projected_cgpa(
    _cgpa_now: f32,
    _credits_now: u32,
    _sgpa_next: f32,
    _credits_next: u32,
) -> Option<Projection> {
    todo!()
}

/// SGPA needed next semester for target T: (T*(C_now+C_next) - G_now*C_now) / C_next,
/// classified into AlreadySecured / Need / Unreachable. `None` when C_next == 0 or T outside 0..=10.
pub fn required_sgpa(
    _cgpa_now: f32,
    _credits_now: u32,
    _target: f32,
    _credits_next: u32,
) -> Option<RequiredSgpa> {
    todo!()
}

/// CGPA if one past semester's SGPA were replaced (what-if on a semester):
/// recomputes from the other semesters' (sgpa, credits) plus (new_sgpa, new_credits).
pub fn cgpa_replacing(
    _semesters: &[SemesterResult],
    _semester: u32,
    _new_sgpa: f32,
    _new_credits: u32,
) -> Option<f32> {
    todo!()
}

/// Highest CGPA reachable after `remaining_credits` more credits all at grade S.
pub fn best_reachable(_cgpa_now: f32, _credits_now: u32, _remaining_credits: u32) -> Option<f32> {
    todo!()
}
