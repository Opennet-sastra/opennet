//! Compact card above the table: "Today: 2 exams" or "Next: MA101 · Mon 08 Dec
//! · in 8 days". Tapping scrolls the table to that row. Hidden when `ExamHint::None`.

use dioxus::prelude::*;

use crate::features::exam_schedule::logic;
use crate::features::exam_schedule::model::{Exam, ExamHint};
use crate::features::exam_schedule::state::use_exam_schedule;
use crate::ui::{Card, CardVariant, Text, TextVariant};

use super::table::ScrollTarget;

/// Card copy and the row it points at.
fn summary(hint: &ExamHint) -> Option<(String, Exam)> {
    match hint {
        ExamHint::None => None,
        ExamHint::Today(exams) => {
            let first = exams.first()?.clone();
            let text = if let [only] = exams.as_slice() {
                format!(
                    "Today: {} \u{b7} {}",
                    only.key.course_code, only.course_name
                )
            } else {
                format!("Today: {} exams", exams.len())
            };
            Some((text, first))
        }
        ExamHint::Next { exam, days_left } => {
            let when = exam
                .date
                .map(|d| format!(" \u{b7} {}", logic::date_label(d)))
                .unwrap_or_default();
            Some((
                format!(
                    "Next: {}{when} \u{b7} {}",
                    exam.key.course_code,
                    logic::countdown_label(Some(*days_left))
                ),
                exam.clone(),
            ))
        }
    }
}

/// Summary of `ExamHint`.
#[component]
pub fn NextExamCard() -> Element {
    let (_, derived) = use_exam_schedule();
    let scroll = try_use_context::<ScrollTarget>();
    let hint = (derived.hint)();
    let Some((text, exam)) = summary(&hint) else {
        return rsx! {};
    };
    let key = logic::row_key(&exam);
    rsx! {
        Card {
            variant: CardVariant::Tinted,
            onclick: move |_| {
                if let Some(target) = scroll {
                    let mut signal = target.0;
                    signal.set(Some(key.clone()));
                }
            },
            Text { variant: TextVariant::Heading, "{text}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::exam_schedule::model::{ExamKey, ExamKind, ExamTime, Session};

    fn exam(code: &str) -> Exam {
        Exam {
            key: ExamKey {
                course_code: code.into(),
                kind: ExamKind::EndSem,
            },
            course_name: "Name".into(),
            date: Some(crate::features::exam_schedule::model::LocalDate {
                year: 2026,
                month: 12,
                day: 8,
            }),
            weekday: None,
            time: ExamTime {
                start: None,
                end: None,
                session: Session::Unknown,
                raw: String::new(),
            },
            venue: None,
            seat: None,
            portal_status: String::new(),
        }
    }

    #[test]
    fn copy() {
        assert!(summary(&ExamHint::None).is_none());
        let (t, _) = summary(&ExamHint::Next {
            exam: exam("MA101"),
            days_left: 8,
        })
        .unwrap();
        assert_eq!(t, "Next: MA101 \u{b7} Tue 08 Dec \u{b7} in 8 days");
        let (t, _) = summary(&ExamHint::Today(vec![exam("A"), exam("B")])).unwrap();
        assert_eq!(t, "Today: 2 exams");
    }
}
