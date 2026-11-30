//! Pure bunk-planner math. Inputs: calendar day orders (timetable model),
//! timetable entries already run through the timetable pipeline (lab
//! preferences + slot overrides applied), and `today`. No IO, no clock.

use super::model::{
    CalendarDay, CourseBunkPlan, DailyHours, ExamKind, LabDayPreference, OverallBunkPlan, RawEntry,
    RotationGroup, SemesterBounds, WeeklyPeriods, WorkingDayCorrection, WorkingDays,
};
use crate::features::attendance::model::{
    AttendanceRecord, LocalDate, PerWeekday, Target, Weekday,
};

/// Parses an exam label ("CIA I", "CIA - II", "Model Exam III", "End Semester") exactly,
/// matching whole roman numerals (no substring tricks).
pub fn exam_kind(label: &str) -> ExamKind {
    todo!()
}

/// Bounds of the semester containing `today`: the run of instructional days
/// around `today`, split from the neighbouring semester at the exam/vacation
/// gap after CIA III / end-sem. No hard-coded month cutoffs.
pub fn semester_bounds(calendar: &[CalendarDay], today: LocalDate) -> Option<SemesterBounds> {
    todo!()
}

/// Instructional days per weekday in [from, to]; Saturdays credited to the
/// weekday they follow; holidays / exams / Unknown skipped.
pub fn count_working_days(calendar: &[CalendarDay], from: LocalDate, to: LocalDate) -> WorkingDays {
    todo!()
}

/// weekdays + saturdays_following + correction, clamped at 0 per weekday.
pub fn effective_days(days: &WorkingDays, correction: &WorkingDayCorrection) -> PerWeekday<u32> {
    todo!()
}

/// Distinct periods with a class per weekday (default daily hours).
pub fn daily_hours_from_entries(entries: &[RawEntry]) -> DailyHours {
    todo!()
}

/// Σ_d days[d] * hours[d].
pub fn semester_hours(days: &PerWeekday<u32>, hours: &DailyHours) -> u32 {
    todo!()
}

/// Hours that may be missed over the semester: total - ceil(total * t / 100).
pub fn max_bunkable(total: u32, target: Target) -> u32 {
    todo!()
}

/// Overall plan. `hours_left` = semester_hours(remaining days after today).
/// projected_if_attend_all = (present + left) / (present + absent + left);
/// projected_if_use_all    = (present + left - min(remaining, left)) / (present + absent + left).
pub fn overall_plan(
    semester_hours: u32,
    present: u32,
    absent: u32,
    hours_left: u32,
    target: Target,
) -> OverallBunkPlan {
    todo!()
}

/// Union-find over (day, period) slots that hold more than one course.
pub fn detect_rotation_groups(entries: &[RawEntry]) -> Vec<RotationGroup> {
    todo!()
}

/// Weekly periods per course, excluding rotation slots.
pub fn weekly_periods(entries: &[RawEntry], rotation: &[RotationGroup]) -> Vec<WeeklyPeriods> {
    todo!()
}

/// Rotation share for `course`: Σ_groups containing it of
/// (Σ_d group.slots_per_day[d] * days[d]) / group.courses.len(), rounded down once.
pub fn rotation_share(course: &str, rotation: &[RotationGroup], days: &PerWeekday<u32>) -> u32 {
    todo!()
}

/// Σ_d weekly[d] * days[d] + rotation share (budget is applied to this total, not per part).
pub fn course_semester_periods(
    weekly: &PerWeekday<u32>,
    rotation_share: u32,
    days: &PerWeekday<u32>,
) -> u32 {
    todo!()
}

/// Per-course plans for every portal course, matched by normalised code.
/// Missing data yields `gap` instead of a fallback to hours conducted so far.
/// `labs_needing_day` comes from timetable::logic::labs_needing_choice.
pub fn course_plans(
    courses: &[AttendanceRecord],
    entries: &[RawEntry],
    labs_needing_day: &[(String, Vec<Weekday>)],
    days: &PerWeekday<u32>,
    target: Target,
) -> Vec<CourseBunkPlan> {
    todo!()
}

/// True when a saved preference points at a day the lab never runs (stale after a timetable change).
pub fn is_stale_lab_preference(pref: &LabDayPreference, entries: &[RawEntry]) -> bool {
    todo!()
}
