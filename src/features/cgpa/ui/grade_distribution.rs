//! Horizontal bars per grade (S..Ab) with per-semester breakdown on tap.

use dioxus::prelude::*;

use super::grade_tone;
use crate::features::cgpa::logic::grade::label;
use crate::features::cgpa::model::{Grade, GradeBucket, GradeDistribution};
use crate::ui::primitives::{Align, Axis, Card, ProgressBar, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// Bar fill for a bucket, 0..=100 of the longest bar.
pub(super) fn bar_value(bucket: &GradeBucket, max_count: u32) -> f32 {
    let max = f64::from(max_count.max(1));
    (f64::from(bucket.total) / max * 100.0) as f32
}

/// "S1 2 · S3 4" for the tapped grade.
pub(super) fn breakdown(bucket: &GradeBucket) -> String {
    bucket
        .by_semester
        .iter()
        .map(|(s, n)| format!("S{s} {n}"))
        .collect::<Vec<_>>()
        .join(" · ")
}

#[component]
pub fn GradeDistributionChart(distribution: GradeDistribution) -> Element {
    let mut open = use_signal(|| None::<Grade>);
    let shown: Vec<&GradeBucket> = distribution
        .buckets
        .iter()
        .filter(|b| b.total > 0)
        .collect();
    rsx! {
        Card {
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Heading, "Grade distribution" }
                if shown.is_empty() {
                    Text { variant: TextVariant::Caption, "No graded courses yet." }
                }
                for b in shown {
                    {
                        let grade = b.grade.clone();
                        let tone = grade_tone(&grade);
                        let expanded = open() == Some(grade.clone());
                        let name = label(&grade).to_owned();
                        rsx! {
                            button {
                                key: "{name}",
                                class: "ui-press",
                                r#type: "button",
                                style: "text-align:left;width:100%;min-height:var(--m-touch-min)",
                                "aria-expanded": if expanded { "true" } else { "false" },
                                onclick: move |_| {
                                    let next = if open() == Some(grade.clone()) { None } else { Some(grade.clone()) };
                                    open.set(next);
                                },
                                Stack { gap: Space::Xs,
                                    Stack { axis: Axis::Horizontal, align: Align::Between,
                                        Text { variant: TextVariant::Heading, tone, "{name}" }
                                        Text { variant: TextVariant::Heading, tone, "{b.total}" }
                                    }
                                    ProgressBar {
                                        value: bar_value(b, distribution.max_count),
                                        tone,
                                        label: "{name}: {b.total}",
                                    }
                                    if expanded {
                                        Text { variant: TextVariant::Caption, "{breakdown(b)}" }
                                    }
                                }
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

    fn bucket(total: u32, by_semester: Vec<(u32, u32)>) -> GradeBucket {
        GradeBucket {
            grade: Grade::S,
            total,
            by_semester,
        }
    }

    #[test]
    fn bars_scale_to_the_longest() {
        assert!((bar_value(&bucket(5, vec![]), 10) - 50.0).abs() < 1e-4);
        assert!((bar_value(&bucket(10, vec![]), 10) - 100.0).abs() < 1e-4);
        assert!((bar_value(&bucket(0, vec![]), 0) - 0.0).abs() < 1e-4);
    }

    #[test]
    fn breakdown_lists_semesters() {
        assert_eq!(breakdown(&bucket(6, vec![(1, 2), (3, 4)])), "S1 2 · S3 4");
        assert_eq!(breakdown(&bucket(0, vec![])), "");
    }
}
