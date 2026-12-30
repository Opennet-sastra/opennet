//! One course row.

use dioxus::prelude::*;

use crate::features::attendance::logic;
use crate::features::attendance::model::{CourseView, Target};
use crate::ui::primitives::{Align, Axis, ProgressBar, Stack, Text, TextVariant};
use crate::ui::theme::{Space, Tone};

/// Text tone of a course's percentage: red below target, otherwise plain
/// (also before any class is marked: nothing to warn about yet).
pub fn percent_tone(present: u32, total: u32, target: Target) -> Tone {
    if total > 0 && !logic::meets_target(present, total, target) {
        Tone::Danger
    } else {
        Tone::Neutral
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

/// The line under a course's bar: "Can skip N", "Attend next N",
/// "Target out of reach", or "No classes yet" before any class is posted.
pub fn advice(present: u32, total: u32, target: Target) -> String {
    if total == 0 {
        return "No classes yet".to_string();
    }
    match logic::classes_to_recover(present, total, target) {
        Some(0) => format!(
            "Can skip {}",
            logic::bunks_available(present, total, target)
        ),
        Some(n) => format!("Attend next {n}"),
        None => "Target out of reach".to_string(),
    }
}

/// Collapsed row: name + percent (red below target), bar in the theme colour, advice ("Can skip N").
/// Tapping the row calls `on_open` (the course sheet).
#[component]
pub fn CourseRow(course: CourseView, target: Target, on_open: Option<EventHandler<()>>) -> Element {
    let tone = percent_tone(course.present, course.total, target);
    let name = course
        .record
        .course_title
        .clone()
        .unwrap_or_else(|| course.record.course_code.clone());
    let pct = course.percent.unwrap_or(0.0);
    let pct_label = logic::percent_text(course.percent);
    let detail = match course.od {
        0 => advice(course.present, course.total, target),
        n => format!(
            "{} · {} on duty",
            advice(course.present, course.total, target),
            hours(n)
        ),
    };
    rsx! {
        div {
            class: if on_open.is_some() { "ui-press" } else { "" },
            style: if on_open.is_some() { "cursor:pointer" } else { "" },
            role: if on_open.is_some() { "button" } else { "" },
            onclick: move |_| {
                if let Some(h) = on_open {
                    h.call(());
                }
            },
            Stack { gap: Space::Xs,
                Stack { axis: Axis::Horizontal, align: Align::Between,
                    span { class: "ui-row__title", style: "min-width:0", "{name}" }
                    span { class: "ui-row__title", style: "flex:none;color:{tone.text_var()};font-variant-numeric:tabular-nums", "{pct_label}" }
                }
                ProgressBar { value: pct, label: name.clone() }
                Text { variant: TextVariant::Caption, "{detail}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advice_line_has_no_present_over_total() {
        let t = Target(75);
        assert_eq!(advice(0, 0, t), "No classes yet");
        assert_eq!(percent_tone(0, 0, t), Tone::Neutral);
        assert_eq!(percent_tone(30, 40, t), Tone::Neutral);
        assert_eq!(percent_tone(29, 40, t), Tone::Danger);
        assert_eq!(advice(40, 40, t), "Can skip 13");
        assert_eq!(advice(5, 10, t), "Attend next 10");
    }
}
