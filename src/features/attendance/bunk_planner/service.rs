//! IO for the bunk planner. The calendar comes from
//! `TimetableService::calendar_days()` and lab preferences from the
//! timetable's `UserEdits`; only planner-specific settings live here.

use super::model::{DailyHours, SemesterBounds, WorkingDayCorrection};

/// User-edited hours per weekday (None -> derive from the timetable).
pub fn load_daily_hours() -> Option<DailyHours> {
    todo!()
}

/// Saves user-edited hours per weekday; `None` clears back to timetable-derived.
pub fn save_daily_hours(hours: Option<&DailyHours>) {
    todo!()
}

/// Corrections saved for this semester (keyed by its start date); other semesters' are ignored.
pub fn load_corrections(semester: &SemesterBounds) -> WorkingDayCorrection {
    todo!()
}

/// Saves corrections for this semester.
pub fn save_corrections(semester: &SemesterBounds, c: &WorkingDayCorrection) {
    todo!()
}
