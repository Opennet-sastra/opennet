//! Pure semester-progress math. Positions are measured in TEACHING HOURS
//! (not calendar days) so holidays don't move the bar.

use super::model::{ProgressMarker, SemesterProgress};
use crate::features::attendance::bunk_planner::model::{CalendarDay, DailyHours};
use crate::features::attendance::model::LocalDate;

/// Teaching hours from semester start up to and including `date`.
pub fn hours_until(
    calendar: &[CalendarDay],
    hours: &DailyHours,
    start: LocalDate,
    date: LocalDate,
) -> u32 {
    todo!()
}

/// hours_until(today) / semester_hours, clamped to 0..=1; 0 when total is 0.
pub fn progress_fraction(done: u32, total: u32) -> f32 {
    todo!()
}

/// Exam and event markers inside [start, end], first occurrence of each,
/// positioned by hours_until(marker_date) / total.
pub fn markers(
    calendar: &[CalendarDay],
    hours: &DailyHours,
    start: LocalDate,
    end: LocalDate,
) -> Vec<ProgressMarker> {
    todo!()
}

/// Full progress model for the card.
pub fn semester_progress(
    calendar: &[CalendarDay],
    hours: &DailyHours,
    start: LocalDate,
    end: LocalDate,
    today: LocalDate,
) -> SemesterProgress {
    todo!()
}
