//! Running-semester SGPA calculator: a result card (SGPA + projected CGPA)
//! that stays in view above the rows, "add course" and reset, or a hint naming the rows missing credits/grades.

use dioxus::prelude::*;

use super::calculator_row::{CalculatorRow, CSS};
use crate::features::cgpa::logic::calculator::evaluate;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::model::{CalcOutcome, CalcRow, RowSource};
use crate::features::cgpa::state::{history, CgpaState};
use crate::ui::primitives::{
    Align, Axis, Button, ButtonVariant, Card, CardVariant, EmptyState, Grid, IconName, Section,
    Stack, StatTile, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};
use crate::ui::Banner;

/// Display name of a row for hints.
fn row_name(rows: &[CalcRow], id: u64) -> String {
    rows.iter()
        .find(|r| r.id == id)
        .map(|r| {
            if !r.name.trim().is_empty() {
                r.name.clone()
            } else {
                r.code.clone().unwrap_or_else(|| "Course".to_owned())
            }
        })
        .unwrap_or_default()
}

/// What to tell the user when the calculator cannot produce a result yet.
pub(super) fn hint(outcome: &CalcOutcome, rows: &[CalcRow]) -> Option<String> {
    let names = |ids: &[u64]| {
        ids.iter()
            .map(|id| row_name(rows, *id))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match outcome {
        CalcOutcome::Ready { .. } => None,
        CalcOutcome::MissingCredits { row_ids } => {
            Some(format!("Enter credits for: {}.", names(row_ids)))
        }
        CalcOutcome::MissingGrades { row_ids } if row_ids.is_empty() => {
            Some("Include a course with credits to see your SGPA.".to_owned())
        }
        CalcOutcome::MissingGrades { row_ids } => {
            Some(format!("Pick an expected grade for: {}.", names(row_ids)))
        }
    }
}

/// Id for a new manual row.
pub(super) fn next_id(rows: &[CalcRow]) -> u64 {
    rows.iter().map(|r| r.id).max().map_or(1, |m| m + 1)
}

/// A blank manual row.
pub(super) fn blank_row(id: u64) -> CalcRow {
    CalcRow {
        id,
        code: None,
        name: String::new(),
        credits: None,
        credits_editable: true,
        grade: None,
        included: true,
        source: RowSource::Manual,
        internal_out_of_50: None,
    }
}

#[component]
pub fn SgpaCalculator(state: CgpaState) -> Element {
    let mut rows = state.rows;
    let (cgpa_now, credits_now) = history(&state.snapshot.read());
    let current = rows.read().clone();
    let outcome = evaluate(&current, (credits_now > 0).then_some(cgpa_now), credits_now);
    let message = hint(&outcome, &current);

    rsx! {
        style { "{CSS}" }
        Section { title: "SGPA calculator", caption: "Pick the grade you expect in each course.",
            Stack { gap: Space::Md,
                // Stays in view while grades are picked further down.
                if let CalcOutcome::Ready { sgpa, credits, projected_cgpa } = outcome {
                    div { style: "position:sticky;top:0;z-index:1",
                        Card { variant: CardVariant::Tinted,
                            Stack { gap: Space::Xs,
                                Grid { columns: 2, min_col_em: 5.0,
                                    StatTile { value: format_gpa(sgpa, 2), label: "Expected SGPA", tone: Tone::Primary }
                                    StatTile { value: format_gpa(projected_cgpa, 2), label: if credits_now > 0 { "Projected CGPA" } else { "CGPA" } }
                                }
                                Text { variant: TextVariant::Caption, "Over {credits} credits" }
                            }
                        }
                    }
                } else if let Some(m) = message.filter(|_| !current.is_empty()) {
                    Banner { tone: Tone::Info, message: m }
                }
                if current.is_empty() {
                    EmptyState {
                        icon: IconName::Book,
                        title: "No courses yet",
                        message: "Add the courses of the semester you want to calculate.",
                    }
                }
                for row in current.clone() {
                    Card { key: "{row.id}",
                        CalculatorRow {
                            row: row.clone(),
                            on_change: move |new: CalcRow| {
                                rows.with_mut(|v| {
                                    if let Some(r) = v.iter_mut().find(|r| r.id == new.id) {
                                        *r = new;
                                    }
                                });
                            },
                            on_remove: move |id: u64| rows.with_mut(|v| v.retain(|r| r.id != id)),
                        }
                    }
                }
                Stack { axis: Axis::Horizontal, gap: Space::Sm, align: Align::Center, wrap: true,
                    Button {
                        label: "Add course",
                        icon: IconName::Plus,
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            rows.with_mut(|v| {
                                let id = next_id(v);
                                v.push(blank_row(id));
                            });
                        },
                    }
                    Button {
                        label: "Reset grades",
                        variant: ButtonVariant::Ghost,
                        disabled: current.iter().all(|r| r.grade.is_none()),
                        onclick: move |_| {
                            rows.with_mut(|v| v.iter_mut().for_each(|r| r.grade = None));
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::Grade;

    fn row(id: u64, name: &str, credits: Option<u32>, grade: Option<Grade>) -> CalcRow {
        CalcRow {
            name: name.into(),
            credits,
            grade,
            ..blank_row(id)
        }
    }

    #[test]
    fn ready_needs_no_hint() {
        let rows = [row(1, "Maths", Some(4), Some(Grade::A))];
        assert_eq!(hint(&evaluate(&rows, None, 0), &rows), None);
    }

    #[test]
    fn hints_name_the_rows() {
        let rows = [
            row(1, "Maths", None, None),
            row(2, "Physics", Some(3), None),
            row(3, "", None, None),
        ];
        assert_eq!(
            hint(&evaluate(&rows, None, 0), &rows).as_deref(),
            Some("Enter credits for: Maths, Course.")
        );
        let rows = [
            row(2, "Physics", Some(3), None),
            row(4, "Lab", Some(1), None),
        ];
        assert_eq!(
            hint(&evaluate(&rows, None, 0), &rows).as_deref(),
            Some("Pick an expected grade for: Physics, Lab.")
        );
    }

    #[test]
    fn empty_calculator_hint() {
        assert_eq!(
            hint(&evaluate(&[], None, 0), &[]).as_deref(),
            Some("Include a course with credits to see your SGPA.")
        );
    }

    #[test]
    fn new_rows_get_fresh_ids() {
        assert_eq!(next_id(&[]), 1);
        let rows = [blank_row(3), blank_row(7)];
        assert_eq!(next_id(&rows), 8);
        let b = blank_row(9);
        assert!(b.credits_editable && b.included && b.source == RowSource::Manual);
    }
}
