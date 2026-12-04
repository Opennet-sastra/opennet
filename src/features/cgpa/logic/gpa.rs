//! SGPA / CGPA and credit totals. See the formulas in docs/features/cgpa.md.

use std::collections::BTreeMap;

use sastrakit::SemesterResultView;

use super::attempts::{dedupe, latest_per_course};
use super::distribution::distribution;
use super::grade::{is_arrear, is_pass, points};
use crate::features::cgpa::model::{
    CgpaSnapshot, CgpaSource, CourseAttempt, Grade, SemesterResult,
};

/// Credit-weighted grade points over GPA-bearing attempts:
/// sum(credits * points) / sum(credits). Skips 0-credit and `Grade::Other`.
/// F/Ab count with 0 points. `None` when no credits remain.
#[allow(clippy::cast_precision_loss)]
pub fn weighted_gpa(attempts: &[CourseAttempt]) -> Option<f32> {
    let (mut weighted, mut credits) = (0_u64, 0_u64);
    for a in attempts.iter().filter(|a| a.credits > 0) {
        if let Some(p) = points(&a.grade) {
            weighted += u64::from(a.credits) * u64::from(p);
            credits += u64::from(a.credits);
        }
    }
    (credits > 0).then(|| weighted as f32 / credits as f32)
}

/// SGPA of one semester over its latest attempts (`weighted_gpa`).
pub fn sgpa(semester_attempts: &[CourseAttempt]) -> Option<f32> {
    weighted_gpa(&latest_per_course(semester_attempts))
}

/// Fallback CGPA: `weighted_gpa` over the latest attempt of every course, all semesters.
pub fn cgpa(semesters: &[SemesterResult]) -> Option<f32> {
    let all: Vec<CourseAttempt> = semesters
        .iter()
        .flat_map(|s| s.attempts.iter().cloned())
        .collect();
    weighted_gpa(&latest_per_course(&all))
}

/// Credits of passed courses (latest attempt passed, credits > 0).
pub fn credits_earned(latest: &[CourseAttempt]) -> u32 {
    latest
        .iter()
        .filter(|a| is_pass(&a.grade))
        .map(|a| a.credits)
        .sum()
}

/// Parse portal "8.4521" / " 8.45 " into f32; rejects NaN and values outside 0..=10.
pub fn parse_gpa(raw: &str) -> Option<f32> {
    let v: f32 = raw.trim().parse().ok()?;
    valid_gpa(v)
}

/// `Some(v)` only for a finite value in 0..=10.
fn valid_gpa(v: f32) -> Option<f32> {
    (v.is_finite() && (0.0..=10.0).contains(&v)).then_some(v)
}

/// A published value as f32, if it is a usable GPA.
fn published(v: Option<f64>) -> Option<f32> {
    #[allow(clippy::cast_possible_truncation)]
    v.and_then(|x| valid_gpa(x as f32))
}

/// Group latest attempts by semester, attach portal SGPA, compute fallbacks.
///
/// `attempts` are all parsed rows (re-attempts included). Each course is listed under the
/// semester its counted attempt belongs to, with every sitting; the SGPA, credits and counts
/// use only the counted attempt. Semesters with a published SGPA but no rows are kept.
/// Rows whose semester is unknown (0) are left out of the list but still count in the CGPA.
pub fn semesters(attempts: &[CourseAttempt], gpa: &[SemesterResultView]) -> Vec<SemesterResult> {
    let latest = latest_per_course(attempts);
    let owner: BTreeMap<&str, u32> = latest
        .iter()
        .map(|a| (a.code.as_str(), a.semester))
        .collect();

    let mut numbers: Vec<u32> = latest
        .iter()
        .map(|a| a.semester)
        .chain(gpa.iter().map(|g| u32::from(g.semester_no)))
        .filter(|s| *s > 0)
        .collect();
    numbers.sort_unstable();
    numbers.dedup();

    numbers
        .into_iter()
        .map(|s| {
            let counted: Vec<CourseAttempt> =
                latest.iter().filter(|a| a.semester == s).cloned().collect();
            let all: Vec<CourseAttempt> = attempts
                .iter()
                .filter(|a| owner.get(a.code.as_str()) == Some(&s))
                .cloned()
                .map(|mut a| {
                    a.semester = s;
                    a
                })
                .collect();
            let portal_sgpa = gpa
                .iter()
                .find(|g| u32::from(g.semester_no) == s)
                .and_then(|g| published(g.sgpa));
            SemesterResult {
                semester: s,
                attempts: all,
                portal_sgpa,
                computed_sgpa: weighted_gpa(&counted),
                credits_registered: counted.iter().map(|a| a.credits).sum(),
                credits_earned: credits_earned(&counted),
            }
        })
        .collect()
}

/// The portal CGPA of the highest semester that publishes a usable one.
fn portal_cgpa(gpa: &[SemesterResultView]) -> Option<f32> {
    gpa.iter()
        .filter_map(|g| published(g.cgpa).map(|c| (g.semester_no, c)))
        .max_by_key(|(s, _)| *s)
        .map(|(_, c)| c)
}

/// Build the full snapshot: portal CGPA if parsable else computed; arrears; distribution.
pub fn snapshot(attempts: Vec<CourseAttempt>, gpa: &[SemesterResultView]) -> CgpaSnapshot {
    let attempts = dedupe(attempts);
    let latest = latest_per_course(&attempts);
    let (cgpa, cgpa_source) = match portal_cgpa(gpa) {
        Some(c) => (Some(c), Some(CgpaSource::Portal)),
        None => match weighted_gpa(&latest) {
            Some(c) => (Some(c), Some(CgpaSource::Computed)),
            None => (None, None),
        },
    };
    CgpaSnapshot {
        semesters: semesters(&attempts, gpa),
        cgpa,
        cgpa_source,
        credits_earned: credits_earned(&latest),
        courses_cleared: u32::try_from(latest.iter().filter(|a| is_pass(&a.grade)).count())
            .unwrap_or(u32::MAX),
        open_arrears: latest
            .iter()
            .filter(|a| is_arrear(&a.grade))
            .cloned()
            .collect(),
        unknown_grades: latest
            .iter()
            .filter(|a| matches!(a.grade, Grade::Other(_)))
            .cloned()
            .collect(),
        distribution: distribution(&latest),
    }
}

/// Display string, 2 decimals ("8.45"); the screen hero may show 4.
pub fn format_gpa(value: f32, decimals: usize) -> String {
    format!("{value:.decimals$}")
}

#[cfg(test)]
mod tests {
    use super::super::attempts::test_util::att;
    use super::*;

    fn close(a: Option<f32>, b: f32) {
        let a = a.expect("value");
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    fn result(sem: u8, sgpa: Option<f64>, cgpa: Option<f64>) -> SemesterResultView {
        SemesterResultView {
            semester_no: sem,
            sgpa,
            cgpa,
        }
    }

    #[test]
    fn weighted_gpa_is_credit_weighted() {
        // (4*10 + 3*8 + 2*6) / 9 = 76 / 9
        let rows = [
            att("A1", 1, "NOV 2023", 4, "S"),
            att("A2", 1, "NOV 2023", 3, "A"),
            att("A3", 1, "NOV 2023", 2, "C"),
        ];
        close(weighted_gpa(&rows), 76.0 / 9.0);
    }

    #[test]
    fn failed_and_absent_count_as_zero_points() {
        let rows = [
            att("A1", 1, "NOV 2023", 4, "S"),
            att("A2", 1, "NOV 2023", 4, "F"),
            att("A3", 1, "NOV 2023", 2, "Ab"),
        ];
        close(weighted_gpa(&rows), 40.0 / 10.0);
    }

    #[test]
    fn zero_credit_and_unknown_grades_are_skipped() {
        let rows = [
            att("A1", 1, "NOV 2023", 4, "A"),
            att("A2", 1, "NOV 2023", 0, "F"),
            att("A3", 1, "NOV 2023", 3, "W"),
        ];
        close(weighted_gpa(&rows), 8.0);
    }

    #[test]
    fn weighted_gpa_none_without_credits() {
        assert_eq!(weighted_gpa(&[]), None);
        assert_eq!(weighted_gpa(&[att("A1", 1, "", 0, "A")]), None);
        assert_eq!(weighted_gpa(&[att("A1", 1, "", 3, "W")]), None);
    }

    #[test]
    fn sgpa_resolves_reattempts_first() {
        let rows = [
            att("A1", 1, "NOV 2022", 4, "F"),
            att("A1", 1, "MAY 2023", 4, "B"),
            att("A2", 1, "NOV 2022", 4, "A"),
        ];
        close(sgpa(&rows), 7.5);
    }

    #[test]
    fn credits_earned_counts_passes_only() {
        let latest = [
            att("A1", 1, "", 4, "D"),
            att("A2", 1, "", 3, "F"),
            att("A3", 1, "", 2, "Ab"),
            att("A4", 1, "", 3, "S"),
            att("A5", 1, "", 3, "W"),
            att("A6", 1, "", 0, "A"),
        ];
        assert_eq!(credits_earned(&latest), 7);
    }

    #[test]
    fn parse_gpa_cases() {
        close(parse_gpa("8.4521"), 8.4521);
        close(parse_gpa(" 8.45 "), 8.45);
        close(parse_gpa("0"), 0.0);
        close(parse_gpa("10"), 10.0);
        assert_eq!(parse_gpa("10.01"), None);
        assert_eq!(parse_gpa("-0.1"), None);
        assert_eq!(parse_gpa("NaN"), None);
        assert_eq!(parse_gpa("inf"), None);
        assert_eq!(parse_gpa("abc"), None);
        assert_eq!(parse_gpa(""), None);
    }

    #[test]
    fn format_gpa_rounds_for_display_only() {
        assert_eq!(format_gpa(8.456, 2), "8.46");
        assert_eq!(format_gpa(8.45215, 4), "8.4522");
        assert_eq!(format_gpa(8.0, 2), "8.00");
        assert_eq!(format_gpa(8.0, 0), "8");
    }

    fn two_semesters() -> Vec<CourseAttempt> {
        vec![
            att("A1", 1, "NOV 2022", 4, "S"),
            att("A2", 1, "NOV 2022", 4, "F"),
            att("B1", 2, "MAY 2023", 3, "A"),
            att("A2", 1, "MAY 2023", 4, "C"), // arrear of sem 1 cleared in sem 2's session
        ]
    }

    #[test]
    fn semesters_group_by_counted_semester_and_keep_all_sittings() {
        let sems = semesters(&two_semesters(), &[]);
        assert_eq!(sems.len(), 2);
        assert_eq!(sems[0].semester, 1);
        assert_eq!(sems[0].attempts.len(), 3, "A1 + both sittings of A2");
        // (4*10 + 4*6) / 8 = 8
        close(sems[0].computed_sgpa, 8.0);
        assert_eq!(sems[0].credits_registered, 8);
        assert_eq!(sems[0].credits_earned, 8);
        assert_eq!(sems[1].attempts.len(), 1);
        close(sems[1].computed_sgpa, 8.0);
    }

    #[test]
    fn semesters_attach_portal_sgpa() {
        let sems = semesters(
            &two_semesters(),
            &[result(1, Some(8.25), None), result(2, None, None)],
        );
        close(sems[0].sgpa(), 8.25);
        close(sems[0].computed_sgpa, 8.0);
        close(sems[1].sgpa(), 8.0);
    }

    #[test]
    fn invalid_portal_sgpa_is_ignored() {
        let sems = semesters(&two_semesters(), &[result(1, Some(11.0), None)]);
        assert_eq!(sems[0].portal_sgpa, None);
        close(sems[0].sgpa(), 8.0);
    }

    #[test]
    fn semester_known_only_to_the_portal_is_kept() {
        let sems = semesters(&[], &[result(3, Some(7.5), Some(7.9))]);
        assert_eq!(sems.len(), 1);
        assert_eq!(sems[0].semester, 3);
        assert!(sems[0].attempts.is_empty());
        close(sems[0].sgpa(), 7.5);
    }

    #[test]
    fn unknown_semester_rows_stay_out_of_the_list() {
        let rows = [att("A1", 0, "NOV 2022", 4, "A")];
        assert!(semesters(&rows, &[]).is_empty());
        close(snapshot(rows.to_vec(), &[]).cgpa, 8.0);
    }

    #[test]
    fn computed_cgpa_equals_credit_weighted_mean_of_sgpas() {
        let sems = semesters(&two_semesters(), &[]);
        close(cgpa(&sems), 8.0);
        let mixed = vec![
            att("A1", 1, "NOV 2022", 4, "S"),
            att("B1", 2, "MAY 2023", 2, "D"),
        ];
        let sems = semesters(&mixed, &[]);
        let weighted: f32 = sems
            .iter()
            .map(|s| s.computed_sgpa.unwrap_or(0.0) * s.credits_registered as f32)
            .sum::<f32>()
            / sems.iter().map(|s| s.credits_registered).sum::<u32>() as f32;
        close(cgpa(&sems), weighted);
    }

    #[test]
    fn cgpa_does_not_double_count_reattempts() {
        // Naive "all rows" would give (40 + 0 + 24) / 12; the cleared arrear replaces its F.
        let sems = semesters(&two_semesters(), &[]);
        close(cgpa(&sems), (40.0 + 24.0 + 24.0) / 11.0);
    }

    #[test]
    fn snapshot_prefers_portal_cgpa() {
        let s = snapshot(
            two_semesters(),
            &[
                result(1, Some(8.0), Some(8.1)),
                result(2, Some(8.0), Some(8.4521)),
            ],
        );
        close(s.cgpa, 8.4521);
        assert_eq!(s.cgpa_source, Some(CgpaSource::Portal));
    }

    #[test]
    fn snapshot_falls_back_to_computed_cgpa() {
        let s = snapshot(two_semesters(), &[result(2, Some(8.0), None)]);
        close(s.cgpa, (40.0 + 24.0 + 24.0) / 11.0);
        assert_eq!(s.cgpa_source, Some(CgpaSource::Computed));
        let s = snapshot(two_semesters(), &[result(2, Some(8.0), Some(12.0))]);
        assert_eq!(s.cgpa_source, Some(CgpaSource::Computed));
    }

    #[test]
    fn snapshot_without_any_data() {
        let s = snapshot(Vec::new(), &[]);
        assert_eq!(s.cgpa, None);
        assert_eq!(s.cgpa_source, None);
        assert!(s.semesters.is_empty());
        assert_eq!(s.credits_earned, 0);
        assert_eq!(s.courses_cleared, 0);
        assert_eq!(s.distribution.max_count, 1);
    }

    #[test]
    fn snapshot_lists_arrears_and_unknown_grades() {
        let s = snapshot(
            vec![
                att("A1", 1, "NOV 2022", 4, "F"),
                att("A2", 1, "NOV 2022", 3, "Ab"),
                att("A3", 1, "NOV 2022", 3, "W"),
                att("A4", 1, "NOV 2022", 3, "A"),
                att("A5", 1, "NOV 2022", 2, "F"),
                att("A5", 1, "MAY 2023", 2, "B"),
            ],
            &[],
        );
        let codes: Vec<_> = s.open_arrears.iter().map(|a| a.code.as_str()).collect();
        assert_eq!(codes, ["A1", "A2"]);
        assert_eq!(s.unknown_grades.len(), 1);
        assert_eq!(s.unknown_grades[0].code, "A3");
        assert_eq!(s.courses_cleared, 2);
        assert_eq!(s.credits_earned, 5);
        // W is not bucketed anywhere.
        let total: u32 = s.distribution.buckets.iter().map(|b| b.total).sum();
        assert_eq!(total, 4);
    }

    #[test]
    fn snapshot_removes_duplicate_rows() {
        let s = snapshot(
            vec![
                att("A1", 1, "NOV 2022", 4, "A"),
                att("A1", 1, "NOV 2022", 4, "A"),
            ],
            &[],
        );
        assert_eq!(s.semesters[0].attempts.len(), 1);
        assert_eq!(s.credits_earned, 4);
    }
}
