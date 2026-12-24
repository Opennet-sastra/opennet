//! Vertical list of semesters (SGPA, credits, grade counts); tap opens `SemesterSheet`.

use dioxus::prelude::*;

use super::{grade_text_tone, plural};
use crate::features::cgpa::logic::attempts::format_exam_month;
use crate::features::cgpa::logic::attempts::latest_per_course;
use crate::features::cgpa::logic::distribution::semester_grades;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::logic::grade::label;
use crate::features::cgpa::model::SemesterResult;
use crate::ui::primitives::{Card, ListRow, Text, TextVariant};
use crate::ui::theme::Tone;

/// "May 2026 · 24 credits": the latest exam session of the semester and its counted credits.
pub(super) fn subtitle(s: &SemesterResult) -> String {
    let session = s
        .attempts
        .iter()
        .filter_map(|a| a.exam)
        .max()
        .map(format_exam_month);
    let credits = plural(s.credits_registered, "credit");
    match session {
        Some(session) => format!("{session} · {credits}"),
        None => credits,
    }
}

#[component]
pub fn SemesterTimeline(semesters: Vec<SemesterResult>, on_open: EventHandler<u32>) -> Element {
    if semesters.is_empty() {
        return rsx! {};
    }
    // Newest semester first.
    let rows: Vec<&SemesterResult> = semesters.iter().rev().collect();
    rsx! {
        Card { padded: false,
            for s in rows {
                {
                    let number = s.semester;
                    let grades: Vec<(String, Tone)> = semester_grades(&latest_per_course(&s.attempts))
                        .into_iter()
                        .map(|(g, n)| (format!("{n} × {}", label(&g)), grade_text_tone(&g)))
                        .collect();
                    let sgpa = s.sgpa().map_or_else(|| "–".to_owned(), |v| format_gpa(v, 2));
                    rsx! {
                        ListRow {
                            key: "{number}",
                            title: "Semester {number}",
                            subtitle: subtitle(s),
                            initial: "S{number}",
                            chevron: true,
                            trailing: rsx! {
                                Text { variant: TextVariant::Heading, "{sgpa}" }
                            },
                            below: rsx! {
                                for (text , tone) in grades {
                                    Text { key: "{text}", variant: TextVariant::Caption, tone,
                                        if tone == Tone::Danger {
                                            strong { "{text}" }
                                        } else {
                                            "{text}"
                                        }
                                    }
                                }
                            },
                            onclick: move |_| on_open.call(number),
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

    #[test]
    fn subtitle_has_session_and_credits() {
        let sems = semesters(
            &[
                att("A1", 4, "NOV 2025", 3, "A"),
                att("A2", 4, "MAY 2026", 4, "B"),
            ],
            &[],
        );
        assert_eq!(subtitle(&sems[0]), "May 2026 · 7 credits");
    }

    #[test]
    fn subtitle_without_a_parsable_session() {
        let sems = semesters(&[att("A1", 1, "", 1, "A")], &[]);
        assert_eq!(subtitle(&sems[0]), "1 credit");
    }
}
