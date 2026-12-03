//! Pure attendance math. No IO, no Dioxus, no clocks: every input is passed in
//! so each function is unit-testable. Formulas are in the feature doc.

use super::model::{
    AbsentHourRecord, AttendanceRecord, CourseView, DayRecord, DayTotals, HourCell, HourOverride,
    HourStatus, LocalDate, Standing, Summary, Target,
};
use crate::features::timetable::model::DaySchedule;

/// Default minimum attendance (percent).
pub const DEFAULT_TARGET: Target = Target(75);

/// Remaining-bunk count at or below which a course shows `Standing::Caution`.
pub const CAUTION_MARGIN: u32 = 2;

/// present / total * 100; `None` when total == 0 (never show 0% for "no classes yet").
pub fn percent(present: u32, total: u32) -> Option<f32> {
    (total > 0).then(|| (f64::from(present) / f64::from(total) * 100.0) as f32)
}

/// Exact integer check `present * 100 >= target * total` (no float rounding at the boundary).
pub fn meets_target(present: u32, total: u32, target: Target) -> bool {
    u64::from(present) * 100 >= u64::from(target.0) * u64::from(total)
}

/// Classes that can be skipped from now on, assuming no further classes are
/// attended in between, while staying >= target:
/// floor((100*present - t*total) / t); 0 when already below target.
pub fn bunks_available(present: u32, total: u32, target: Target) -> u32 {
    let t = u64::from(target.0);
    let have = u64::from(present) * 100;
    let need = t * u64::from(total);
    if t == 0 || have < need {
        return 0;
    }
    u32::try_from((have - need) / t).unwrap_or(u32::MAX)
}

/// Consecutive classes that must be attended to climb back to target:
/// ceil((t*total - 100*present) / (100 - t)); 0 when already at/above target;
/// `None` when target == 100 and any absence exists (unreachable).
pub fn classes_to_recover(present: u32, total: u32, target: Target) -> Option<u32> {
    if meets_target(present, total, target) {
        return Some(0);
    }
    let t = u64::from(target.0);
    if t >= 100 {
        return None;
    }
    let gap = t * u64::from(total) - u64::from(present) * 100;
    Some(u32::try_from(gap.div_ceil(100 - t)).unwrap_or(u32::MAX))
}

/// Percentage after skipping `skip` more classes (what-if slider).
pub fn percent_after_skipping(present: u32, total: u32, skip: u32) -> Option<f32> {
    todo!()
}

/// Percentage after attending `attend` more classes (what-if slider).
pub fn percent_after_attending(present: u32, total: u32, attend: u32) -> Option<f32> {
    todo!()
}

/// Safe / Caution / Below from the bunk margin, with one shared threshold for every card.
pub fn standing(present: u32, total: u32, target: Target) -> Standing {
    if !meets_target(present, total, target) {
        Standing::Below
    } else if bunks_available(present, total, target) <= CAUTION_MARGIN {
        Standing::Caution
    } else {
        Standing::Safe
    }
}

/// Upper-cases and strips whitespace and the section suffix ("CSE 101-A" -> "CSE101").
/// The ONE normaliser used everywhere course codes are compared.
pub fn normalize_course_code(code: &str) -> String {
    todo!()
}

/// Overall numbers = sums over course rows (present, absent, total) then `percent`.
pub fn summarize_courses(courses: &[CourseView]) -> Summary {
    let (present, absent, total) = courses.iter().fold((0, 0, 0), |(p, a, t), c| {
        (p + c.present, a + c.absent, t + c.total)
    });
    Summary {
        present,
        absent,
        total,
        percent: percent(present, total),
    }
}

/// Present / absent / scheduled counts of one day from effective statuses.
pub fn day_totals(day: &DayRecord) -> DayTotals {
    todo!()
}

/// Effective status of one hour: OD -> Present (unless superseded), manual
/// absent on a NotScheduled slot -> Absent, else raw.
pub fn effective_status(
    raw: HourStatus,
    is_od: bool,
    od_superseded: bool,
    is_manual_absent: bool,
) -> (HourStatus, HourOverride) {
    todo!()
}

/// Per-course (present, absent, total) delta implied by one overridden hour:
/// OD on Absent -> (+1,-1,0); OD on NotScheduled -> (+1,0,+1);
/// manual absent on NotScheduled -> (0,+1,+1); anything else -> (0,0,0).
pub fn override_delta(cell: &HourCell) -> (i32, i32, i32) {
    todo!()
}

/// Applies all override deltas from the hour grid to the portal course rows
/// (matched by `normalize_course_code`) and recomputes percentages.
pub fn adjust_courses(courses: &[AttendanceRecord], days: &[DayRecord]) -> Vec<CourseView> {
    todo!()
}

/// Wraps portal rows unchanged (used when overrides are hidden / preview off).
pub fn unadjusted_courses(courses: &[AttendanceRecord]) -> Vec<CourseView> {
    courses
        .iter()
        .map(|r| CourseView {
            record: r.clone(),
            present: r.present_hours,
            absent: r.absent_hours,
            total: r.total_hours,
            percent: percent(r.present_hours, r.total_hours),
        })
        .collect()
}

/// Days with at least one effective absent, newest first (absent-only filter).
pub fn absent_days(days: &[DayRecord]) -> Vec<&DayRecord> {
    todo!()
}

/// Groups sastrakit absent-hour rows by date (newest first) for the absent-dates sheet;
/// optionally restricted to one course code.
pub fn group_absent_hours<'a>(
    rows: &'a [AbsentHourRecord],
    course: Option<&str>,
) -> Vec<(LocalDate, Vec<&'a AbsentHourRecord>)> {
    todo!()
}

/// Parses the portal date strings seen so far ("dd-mm-yyyy", "dd-Mon-yyyy",
/// "yyyy-mm-dd", optional "|Day" suffix) into a `LocalDate`.
pub fn parse_portal_date(s: &str) -> Option<LocalDate> {
    todo!()
}

/// Fills each hour's course code / name / start time from the resolved
/// timetable day whose order matches `DayRecord::follows`. Portal hour N maps
/// to timetable `PeriodNo(N)`; no lunch-shift heuristics (see doc pitfalls).
pub fn attach_courses(
    days: &mut [DayRecord],
    schedule: &[DaySchedule],
    courses: &[AttendanceRecord],
) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const T75: Target = Target(75);

    #[test]
    fn percent_none_without_classes() {
        assert_eq!(percent(0, 0), None);
        assert_eq!(percent(44, 50), Some(88.0));
    }

    #[test]
    fn meets_target_is_exact_at_boundary() {
        assert!(meets_target(30, 40, T75));
        assert!(!meets_target(29, 40, T75));
        assert!(meets_target(0, 0, T75));
    }

    #[test]
    fn bunks_match_mockup_and_doc() {
        assert_eq!(bunks_available(30, 36, T75), 4);
        assert_eq!(bunks_available(44, 50, T75), 8);
        assert_eq!(bunks_available(38, 50, T75), 0);
        assert_eq!(bunks_available(46, 50, T75), 11);
        assert_eq!(bunks_available(164, 200, T75), 18);
        assert_eq!(bunks_available(36, 50, T75), 0);
        // the result really is the maximum
        let n = bunks_available(44, 50, T75);
        assert!(meets_target(44, 50 + n, T75));
        assert!(!meets_target(44, 50 + n + 1, T75));
    }

    #[test]
    fn recover_matches_mockup_and_doc() {
        assert_eq!(classes_to_recover(20, 30, T75), Some(10));
        assert_eq!(classes_to_recover(36, 50, T75), Some(6));
        assert_eq!(classes_to_recover(44, 50, T75), Some(0));
        assert_eq!(classes_to_recover(9, 10, Target(100)), None);
        assert_eq!(classes_to_recover(10, 10, Target(100)), Some(0));
    }

    #[test]
    fn standing_levels() {
        assert_eq!(standing(44, 50, T75), Standing::Safe);
        assert_eq!(standing(38, 50, T75), Standing::Caution);
        assert_eq!(standing(36, 50, T75), Standing::Below);
    }

    #[test]
    fn huge_numbers_do_not_overflow() {
        assert_eq!(bunks_available(u32::MAX, u32::MAX, T75), u32::MAX / 3);
    }
}
