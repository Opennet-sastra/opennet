//! Bottom `Sheet` with one semester's courses: code, name, credits, grade,
//! re-attempt marker, CIA mark; the SGPA, credits and credit points lead.

use dioxus::prelude::*;

use super::{plural, GradeText};
use crate::features::cgpa::logic::attempts::{format_exam_month, latest_per_course};
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::logic::grade::points;
use crate::features::cgpa::model::{CourseAttempt, SemesterResult};
use crate::ui::primitives::{Card, Grid, ListRow, Sheet, Stack, StatTile, Text, TextVariant};
use crate::ui::theme::{Space, Tone};

/// How a listed sitting relates to the counted one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Single,         // the only sitting
    ReAttempt,      // the counted sitting of a course with earlier sittings
    EarlierAttempt, // replaced by a later sitting (not in the GPA)
}

/// One row of the sheet.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SheetRow {
    pub attempt: CourseAttempt,
    pub mark: Mark,
}

/// Counted sitting of each course first, followed by the earlier sittings it replaced.
pub(super) fn sheet_rows(s: &SemesterResult) -> Vec<SheetRow> {
    let mut rows = Vec::new();
    for counted in latest_per_course(&s.attempts) {
        let mut earlier: Vec<&CourseAttempt> = s
            .attempts
            .iter()
            .filter(|a| {
                a.code == counted.code && !(a.exam == counted.exam && a.grade == counted.grade)
            })
            .collect();
        earlier.sort_by_key(|a| a.exam);
        let mark = if earlier.is_empty() {
            Mark::Single
        } else {
            Mark::ReAttempt
        };
        rows.push(SheetRow {
            attempt: counted,
            mark,
        });
        rows.extend(earlier.into_iter().map(|a| SheetRow {
            attempt: a.clone(),
            mark: Mark::EarlierAttempt,
        }));
    }
    rows
}

/// Sum of credits x points over the counted sittings.
pub(super) fn credit_points(s: &SemesterResult) -> u32 {
    latest_per_course(&s.attempts)
        .iter()
        .filter(|a| a.credits > 0)
        .filter_map(|a| points(&a.grade).map(|p| a.credits * u32::from(p)))
        .sum()
}

fn row_subtitle(r: &SheetRow) -> String {
    let a = &r.attempt;
    let mut parts = vec![a.code.clone(), plural(a.credits, "credit")];
    if let Some(cia) = a.cia {
        parts.push(format!("CIA {cia}"));
    }
    if let Some(exam) = a.exam {
        parts.push(format_exam_month(exam));
    }
    match r.mark {
        Mark::Single => {}
        Mark::ReAttempt => parts.push("re-attempt".to_owned()),
        Mark::EarlierAttempt => parts.push("earlier attempt".to_owned()),
    }
    parts.join(" · ")
}

#[component]
pub fn SemesterSheet(semester: Option<SemesterResult>, on_close: EventHandler<()>) -> Element {
    let Some(s) = semester else {
        return rsx! {
            Sheet { open: false, on_close, "" }
        };
    };
    let rows = sheet_rows(&s);
    let sgpa = s
        .sgpa()
        .map_or_else(|| "–".to_owned(), |v| format_gpa(v, 2));
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Semester {s.semester}",
            if rows.is_empty() {
                Text { variant: TextVariant::Caption, "No course results published for this semester." }
            } else {
                Stack { gap: Space::Md,
                    Grid { columns: 3, min_col_em: 5.0,
                        StatTile { value: sgpa, label: "SGPA", tone: Tone::Primary }
                        StatTile { value: s.credits_registered.to_string(), label: "Credits" }
                        StatTile { value: credit_points(&s).to_string(), label: "Credit points" }
                    }
                    Card { padded: false,
                        for (i , r) in rows.into_iter().enumerate() {
                            ListRow {
                                key: "{i}",
                                title: r.attempt.name.clone(),
                                subtitle: row_subtitle(&r),
                                disabled: r.mark == Mark::EarlierAttempt,
                                trailing: rsx! {
                                    GradeText {
                                        grade: r.attempt.grade.clone(),
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::logic::attempts::test_util::att;
    use crate::features::cgpa::logic::gpa::semesters;
    use crate::features::cgpa::model::Grade;

    fn sem(rows: &[CourseAttempt]) -> SemesterResult {
        semesters(rows, &[]).remove(0)
    }

    #[test]
    fn single_sittings_are_unmarked() {
        let rows = sheet_rows(&sem(&[att("A1", 1, "NOV 2022", 4, "A")]));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].mark, Mark::Single);
    }

    #[test]
    fn earlier_sittings_stay_visible_after_the_counted_one() {
        let s = sem(&[
            att("A1", 1, "NOV 2022", 4, "F"),
            att("B1", 1, "NOV 2022", 3, "S"),
            att("A1", 1, "MAY 2023", 4, "C"),
        ]);
        let rows = sheet_rows(&s);
        let shape: Vec<_> = rows
            .iter()
            .map(|r| (r.attempt.code.as_str(), r.attempt.grade.clone(), r.mark))
            .collect();
        assert_eq!(
            shape,
            vec![
                ("A1", Grade::C, Mark::ReAttempt),
                ("A1", Grade::F, Mark::EarlierAttempt),
                ("B1", Grade::S, Mark::Single),
            ]
        );
    }

    #[test]
    fn credit_points_use_counted_sittings_only() {
        let s = sem(&[
            att("A1", 1, "NOV 2022", 4, "F"),
            att("A1", 1, "MAY 2023", 4, "C"),
            att("B1", 1, "NOV 2022", 3, "S"),
            att("N1", 1, "NOV 2022", 0, "A"),
        ]);
        assert_eq!(credit_points(&s), 4 * 6 + 3 * 10);
    }

    #[test]
    fn subtitle_lists_code_credits_cia_and_marker() {
        let mut a = att("A1", 1, "NOV 2022", 4, "A");
        a.cia = Some(38);
        let r = SheetRow {
            attempt: a,
            mark: Mark::ReAttempt,
        };
        assert_eq!(
            row_subtitle(&r),
            "A1 · 4 credits · CIA 38 · Nov 2022 · re-attempt"
        );
    }
}
