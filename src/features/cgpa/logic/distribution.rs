//! Grade histogram over latest attempts.

use crate::features::cgpa::model::{CourseAttempt, GradeDistribution};

/// Count each grade in `GRADE_ORDER` overall and per semester; `Other` grades are not bucketed.
pub fn distribution(_latest: &[CourseAttempt]) -> GradeDistribution {
    todo!()
}

/// Per-semester grade pills: (grade, count) with count > 0, in `GRADE_ORDER`.
pub fn semester_pills(
    _semester_attempts: &[CourseAttempt],
) -> Vec<(crate::features::cgpa::model::Grade, u32)> {
    todo!()
}
