//! Pure bunk-planner math. Inputs: calendar day orders (timetable model),
//! timetable entries already run through the timetable pipeline (lab
//! preferences + slot overrides applied), and `today`. No IO, no clock.

use super::model::DayOrder;
use super::model::{
    CalendarDay, CourseBunkPlan, DailyHours, ExamKind, LabDayPreference, OverallBunkPlan,
    PlannerInputs, RawEntry, RotationGroup, SemesterBounds, WeeklyPeriods, WorkingDayCorrection,
    WorkingDays,
};
use crate::features::attendance::model::{
    AttendanceRecord, LocalDate, PerWeekday, Target, Weekday,
};
use crate::features::timetable::logic::weekday_of;

/// Parses an exam label ("CIA I", "CIA - II", "Model Exam III", "End Semester") exactly,
/// matching whole roman numerals (no substring tricks).
pub fn exam_kind(label: &str) -> ExamKind {
    // Split into whole words: "CIA - II" -> ["CIA", "II"], "End-Semester" -> ["END", "SEMESTER"].
    let words: Vec<String> = label
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_uppercase)
        .collect();
    let has = |w: &str| words.iter().any(|x| x == w);
    if has("END") && words.iter().any(|x| x.starts_with("SEM")) {
        return ExamKind::EndSemester;
    }
    if !(has("CIA") || has("MODEL") || has("EXAM")) {
        return ExamKind::Other;
    }
    // The number must be its own word: "III" is CIA 3, never CIA 1 + "II".
    match words.last().map(String::as_str) {
        Some("I" | "1") => ExamKind::Cia1,
        Some("II" | "2") => ExamKind::Cia2,
        Some("III" | "3") => ExamKind::Cia3,
        _ => ExamKind::Other,
    }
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
    let mut out = WorkingDays::default();
    for day in calendar.iter().filter(|d| from <= d.date && d.date <= to) {
        let DayOrder::Follows(follows) = day.order else {
            continue;
        };
        let bucket = if weekday_of(day.date) == Weekday::Sat {
            &mut out.saturdays_following
        } else {
            &mut out.weekdays
        };
        if let Some(n) = slot_mut(bucket, follows) {
            *n += 1;
        }
    }
    out
}

/// Mutable Mon..Fri slot; `None` for Sat/Sun (no timetable of their own).
pub(crate) fn slot_mut<T>(pw: &mut PerWeekday<T>, day: Weekday) -> Option<&mut T> {
    match day {
        Weekday::Mon => Some(&mut pw.mon),
        Weekday::Tue => Some(&mut pw.tue),
        Weekday::Wed => Some(&mut pw.wed),
        Weekday::Thu => Some(&mut pw.thu),
        Weekday::Fri => Some(&mut pw.fri),
        Weekday::Sat | Weekday::Sun => None,
    }
}

/// Mon..Fri slot by value; 0/default for Sat/Sun.
pub(crate) fn slot<T: Copy + Default>(pw: &PerWeekday<T>, day: Weekday) -> T {
    match day {
        Weekday::Mon => pw.mon,
        Weekday::Tue => pw.tue,
        Weekday::Wed => pw.wed,
        Weekday::Thu => pw.thu,
        Weekday::Fri => pw.fri,
        Weekday::Sat | Weekday::Sun => T::default(),
    }
}

/// The five teaching weekdays, in order.
pub const TEACHING_DAYS: [Weekday; 5] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
];

/// weekdays + saturdays_following + correction, clamped at 0 per weekday.
pub fn effective_days(days: &WorkingDays, correction: &WorkingDayCorrection) -> PerWeekday<u32> {
    let mut out = PerWeekday::<u32>::default();
    for d in TEACHING_DAYS {
        let base =
            i64::from(slot(&days.weekdays, d)) + i64::from(slot(&days.saturdays_following, d));
        let value = (base + i64::from(slot(correction, d))).clamp(0, i64::from(u32::MAX));
        if let Some(n) = slot_mut(&mut out, d) {
            *n = u32::try_from(value).unwrap_or(0);
        }
    }
    out
}

/// Distinct periods with a class per weekday (default daily hours).
pub fn daily_hours_from_entries(entries: &[RawEntry]) -> DailyHours {
    use std::collections::BTreeSet;
    // A set per weekday, so two batches sharing a period count it once.
    let mut periods: [BTreeSet<u8>; 5] = Default::default();
    for e in entries.iter().filter(|e| !e.subject_raw.trim().is_empty()) {
        let slot = match e.day {
            Weekday::Mon => 0,
            Weekday::Tue => 1,
            Weekday::Wed => 2,
            Weekday::Thu => 3,
            Weekday::Fri => 4,
            // Saturdays run a weekday's order (credited via the calendar).
            Weekday::Sat | Weekday::Sun => continue,
        };
        periods[slot].insert(e.period.0);
    }
    let n = |i: usize| periods[i].len() as u32;
    PerWeekday {
        mon: n(0),
        tue: n(1),
        wed: n(2),
        thu: n(3),
        fri: n(4),
    }
}

/// Σ_d days[d] * hours[d].
pub fn semester_hours(days: &PerWeekday<u32>, hours: &DailyHours) -> u32 {
    TEACHING_DAYS
        .into_iter()
        .map(|d| slot(days, d).saturating_mul(slot(hours, d)))
        .fold(0u32, u32::saturating_add)
}

/// Hours that may be missed over the semester: total - ceil(total * t / 100).
pub fn max_bunkable(total: u32, target: Target) -> u32 {
    let t = u64::from(target.0.min(100));
    let must_attend = (u64::from(total) * t).div_ceil(100);
    u32::try_from(u64::from(total) - must_attend).unwrap_or(0)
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
    let max = max_bunkable(semester_hours, target);
    let remaining = max.saturating_sub(absent);
    let denom = u64::from(present) + u64::from(absent) + u64::from(hours_left);
    #[allow(clippy::cast_precision_loss)]
    let pct = |attended: u64| (denom > 0).then(|| attended as f32 * 100.0 / denom as f32);
    let attend_all = u64::from(present) + u64::from(hours_left);
    OverallBunkPlan {
        semester_hours,
        max_bunkable: max,
        used: absent,
        remaining,
        over_by: absent.saturating_sub(max),
        projected_if_attend_all: pct(attend_all),
        projected_if_use_all: pct(attend_all - u64::from(remaining.min(hours_left))),
    }
}

/// Overall plan for the current inputs, hours and corrections. Corrections are
/// treated as changes still ahead (unplanned holidays / extra days), so they
/// move both the semester total and the hours left. `None` when the semester
/// has no teaching hours (no timetable, or every day corrected away).
pub fn plan_for(
    inputs: &PlannerInputs,
    hours: &DailyHours,
    correction: &WorkingDayCorrection,
    present: u32,
    absent: u32,
    target: Target,
) -> Option<OverallBunkPlan> {
    let total = semester_hours(&effective_days(&inputs.working, correction), hours);
    if total == 0 {
        return None;
    }
    let done = semester_hours(
        &effective_days(&inputs.working_done, &WorkingDayCorrection::default()),
        hours,
    );
    Some(overall_plan(
        total,
        present,
        absent,
        total.saturating_sub(done),
        target,
    ))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exam_kind_reads_the_published_cia_labels() {
        // Exact labels from the 2026-27 calendar.
        assert_eq!(exam_kind("CIA I"), ExamKind::Cia1);
        assert_eq!(exam_kind("CIA II"), ExamKind::Cia2);
        assert_eq!(exam_kind("CIA III"), ExamKind::Cia3);
    }

    #[test]
    fn exam_kind_accepts_other_spellings() {
        assert_eq!(exam_kind("CIA - II"), ExamKind::Cia2);
        assert_eq!(exam_kind("cia-3"), ExamKind::Cia3);
        assert_eq!(exam_kind("Model Exam III"), ExamKind::Cia3);
        assert_eq!(exam_kind("End Semester"), ExamKind::EndSemester);
        assert_eq!(exam_kind("End-Sem Exams"), ExamKind::EndSemester);
    }

    fn entry(day: Weekday, period: u8, subject: &str) -> RawEntry {
        RawEntry {
            day,
            period: crate::features::attendance::model::PeriodNo(period),
            subject_raw: subject.into(),
            room: None,
            faculty: None,
        }
    }

    #[test]
    fn daily_hours_counts_distinct_class_periods() {
        let entries = [
            entry(Weekday::Mon, 1, "CSE301"),
            entry(Weekday::Mon, 2, "CSE302"),
            // Two batches in the same period: still one hour.
            entry(Weekday::Mon, 2, "CSE303"),
            entry(Weekday::Tue, 5, "MAT201"),
            // Blank cells and Saturday rows don't count.
            entry(Weekday::Wed, 3, "  "),
            entry(Weekday::Sat, 1, "CSE301"),
        ];
        let h = daily_hours_from_entries(&entries);
        assert_eq!(
            h,
            PerWeekday {
                mon: 2,
                tue: 1,
                wed: 0,
                thu: 0,
                fri: 0
            }
        );
        assert_eq!(daily_hours_from_entries(&[]), PerWeekday::default());
    }

    fn day(y: i32, m: u8, d: u8, order: DayOrder) -> CalendarDay {
        CalendarDay {
            date: LocalDate {
                year: y,
                month: m,
                day: d,
            },
            order,
        }
    }

    fn date(y: i32, m: u8, d: u8) -> LocalDate {
        LocalDate {
            year: y,
            month: m,
            day: d,
        }
    }

    #[test]
    fn working_days_credit_saturdays_to_the_day_they_follow() {
        use crate::features::timetable::model::NoClassReason;
        // 2026-12-07 is a Monday; 2026-12-12 a Saturday.
        let cal = [
            day(2026, 12, 7, DayOrder::Follows(Weekday::Mon)),
            day(2026, 12, 8, DayOrder::Follows(Weekday::Tue)),
            day(
                2026,
                12,
                9,
                DayOrder::NoClasses(NoClassReason::Holiday(String::new())),
            ),
            day(2026, 12, 10, DayOrder::Unknown),
            day(2026, 12, 12, DayOrder::Follows(Weekday::Wed)),
            // Outside the range.
            day(2026, 12, 14, DayOrder::Follows(Weekday::Mon)),
        ];
        let w = count_working_days(&cal, date(2026, 12, 7), date(2026, 12, 13));
        assert_eq!((w.weekdays.mon, w.weekdays.tue, w.weekdays.wed), (1, 1, 0));
        assert_eq!(w.saturdays_following.wed, 1);
        let fix = PerWeekday {
            mon: -3,
            tue: 0,
            wed: 2,
            thu: 0,
            fri: 0,
        };
        let e = effective_days(&w, &fix);
        // Clamped at 0, Saturday added to Wednesday, correction applied.
        assert_eq!((e.mon, e.tue, e.wed), (0, 1, 3));
    }

    #[test]
    fn semester_hours_and_budget() {
        let days = PerWeekday {
            mon: 10,
            tue: 10,
            wed: 10,
            thu: 10,
            fri: 9,
        };
        let hours = PerWeekday {
            mon: 2,
            tue: 2,
            wed: 2,
            thu: 2,
            fri: 1,
        };
        assert_eq!(semester_hours(&days, &hours), 89);
        // H not divisible by 4: 87 - ceil(65.25) = 21.
        assert_eq!(max_bunkable(87, Target(75)), 21);
        assert_eq!(max_bunkable(100, Target(75)), 25);
        assert_eq!(max_bunkable(100, Target(100)), 0);
        assert_eq!(max_bunkable(100, Target(0)), 100);
        assert_eq!(max_bunkable(0, Target(75)), 0);
    }

    #[test]
    fn overall_plan_tracks_remaining_and_projections() {
        let p = overall_plan(400, 150, 30, 200, Target(75));
        assert_eq!((p.max_bunkable, p.remaining, p.over_by), (100, 70, 0));
        let all = p.projected_if_attend_all.unwrap_or_default();
        assert!((all - 350.0 * 100.0 / 380.0).abs() < 1e-3);
        let use_all = p.projected_if_use_all.unwrap_or_default();
        assert!((use_all - 280.0 * 100.0 / 380.0).abs() < 1e-3);

        let over = overall_plan(100, 50, 40, 10, Target(75));
        assert_eq!((over.remaining, over.over_by), (0, 15));
        assert!(overall_plan(0, 0, 0, 0, Target(75))
            .projected_if_attend_all
            .is_none());
    }

    #[test]
    fn exam_kind_never_guesses() {
        assert_eq!(exam_kind("CIA"), ExamKind::Other);
        assert_eq!(exam_kind("CIA IV"), ExamKind::Other);
        assert_eq!(exam_kind("Kuruksastra"), ExamKind::Other);
        assert_eq!(exam_kind("CIAIII"), ExamKind::Other);
        assert_eq!(exam_kind(""), ExamKind::Other);
    }
}
