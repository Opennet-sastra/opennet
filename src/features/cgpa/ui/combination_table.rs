//! Table of grade combinations reaching the required SGPA ("2 x 4-credit at A+ ...").

use dioxus::prelude::*;

use super::grade_tone;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::logic::grade::label;
use crate::features::cgpa::model::{CombinationRow, GradeCombination};
use crate::ui::primitives::{
    Align, Axis, Badge, Card, CardVariant, Section, Stack, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// "2 x 4-credit at A+".
pub(super) fn describe(row: &CombinationRow) -> String {
    format!(
        "{} × {}-credit at {}",
        row.count,
        row.credits,
        label(&row.grade)
    )
}

#[component]
pub fn CombinationTable(combinations: Vec<GradeCombination>) -> Element {
    if combinations.is_empty() {
        return rsx! {};
    }
    rsx! {
        Section { title: "Grade combinations", caption: "Ways to reach it with next semester's credits.",
            Stack { gap: Space::Sm,
                for (i , c) in combinations.into_iter().enumerate() {
                    Card { key: "{i}", variant: CardVariant::Outlined,
                        Stack { gap: Space::Sm,
                            Stack { axis: Axis::Horizontal, align: Align::Between,
                                Text { variant: TextVariant::Caption, "Option {i + 1}" }
                                Badge { label: format!("SGPA {}", format_gpa(c.achieved_sgpa, 2)), tone: Tone::Success }
                            }
                            for (j , r) in c.rows.iter().enumerate() {
                                Stack { key: "{j}", axis: Axis::Horizontal, align: Align::Between,
                                    Text { variant: TextVariant::Body, "{describe(r)}" }
                                    Badge { label: label(&r.grade).to_owned(), tone: grade_tone(&r.grade), solid: true }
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
    use crate::features::cgpa::model::Grade;

    #[test]
    fn describes_a_row() {
        let row = CombinationRow {
            credits: 4,
            grade: Grade::APlus,
            count: 2,
        };
        assert_eq!(describe(&row), "2 × 4-credit at A+");
    }
}
