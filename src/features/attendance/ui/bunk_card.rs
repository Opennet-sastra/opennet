//! Overall semester bunk plan card.

use dioxus::prelude::*;

use super::summary_card::advice;
use crate::features::attendance::model::{Summary, Target};
use crate::ui::primitives::{Align, Axis};
use crate::ui::primitives::{Button, ButtonVariant, Card, CardVariant, Stack, Text, TextVariant};
use crate::ui::theme::Space;

/// Bunk planner. The semester budget needs the academic calendar and
/// timetable (not available yet), so the line is derived from the overall
/// skip count instead of made-up numbers.
#[component]
pub fn BunkCard(summary: Summary, target: Target) -> Element {
    let line = format!(
        "{} to stay at {}% or above.",
        advice(summary.present, summary.total, target),
        target.0
    );
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Heading, "Bunk planner" }
                Text { variant: TextVariant::Caption, "{line}" }
                Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Stretch,
                    // TODO(attendance): open the daily-hours sheet.
                    Button { label: "Adjust hours", variant: ButtonVariant::Secondary, full_width: true }
                    // TODO(attendance): open the recalibrate sheet.
                    Button { label: "Recalibrate", variant: ButtonVariant::Secondary, full_width: true }
                }
            }
        }
    }
}
