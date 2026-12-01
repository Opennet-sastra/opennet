//! Pure streak math over the merged hour grid (effective statuses; OD counts as present).

use super::model::{CourseStreak, StreakStatus};
use crate::features::attendance::model::{DayRecord, HourStatus};

/// Chronological (oldest -> newest) effective statuses of one course's
/// scheduled hours; NotScheduled hours skipped.
pub fn course_sequence(days: &[DayRecord], course_code: &str) -> Vec<HourStatus> {
    todo!()
}

/// Run of Present at the END of the sequence.
pub fn current_streak(seq: &[HourStatus]) -> u32 {
    todo!()
}

/// Longest run of Present anywhere in the sequence.
pub fn longest_streak(seq: &[HourStatus]) -> u32 {
    todo!()
}

/// Status from the current streak: 0 -> Broken, 1 -> AtRisk, >=2 -> Active.
pub fn streak_status(current: u32) -> StreakStatus {
    todo!()
}

/// Streaks for every course code in the grid.
pub fn all_streaks(days: &[DayRecord], course_codes: &[String]) -> Vec<CourseStreak> {
    todo!()
}
