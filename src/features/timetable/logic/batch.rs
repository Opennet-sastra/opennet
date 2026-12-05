//! Split batches: a slot that lists two labs (e.g. Physics lab / Chemistry
//! lab on Tue P5-6 and again on Thu P5-6). Half the class does one lab on the
//! first day and the other on the second; the student picks which half they
//! are in once, stored as "on <day> I attend <course>" (`LabDayPreference`).

use crate::features::timetable::model::{
    Course, LabDayPreference, PeriodNo, RawEntry, Weekday, TEACHING_DAYS,
};

use super::resolve::{is_placeholder_subject, normalize_text};

/// One split group: the same set of courses sharing slots on one or more days.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitChoice {
    /// The courses in the slot, sorted by code.
    pub courses: Vec<Course>,
    /// Days the group meets, Mon..Sat order.
    pub days: Vec<Weekday>,
    /// Periods on the first day (for the label "P5-6").
    pub periods: Vec<PeriodNo>,
    /// Code attended on `days[0]`, if the student already picked.
    pub picked_first_day: Option<String>,
}

/// Distinct course codes in one cell, sorted (placeholders skipped).
pub fn cell_codes(entries: &[RawEntry], day: Weekday, period: PeriodNo) -> Vec<String> {
    let mut codes: Vec<String> = entries
        .iter()
        .filter(|e| e.day == day && e.period == period && !is_placeholder_subject(&e.subject_raw))
        .map(|e| normalize_text(&e.subject_raw))
        .collect();
    codes.sort();
    codes.dedup();
    codes
}

/// Which code to show in a cell with several candidates (`codes`, sorted):
/// 1. a pick for this day among the candidates;
/// 2. a pick on another day whose cell at `period` has the same candidates:
///    the other course (swapped batches);
/// 3. otherwise the first candidate (unpicked; the UI asks once).
pub fn choose_code(
    codes: &[String],
    day: Weekday,
    period: PeriodNo,
    entries: &[RawEntry],
    picks: &[LabDayPreference],
) -> Option<String> {
    if codes.len() <= 1 {
        return codes.first().cloned();
    }
    if let Some(p) = picks
        .iter()
        .find(|p| p.day == day && codes.contains(&p.course_code))
    {
        return Some(p.course_code.clone());
    }
    let swapped = picks.iter().find(|p| {
        p.day != day
            && codes.contains(&p.course_code)
            && cell_codes(entries, p.day, period) == codes
    });
    if let Some(p) = swapped {
        return codes.iter().find(|c| **c != p.course_code).cloned();
    }
    codes.first().cloned()
}

/// Every split group in the timetable, in day/period order.
pub fn split_choices(
    entries: &[RawEntry],
    courses: &[Course],
    picks: &[LabDayPreference],
) -> Vec<SplitChoice> {
    let mut periods: Vec<PeriodNo> = entries.iter().map(|e| e.period).collect();
    periods.sort();
    periods.dedup();
    let mut out: Vec<SplitChoice> = Vec::new();
    for &day in TEACHING_DAYS.iter() {
        for &period in &periods {
            let codes = cell_codes(entries, day, period);
            if codes.len() < 2 {
                continue;
            }
            let code_set = || -> Vec<String> { codes.clone() };
            match out
                .iter_mut()
                .find(|c| c.courses.iter().map(|x| x.code.clone()).collect::<Vec<_>>() == codes)
            {
                Some(group) => {
                    if !group.days.contains(&day) {
                        group.days.push(day);
                    } else if group.days.first() == Some(&day) && !group.periods.contains(&period) {
                        group.periods.push(period);
                    }
                }
                None => out.push(SplitChoice {
                    courses: code_set()
                        .into_iter()
                        .map(|code| {
                            courses
                                .iter()
                                .find(|c| c.code == code)
                                .cloned()
                                .unwrap_or(Course {
                                    name: code.clone(),
                                    code,
                                    ..Course::default()
                                })
                        })
                        .collect(),
                    days: vec![day],
                    periods: vec![period],
                    picked_first_day: None,
                }),
            }
        }
    }
    for group in &mut out {
        let codes: Vec<String> = group.courses.iter().map(|c| c.code.clone()).collect();
        let first = group.days[0];
        let period = group.periods[0];
        let has_pick = picks
            .iter()
            .any(|p| group.days.contains(&p.day) && codes.contains(&p.course_code));
        group.picked_first_day = has_pick
            .then(|| choose_code(&codes, first, period, entries, picks))
            .flatten();
    }
    out
}

/// The picks after choosing `code` on the group's first day: replaces any
/// earlier pick for this group's days and courses.
pub fn with_pick(
    picks: &[LabDayPreference],
    group: &SplitChoice,
    code: &str,
) -> Vec<LabDayPreference> {
    let mut out: Vec<LabDayPreference> = picks
        .iter()
        .filter(|p| {
            !(group.days.contains(&p.day) && group.courses.iter().any(|c| c.code == p.course_code))
        })
        .cloned()
        .collect();
    out.push(LabDayPreference {
        course_code: code.to_string(),
        day: group.days[0],
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(day: Weekday, period: u8, code: &str) -> RawEntry {
        RawEntry {
            day,
            period: PeriodNo(period),
            subject_raw: code.into(),
            room: None,
            faculty: None,
        }
    }

    fn course(code: &str, name: &str) -> Course {
        Course {
            code: code.into(),
            name: name.into(),
            ..Course::default()
        }
    }

    fn timetable() -> Vec<RawEntry> {
        vec![
            e(Weekday::Mon, 1, "MA101"),
            e(Weekday::Tue, 5, "PHYL"),
            e(Weekday::Tue, 5, "CHEL"),
            e(Weekday::Tue, 6, "PHYL"),
            e(Weekday::Tue, 6, "CHEL"),
            e(Weekday::Thu, 5, "CHEL"),
            e(Weekday::Thu, 5, "PHYL"),
            e(Weekday::Thu, 6, "CHEL"),
            e(Weekday::Thu, 6, "PHYL"),
        ]
    }

    #[test]
    fn finds_the_swapped_lab_pair() {
        let courses = [
            course("PHYL", "Physics Lab"),
            course("CHEL", "Chemistry Lab"),
        ];
        let groups = split_choices(&timetable(), &courses, &[]);
        assert_eq!(groups.len(), 1);
        let g = &groups[0];
        assert_eq!(g.days, [Weekday::Tue, Weekday::Thu]);
        assert_eq!(g.periods, [PeriodNo(5), PeriodNo(6)]);
        assert_eq!(g.courses[0].name, "Chemistry Lab");
        assert_eq!(g.picked_first_day, None);
    }

    #[test]
    fn one_pick_sets_both_days() {
        let entries = timetable();
        let groups = split_choices(&entries, &[], &[]);
        let picks = with_pick(&[], &groups[0], "PHYL");
        let codes = cell_codes(&entries, Weekday::Tue, PeriodNo(5));
        assert_eq!(
            choose_code(&codes, Weekday::Tue, PeriodNo(5), &entries, &picks).as_deref(),
            Some("PHYL")
        );
        assert_eq!(
            choose_code(&codes, Weekday::Thu, PeriodNo(6), &entries, &picks).as_deref(),
            Some("CHEL")
        );
        assert_eq!(
            split_choices(&entries, &[], &picks)[0]
                .picked_first_day
                .as_deref(),
            Some("PHYL")
        );
        // Changing the pick replaces the old one.
        let again = with_pick(&picks, &groups[0], "CHEL");
        assert_eq!(again.len(), 1);
        assert_eq!(
            choose_code(&codes, Weekday::Thu, PeriodNo(5), &entries, &again).as_deref(),
            Some("PHYL")
        );
    }

    #[test]
    fn single_course_cells_are_untouched() {
        let entries = timetable();
        let codes = cell_codes(&entries, Weekday::Mon, PeriodNo(1));
        assert_eq!(
            choose_code(&codes, Weekday::Mon, PeriodNo(1), &entries, &[]).as_deref(),
            Some("MA101")
        );
    }
}
