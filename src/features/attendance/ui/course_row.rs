//! One course row.

use dioxus::prelude::*;

use crate::features::attendance::logic;
use crate::features::attendance::model::{CourseView, Standing, Target};
use crate::ui::primitives::{Align, Axis, ProgressBar, Stack, Text, TextVariant};
use crate::ui::theme::{Space, Tone};

/// Traffic-light tone of a present/total pair (see `logic::standing`).
pub fn standing_tone(present: u32, total: u32, target: Target) -> Tone {
    match logic::standing(present, total, target) {
        Standing::Safe => Tone::Success,
        Standing::Caution => Tone::Warning,
        Standing::Below => Tone::Danger,
    }
}

/// "1 hour" / "N hours".
pub fn hours(n: u32) -> String {
    if n == 1 {
        "1 hour".to_string()
    } else {
        format!("{n} hours")
    }
}

// TODO(attendance): expandable detail (semester plan, streaks, absent dates).
/// Collapsed row: name + percent, tone-coloured bar, "present / total · advice".
#[component]
pub fn CourseRow(course: CourseView, target: Target) -> Element {
    let tone = standing_tone(course.present, course.total, target);
    let name = course
        .record
        .course_title
        .clone()
        .unwrap_or_else(|| course.record.course_code.clone());
    let pct = course.percent.unwrap_or(0.0);
    let pct_label = course
        .percent
        .map_or_else(|| "-".to_string(), |p| format!("{}%", p.round()));
    let detail = if course.total == 0 {
        format!("{} / {}", course.present, course.total)
    } else {
        let tail = match logic::classes_to_recover(course.present, course.total, target) {
            Some(0) => format!(
                "can skip {}",
                logic::bunks_available(course.present, course.total, target)
            ),
            Some(n) => format!("attend next {n}"),
            None => "target out of reach".to_string(),
        };
        format!("{} / {} · {tail}", course.present, course.total)
    };
    rsx! {
        Stack { gap: Space::Xs,
            Stack { axis: Axis::Horizontal, align: Align::Between,
                Text { variant: TextVariant::Heading, "{name}" }
                Text { variant: TextVariant::Heading, tone, "{pct_label}" }
            }
            ProgressBar { value: pct, tone, label: name.clone() }
            Text { variant: TextVariant::Caption, "{detail}" }
        }
    }
}
