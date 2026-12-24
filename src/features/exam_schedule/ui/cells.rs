//! Small shared renderers for exam rows: venue text, countdown.

use dioxus::prelude::*;

use crate::features::exam_schedule::logic;
use crate::features::exam_schedule::model::ExamRow;
use crate::ui::{Badge, Text, TextVariant, Tone};

/// "Hall 3 · Seat 41", or `None` when the portal gave neither.
pub fn venue_text(row: &ExamRow) -> Option<String> {
    match (&row.exam.venue, &row.exam.seat) {
        (Some(v), Some(s)) => Some(format!("{v} \u{b7} Seat {s}")),
        (Some(v), None) => Some(v.clone()),
        (None, Some(s)) => Some(format!("Seat {s}")),
        (None, None) => None,
    }
}

/// Days left: a status label for today and tomorrow, plain text after that.
#[component]
pub fn CountdownBadge(days_left: Option<i32>) -> Element {
    let text = logic::countdown_label(days_left);
    match days_left {
        Some(0) => rsx! { Badge { label: text, tone: Tone::Primary } },
        Some(1) => rsx! { Badge { label: text, tone: Tone::Warning } },
        Some(2..=7) => rsx! { Text { variant: TextVariant::Caption, "{text}" } },
        _ => rsx! { Text { variant: TextVariant::Caption, muted: true, "{text}" } },
    }
}
