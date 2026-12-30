//! Tiles with the end-sem marks needed per grade; unattainable grades dimmed,
//! secured ones shown as "secured".

use dioxus::prelude::*;

use crate::features::internal_marks::logic::end_sem;
use crate::ui::{Card, CardVariant, Grid, Space, Stack, Text, TextVariant};

/// `internal` is the (actual or predicted) total out of 50, unrounded.
#[component]
pub fn GradeTargets(
    internal: f32,
    #[props(default = "Grade targets".to_string())] title: String,
) -> Element {
    let targets = end_sem::targets(internal);
    rsx! {
        Stack { gap: Space::Sm,
            span { class: "ui-text", style: "font:var(--type-row)", "{title}" }
            Grid { columns: 2, min_col_em: 8.0, gap: Space::Sm,
                for t in targets {
                    Card { key: "{t.grade}", variant: CardVariant::Tinted,
                        Stack { gap: Space::Xs,
                            span {
                                class: if t.attainable { "ui-text" } else { "ui-text ui-text--muted" },
                                style: "font:var(--type-row)",
                                "{t.grade}"
                            }
                            if !t.attainable {
                                Text { variant: TextVariant::Caption, muted: true, "not reachable" }
                            } else if t.secured {
                                Text { variant: TextVariant::Caption, "secured" }
                            } else {
                                Text { variant: TextVariant::Caption, "need {t.required} in end-sem" }
                            }
                        }
                    }
                }
            }
        }
    }
}
