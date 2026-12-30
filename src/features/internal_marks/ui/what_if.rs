//! What-if: inputs for missing mid-term papers (/50) and assignment, predicted total,
//! and `GradeTargets` for the predicted total.

use dioxus::prelude::*;

use super::grade_targets::GradeTargets;
use crate::features::internal_marks::logic::cia_plan::MIDS_PER_COURSE;
use crate::features::internal_marks::logic::totals::{
    assignment_max, format_mark, mid_max, rounded,
};
use crate::features::internal_marks::logic::what_if::{missing_mids, predict};
use crate::features::internal_marks::model::{ComponentKind, CourseMarks, MarkValue, WhatIf};
use crate::ui::{Align, Axis, ChipOption, ChipRow, Space, Stack, Stepper, Text, TextVariant};

/// Paper marks offered as one tap; the stepper below them does the rest.
const QUICK_MARKS: [u8; 5] = [25, 30, 35, 40, 45];

#[component]
pub fn WhatIfSection(
    course: CourseMarks,
    inputs: WhatIf,
    on_change: EventHandler<WhatIf>,
) -> Element {
    let missing = missing_mids(&course);
    let predicted = predict(&course, &inputs);
    // Until a mark is entered these would only repeat the card's own targets.
    let entered =
        inputs.missing_papers.iter().any(|m| *m > 0) || inputs.assignment.is_some_and(|a| a > 0.0);
    let written = MIDS_PER_COURSE.saturating_sub(missing);

    let a_max = assignment_max(mid_max(&course.components));
    // The planner already asks for the assignment while a mid-term is open.
    let ask_assignment = missing == 0
        && a_max > 0.0
        && !course.components.iter().any(|c| {
            c.kind == ComponentKind::Assignment && !matches!(c.value, MarkValue::NotEntered)
        });

    rsx! {
        Stack { gap: Space::Xl,
            Stack { gap: Space::Sm,
                span { class: "ui-text", style: "font:var(--type-row)", "What if" }
                // Each question keeps its own controls closer than the next one.
                Stack { gap: Space::Lg,
                    for i in 0..missing {
                        {
                            let base = inputs.clone();
                            rsx! {
                                PaperMark {
                                    key: "{i}",
                                    cia: written + i + 1,
                                    value: inputs.missing_papers.get(i).copied().unwrap_or(0),
                                    onchange: move |mark: u8| {
                                        let mut next = base.clone();
                                        next.missing_papers.resize(missing, 0);
                                        next.missing_papers[i] = mark;
                                        on_change.call(next);
                                    },
                                }
                            }
                        }
                    }
                    if ask_assignment {
                        {
                            let base = inputs.clone();
                            rsx! {
                                Stack { gap: Space::Sm,
                                    Text { variant: TextVariant::Caption, "Assignment mark (out of {a_max:.0})" }
                                    Stepper {
                                        value: inputs.assignment.unwrap_or(0.0).round() as i32,
                                        min: 0,
                                        max: a_max as i32,
                                        label: "Assumed assignment mark",
                                        onchange: move |v: i32| {
                                            let mut next = base.clone();
                                            next.assignment = Some(v as f32);
                                            on_change.call(next);
                                        },
                                    }
                                }
                            }
                        }
                    }
                    if entered {
                        Stack { axis: Axis::Horizontal, align: Align::Between,
                            Text { variant: TextVariant::Body, "Predicted internal" }
                            span { class: "ui-text", style: "font:var(--type-body);font-weight:600", "{rounded(predicted)} / {format_mark(predicted.max)}" }
                        }
                    } else {
                        Text { variant: TextVariant::Caption, muted: true, "Pick a mark to see the internal it gives." }
                    }
                }
            }
            if entered && predicted.max == 50.0 {
                GradeTargets { internal: predicted.scored, title: "Grade targets with this mark" }
            }
        }
    }
}

/// The assumed mark of one open paper: a tap for a round mark, the stepper
/// for the exact one.
#[component]
fn PaperMark(cia: usize, value: u8, onchange: EventHandler<u8>) -> Element {
    let options: Vec<ChipOption> = QUICK_MARKS
        .iter()
        .map(|m| ChipOption {
            key: m.to_string(),
            label: m.to_string(),
            count: None,
        })
        .collect();
    rsx! {
        Stack { gap: Space::Sm,
            Text { variant: TextVariant::Caption, "What if CIA {cia} is (out of 50)" }
            ChipRow {
                options,
                selected: vec![value.to_string()],
                wrap: true,
                onchange: move |keys: Vec<String>| {
                    if let Some(mark) = keys.first().and_then(|k| k.parse().ok()) {
                        onchange.call(mark);
                    }
                },
            }
            Stepper {
                value: i32::from(value),
                min: 0,
                max: 50,
                label: "CIA {cia} paper mark",
                onchange: move |v: i32| onchange.call(v.clamp(0, 50) as u8),
            }
        }
    }
}
