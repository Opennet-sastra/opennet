//! Streak types.

use crate::features::attendance::model::LocalDate;

/// Streak health.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreakStatus {
    Active,  // current >= 2 and last class attended
    AtRisk,  // current == 1
    Broken,  // current == 0 (last class missed) or no data
}

/// Streak for one course, counted in class hours.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CourseStreak {
    pub course_code: String,
    pub current: u32,               // consecutive present hours ending at the latest class
    pub longest: u32,               // longest run of present hours this semester
    pub last_class: Option<LocalDate>,
    pub status: StreakStatus,
}
