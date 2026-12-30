//! Grade combinations reaching the required SGPA: one tile per course.

use dioxus::prelude::*;

use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::logic::grade::{label, points};
use crate::features::cgpa::model::{Grade, GradeCombination};
use crate::ui::primitives::{Align, Axis, Card, Section, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// One course of a combination.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct CourseTile {
    pub grade: Grade,
    pub credits: u32,
    /// The best grade this combination asks for: tinted.
    pub top: bool,
}

/// One tile per course, in row order.
pub(super) fn tiles(combination: &GradeCombination) -> Vec<CourseTile> {
    let best = combination
        .rows
        .iter()
        .filter_map(|r| points(&r.grade))
        .max();
    combination
        .rows
        .iter()
        .flat_map(|r| {
            let tile = CourseTile {
                grade: r.grade.clone(),
                credits: r.credits,
                top: best.is_some() && points(&r.grade) == best,
            };
            std::iter::repeat_n(tile, r.count as usize)
        })
        .collect()
}

#[component]
pub fn CombinationTable(combinations: Vec<GradeCombination>) -> Element {
    if combinations.is_empty() {
        return rsx! {};
    }
    rsx! {
        style { "{CSS}" }
        Section { title: "Grade combinations", caption: "Ways to reach it with next semester's credits.",
            Stack { gap: Space::Sm,
                for (i , c) in combinations.into_iter().enumerate() {
                    Card { key: "{i}",
                        Stack { gap: Space::Md,
                            Stack { axis: Axis::Horizontal, align: Align::Between,
                                Text { variant: TextVariant::Caption, "Option {i + 1}" }
                                span { class: "cg-combo__sgpa", "SGPA {format_gpa(c.achieved_sgpa, 2)}" }
                            }
                            div { class: "cg-combo", role: "list",
                                for (j , t) in tiles(&c).into_iter().enumerate() {
                                    div {
                                        key: "{j}",
                                        class: if t.top { "cg-combo__tile cg-combo__tile--top" } else { "cg-combo__tile" },
                                        role: "listitem",
                                        aria_label: "{label(&t.grade)} in a {t.credits}-credit course",
                                        span { class: "cg-combo__grade", "{label(&t.grade)}" }
                                        span { class: "cg-combo__credits", "{t.credits} cr" }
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

pub(crate) const CSS: &str = "\
.cg-combo{display:grid;grid-template-columns:repeat(auto-fill,minmax(64px,1fr));gap:var(--space-sm)}\
.cg-combo__tile{display:flex;flex-direction:column;align-items:center;min-width:0;padding:var(--space-md) var(--space-xs);border-radius:var(--radius-inner);background:var(--c-surface-alt)}\
.cg-combo__tile--top{background:var(--c-primary-tint)}\
.cg-combo__grade{font:var(--type-title);line-height:1.3;color:var(--c-text)}\
.cg-combo__tile--top .cg-combo__grade{color:var(--c-emphasis)}\
.cg-combo__credits{font:var(--type-caption);color:var(--c-text-secondary)}\
.cg-combo__sgpa{font:var(--type-body);font-weight:700;color:var(--c-emphasis)}";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::CombinationRow;

    fn row(credits: u32, grade: Grade, count: u32) -> CombinationRow {
        CombinationRow {
            credits,
            grade,
            count,
        }
    }

    fn combination(rows: Vec<CombinationRow>) -> GradeCombination {
        GradeCombination {
            total_credits: rows.iter().map(|r| r.credits * r.count).sum(),
            achieved_sgpa: 8.5,
            rows,
        }
    }

    #[test]
    fn one_tile_per_course_in_order() {
        let c = combination(vec![
            row(4, Grade::APlus, 2),
            row(3, Grade::A, 1),
            row(1, Grade::B, 1),
        ]);
        let got: Vec<_> = tiles(&c)
            .into_iter()
            .map(|t| (t.grade, t.credits, t.top))
            .collect();
        assert_eq!(
            got,
            vec![
                (Grade::APlus, 4, true),
                (Grade::APlus, 4, true),
                (Grade::A, 3, false),
                (Grade::B, 1, false),
            ]
        );
    }

    #[test]
    fn only_the_best_grade_is_tinted() {
        let c = combination(vec![row(4, Grade::B, 1), row(3, Grade::A, 1)]);
        let top: Vec<_> = tiles(&c).into_iter().map(|t| t.top).collect();
        assert_eq!(top, vec![false, true]);
        assert!(tiles(&combination(vec![])).is_empty());
    }
}
