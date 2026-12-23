//! Normalise portal grade rows into attempts and resolve re-attempts.

use sastrakit::GradeView;

use super::grade::{parse_grade, points};
use crate::features::cgpa::model::{CourseAttempt, ExamMonth, Grade};
use crate::features::timetable::logic::title_case;

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// Parse "NOV 2023" / "Nov-2023" / "11/2023" into an exam month; None if unrecognised.
/// A combined session such as "NOV/DEC 2023" takes its first month.
pub fn parse_exam_month(raw: &str) -> Option<ExamMonth> {
    let mut year: Option<u16> = None;
    let mut month: Option<u8> = None;
    for token in raw
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
    {
        if token.chars().all(|c| c.is_ascii_digit()) {
            match token.len() {
                4 => {
                    let y: u16 = token.parse().ok()?;
                    if !(1900..=2200).contains(&y) {
                        return None;
                    }
                    year = Some(y);
                }
                1 | 2 => {
                    let m: u8 = token.parse().ok()?;
                    if !(1..=12).contains(&m) {
                        return None;
                    }
                    month.get_or_insert(m);
                }
                _ => return None,
            }
        } else if token.chars().all(char::is_alphabetic) {
            let lower = token.to_lowercase();
            let prefix = lower.get(..3)?;
            let index = MONTHS.iter().position(|m| *m == prefix)?;
            month.get_or_insert(u8::try_from(index + 1).ok()?);
        } else {
            return None;
        }
    }
    Some(ExamMonth {
        year: year?,
        month: month?,
    })
}

/// "May 2026" for display; "?" for a month outside 1..=12.
pub fn format_exam_month(m: ExamMonth) -> String {
    const NAMES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let name = usize::from(m.month)
        .checked_sub(1)
        .and_then(|i| NAMES.get(i))
        .copied()
        .unwrap_or("?");
    format!("{name} {}", m.year)
}

/// Uppercase, strip whitespace/punctuation so "cse 301" and "CSE301" match.
pub fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

/// Convert one portal row; cia is kept only if numeric.
pub fn from_record(r: &GradeView) -> CourseAttempt {
    let code = normalize_code(&r.course_code);
    let name = r
        .course_title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map_or_else(|| code.clone(), title_case);
    CourseAttempt {
        name,
        semester: r.semester_no.map_or(0, u32::from),
        exam: parse_exam_month(&r.exam_session),
        credits: r.credits.unwrap_or(0),
        grade: parse_grade(&r.grade),
        cia: r
            .cia_marks
            .filter(|m| m.is_finite() && *m >= 0.0)
            .and_then(|m| u32::try_from(m.round() as i64).ok()),
        code,
    }
}

/// Drop exact duplicate rows (same code, exam month, grade) the portal sometimes repeats.
pub fn dedupe(attempts: Vec<CourseAttempt>) -> Vec<CourseAttempt> {
    let mut seen: Vec<(String, Option<ExamMonth>, Grade)> = Vec::new();
    let mut out = Vec::with_capacity(attempts.len());
    for a in attempts {
        let key = (a.code.clone(), a.exam, a.grade.clone());
        if !seen.contains(&key) {
            seen.push(key);
            out.push(a);
        }
    }
    out
}

/// Ranking used to break ties: more points is better; unknown grades rank below F.
fn rank(grade: &Grade) -> i32 {
    points(grade).map_or(-1, i32::from)
}

/// The attempt that counts per course code: latest exam month; ties -> best grade.
/// A cleared arrear therefore replaces its F/Ab attempt.
///
/// If any attempt of a course has an unparsable month, row order decides for that course
/// (later rows are newer). The counted attempt takes the lowest known semester among the
/// course's attempts, so a re-attempt sat in a later session still belongs to its
/// original semester. Output follows the first appearance of each course.
pub fn latest_per_course(attempts: &[CourseAttempt]) -> Vec<CourseAttempt> {
    let mut codes: Vec<&str> = Vec::new();
    for a in attempts {
        if !codes.contains(&a.code.as_str()) {
            codes.push(&a.code);
        }
    }
    codes
        .into_iter()
        .filter_map(|code| {
            let group: Vec<&CourseAttempt> = attempts.iter().filter(|a| a.code == code).collect();
            let by_month = group.iter().all(|a| a.exam.is_some());
            let mut best = *group.first()?;
            for &cand in &group[1..] {
                let newer = if by_month {
                    match cand.exam.cmp(&best.exam) {
                        std::cmp::Ordering::Greater => true,
                        std::cmp::Ordering::Less => false,
                        std::cmp::Ordering::Equal => rank(&cand.grade) >= rank(&best.grade),
                    }
                } else {
                    true
                };
                if newer {
                    best = cand;
                }
            }
            let mut chosen = best.clone();
            if let Some(first) = group.iter().map(|a| a.semester).filter(|s| *s > 0).min() {
                chosen.semester = first;
            }
            Some(chosen)
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod test_util {
    use super::*;

    /// Test attempt: code, semester, exam ("NOV 2023" or ""), credits, grade text.
    pub fn att(code: &str, semester: u32, exam: &str, credits: u32, grade: &str) -> CourseAttempt {
        CourseAttempt {
            code: normalize_code(code),
            name: code.to_owned(),
            semester,
            exam: parse_exam_month(exam),
            credits,
            grade: parse_grade(grade),
            cia: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_util::att;
    use super::*;

    fn em(year: u16, month: u8) -> Option<ExamMonth> {
        Some(ExamMonth { year, month })
    }

    #[test]
    fn exam_month_formats() {
        assert_eq!(parse_exam_month("NOV 2023"), em(2023, 11));
        assert_eq!(parse_exam_month("Nov-2023"), em(2023, 11));
        assert_eq!(parse_exam_month("11/2023"), em(2023, 11));
        assert_eq!(parse_exam_month("  may 2026 "), em(2026, 5));
        assert_eq!(parse_exam_month("November 2023"), em(2023, 11));
        assert_eq!(parse_exam_month("2023-04"), em(2023, 4));
        assert_eq!(parse_exam_month("NOV/DEC 2023"), em(2023, 11));
    }

    #[test]
    fn exam_month_rejects_garbage() {
        assert_eq!(parse_exam_month(""), None);
        assert_eq!(parse_exam_month("2023"), None);
        assert_eq!(parse_exam_month("NOV"), None);
        assert_eq!(parse_exam_month("13/2023"), None);
        assert_eq!(parse_exam_month("XYZ 2023"), None);
        assert_eq!(parse_exam_month("00/2023"), None);
        assert_eq!(parse_exam_month("NOV 99999"), None);
    }

    #[test]
    fn exam_months_order_chronologically() {
        assert!(parse_exam_month("MAY 2024") > parse_exam_month("NOV 2023"));
        assert!(parse_exam_month("JAN 2024") > parse_exam_month("DEC 2023"));
    }

    #[test]
    fn exam_month_display() {
        assert_eq!(
            format_exam_month(ExamMonth {
                year: 2026,
                month: 5
            }),
            "May 2026"
        );
        assert_eq!(
            format_exam_month(ExamMonth {
                year: 2025,
                month: 11
            }),
            "Nov 2025"
        );
        assert_eq!(
            format_exam_month(ExamMonth {
                year: 2025,
                month: 13
            }),
            "? 2025"
        );
        assert_eq!(
            format_exam_month(ExamMonth {
                year: 2025,
                month: 0
            }),
            "? 2025"
        );
    }

    #[test]
    fn code_normalisation() {
        assert_eq!(normalize_code("cse 301"), "CSE301");
        assert_eq!(normalize_code(" CSE-301 "), "CSE301");
        assert_eq!(normalize_code("cse301"), "CSE301");
        assert_eq!(normalize_code(""), "");
    }

    fn view(code: &str, grade: &str) -> GradeView {
        GradeView {
            semester_no: Some(3),
            course_code: code.into(),
            base_code: code.into(),
            course_title: Some(" Data Structures ".into()),
            credits: Some(4),
            category: None,
            exam_session: "NOV 2023".into(),
            grade: grade.into(),
            cia_marks: Some(38.0),
            points: None,
            counts_in_gpa: true,
        }
    }

    #[test]
    fn from_record_maps_fields() {
        let a = from_record(&view("cse 301", " a+ "));
        assert_eq!(a.code, "CSE301");
        assert_eq!(a.name, "Data Structures");
        assert_eq!(a.semester, 3);
        assert_eq!(a.exam, em(2023, 11));
        assert_eq!(a.credits, 4);
        assert_eq!(a.grade, Grade::APlus);
        assert_eq!(a.cia, Some(38));
    }

    #[test]
    fn from_record_handles_missing_values() {
        let mut v = view("CSE301", "B");
        v.semester_no = None;
        v.credits = None;
        v.course_title = None;
        v.cia_marks = None;
        v.exam_session = "??".into();
        let a = from_record(&v);
        assert_eq!(a.semester, 0);
        assert_eq!(a.credits, 0);
        assert_eq!(a.name, "CSE301");
        assert_eq!(a.cia, None);
        assert_eq!(a.exam, None);
        v.cia_marks = Some(f64::NAN);
        assert_eq!(from_record(&v).cia, None);
        v.cia_marks = Some(-3.0);
        assert_eq!(from_record(&v).cia, None);
    }

    #[test]
    fn dedupe_removes_exact_repeats_only() {
        let rows = vec![
            att("CSE301", 3, "NOV 2023", 4, "A"),
            att("cse 301", 3, "NOV 2023", 4, "A"),
            att("CSE301", 3, "MAY 2024", 4, "A"),
            att("CSE301", 3, "NOV 2023", 4, "F"),
        ];
        let out = dedupe(rows);
        assert_eq!(out.len(), 3);
    }

    #[test]
    fn latest_attempt_wins() {
        let rows = vec![
            att("CSE301", 3, "NOV 2023", 4, "F"),
            att("CSE301", 3, "MAY 2024", 4, "B"),
        ];
        let out = latest_per_course(&rows);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].grade, Grade::B);
    }

    #[test]
    fn latest_is_independent_of_row_order_when_months_parse() {
        let rows = vec![
            att("CSE301", 3, "MAY 2024", 4, "B"),
            att("CSE301", 3, "NOV 2023", 4, "F"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::B);
    }

    #[test]
    fn a_cleared_arrear_replaces_absent_too() {
        let rows = vec![
            att("MAT101", 1, "NOV 2022", 4, "Ab"),
            att("MAT101", 1, "MAY 2023", 4, "D"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::D);
    }

    #[test]
    fn a_later_failure_replaces_an_earlier_pass() {
        // The newest sitting counts, even if it is worse.
        let rows = vec![
            att("X1", 1, "NOV 2022", 3, "A"),
            att("X1", 1, "MAY 2023", 3, "F"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::F);
    }

    #[test]
    fn same_month_tie_takes_the_best_grade() {
        let rows = vec![
            att("CSE301", 3, "NOV 2023", 4, "B"),
            att("CSE301", 3, "NOV 2023", 4, "A"),
            att("CSE301", 3, "NOV 2023", 4, "C"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::A);
    }

    #[test]
    fn tie_prefers_known_grade_over_other() {
        let rows = vec![
            att("CSE301", 3, "NOV 2023", 4, "W"),
            att("CSE301", 3, "NOV 2023", 4, "F"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::F);
    }

    #[test]
    fn unparsable_month_falls_back_to_row_order() {
        let rows = vec![
            att("CSE301", 3, "", 4, "F"),
            att("CSE301", 3, "MAY 2024", 4, "B"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::B);
        let rows = vec![
            att("CSE301", 3, "MAY 2024", 4, "B"),
            att("CSE301", 3, "", 4, "F"),
        ];
        assert_eq!(latest_per_course(&rows)[0].grade, Grade::F);
    }

    #[test]
    fn codes_are_matched_after_normalisation() {
        let rows = vec![
            att("cse 301", 3, "NOV 2023", 4, "F"),
            att("CSE301", 3, "MAY 2024", 4, "A"),
        ];
        assert_eq!(latest_per_course(&rows).len(), 1);
    }

    #[test]
    fn counted_attempt_keeps_the_original_semester() {
        let rows = vec![
            att("CSE301", 3, "NOV 2023", 4, "F"),
            att("CSE301", 5, "NOV 2024", 4, "B"),
        ];
        let out = latest_per_course(&rows);
        assert_eq!(out[0].semester, 3);
        assert_eq!(out[0].grade, Grade::B);
    }

    #[test]
    fn courses_keep_first_appearance_order() {
        let rows = vec![
            att("B1", 1, "NOV 2022", 3, "A"),
            att("A1", 1, "NOV 2022", 3, "A"),
            att("B1", 1, "MAY 2023", 3, "S"),
        ];
        let codes: Vec<_> = latest_per_course(&rows)
            .into_iter()
            .map(|a| a.code)
            .collect();
        assert_eq!(codes, ["B1", "A1"]);
    }

    #[test]
    fn empty_input() {
        assert!(latest_per_course(&[]).is_empty());
        assert!(dedupe(Vec::new()).is_empty());
    }
}
