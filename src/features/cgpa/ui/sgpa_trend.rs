//! SGPA per semester as a small bar/line chart (ascending semester, value labels 2 dp).

use dioxus::prelude::*;

use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::model::SemesterResult;
use crate::ui::primitives::{Card, Stack, Text, TextVariant};
use crate::ui::theme::{Radius, Space, Tone};

/// Chart plot height in px.
const PLOT_HEIGHT: f32 = 120.0;

/// Bar height as a percentage of the plot: SGPA 0..=10, never thinner than a sliver.
pub(super) fn bar_percent(sgpa: f32) -> f32 {
    (sgpa / 10.0 * 100.0).clamp(3.0, 100.0)
}

#[component]
pub fn SgpaTrend(semesters: Vec<SemesterResult>, on_select: EventHandler<u32>) -> Element {
    let bars: Vec<(u32, f32)> = semesters
        .iter()
        .filter_map(|s| s.sgpa().map(|v| (s.semester, v)))
        .collect();
    if bars.is_empty() {
        return rsx! {};
    }
    let radius = Radius::Sm.css();
    rsx! {
        Card {
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Heading, "SGPA trend" }
                div {
                    style: "display:flex;align-items:flex-end;gap:{Space::Sm.var()};height:{PLOT_HEIGHT + 40.0}px",
                    role: "group",
                    "aria-label": "SGPA by semester",
                    for (semester , value) in bars {
                        button {
                            key: "{semester}",
                            class: "ui-press",
                            r#type: "button",
                            "aria-label": "Semester {semester}, SGPA {format_gpa(value, 2)}",
                            style: "flex:1;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end;gap:{Space::Xs.var()};height:100%",
                            onclick: move |_| on_select.call(semester),
                            Text { variant: TextVariant::Caption, "{format_gpa(value, 2)}" }
                            div {
                                style: "width:100%;height:{PLOT_HEIGHT * bar_percent(value) / 100.0}px;background:{Tone::Primary.var()};border-radius:{radius}",
                            }
                            Text { variant: TextVariant::Caption, "S{semester}" }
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

    #[test]
    fn bar_percent_scales_and_clamps() {
        assert!((bar_percent(5.0) - 50.0).abs() < 1e-4);
        assert!((bar_percent(10.0) - 100.0).abs() < 1e-4);
        assert!((bar_percent(0.0) - 3.0).abs() < 1e-4);
        assert!((bar_percent(12.0) - 100.0).abs() < 1e-4);
    }
}
