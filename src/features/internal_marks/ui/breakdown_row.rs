//! One component row: label + "14 / 20" pill, "Absent" / "Not entered" badges.

use dioxus::prelude::*;

use crate::features::internal_marks::logic::totals::format_mark;
use crate::features::internal_marks::model::{Component, MarkValue};
use crate::ui::{
    Align, Axis, Badge, BadgeFill, ProgressBar, Space, Stack, Text, TextVariant, Tone,
};

#[component]
pub fn BreakdownRow(component: Component) -> Element {
    let max = format_mark(component.max);
    let (percent, tone) = match component.value {
        MarkValue::Scored(v) if component.max > 0.0 => (v / component.max * 100.0, Tone::Primary),
        _ => (0.0, Tone::Neutral),
    };
    rsx! {
        Stack { gap: Space::Xs,
            Stack { axis: Axis::Horizontal, align: Align::Between,
                Text { variant: TextVariant::Body, "{component.label}" }
                match component.value {
                    MarkValue::Scored(v) => rsx! {
                        Text { variant: TextVariant::Body, tone: Tone::Primary, "{format_mark(v)} / {max}" }
                    },
                    MarkValue::Absent => rsx! {
                        Badge { label: "Absent", tone: Tone::Danger }
                    },
                    MarkValue::NotEntered => rsx! {
                        Badge { label: "Not entered", tone: Tone::Neutral, fill: BadgeFill::Soft }
                    },
                }
            }
            ProgressBar { value: percent, tone, label: component.label.clone() }
        }
    }
}
