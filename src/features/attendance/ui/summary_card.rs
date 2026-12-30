//! Headline card: the one number to act on, overall %, a bar with the target
//! marked, and the counts behind it. `TargetButton` sits beside the screen title.

use dioxus::prelude::*;

use super::course_row::hours;
use super::semester_progress_bar::caption;
use crate::features::attendance::logic;
use crate::features::attendance::model::{Summary, Target};
use crate::features::attendance::semester_progress::model::SemesterProgress;
use crate::ui::primitives::{Align, Axis, BarMarker, Button, Icon, IconName, ProgressBar, Sheet};
use crate::ui::primitives::{Stack, Stepper, Text, TextVariant};
use crate::ui::theme::Space;

/// One-line advice for the given totals: how many hours can be skipped, or
/// how far past the allowed skips the student is and how many hours must be
/// attended to get back to target.
pub fn advice(present: u32, total: u32, target: Target) -> String {
    if logic::meets_target(present, total, target) {
        format!(
            "You can skip {}",
            hours(logic::bunks_available(present, total, target))
        )
    } else {
        let over = logic::skips_over_limit(present, total, target);
        let skipped = if over > 0 {
            format!("You skipped {} more than allowed. ", hours(over))
        } else {
            String::new()
        };
        match logic::classes_to_recover(present, total, target) {
            Some(n) => format!("{skipped}Attend the next {}", hours(n)),
            None => format!("{skipped}Target can't be reached"),
        }
    }
}

/// The one thing to do about the overall percentage: a quiet lead-in (may be
/// empty) and the words that carry it, "You can skip" + "43 hours".
pub fn headline(present: u32, total: u32, target: Target) -> (&'static str, String) {
    if total == 0 {
        return ("", "No classes marked yet".to_string());
    }
    if logic::meets_target(present, total, target) {
        let left = logic::bunks_available(present, total, target);
        return ("You can skip", hours(left));
    }
    logic::classes_to_recover(present, total, target).map_or_else(
        || ("", "Target can't be reached".to_string()),
        |n| ("Attend the next", hours(n)),
    )
}

/// One count under the bar; `note` is a warning about it.
#[component]
fn Count(value: String, label: &'static str, note: Option<String>) -> Element {
    rsx! {
        div { class: "at-sum__count",
            span { class: "at-sum__value", "{value}" }
            span { class: "at-sum__label", "{label}" }
            if let Some(note) = note {
                span { class: "at-sum__note", "{note}" }
            }
        }
    }
}

/// What to do next and the overall percentage (red below target), the bar with
/// the target marked, then attended / missed / semester. Before the semester
/// starts its line replaces the semester count.
#[component]
pub fn SummaryCard(
    summary: Summary,
    target: Target,
    #[props(default)] semester: Option<SemesterProgress>,
) -> Element {
    let (lead, main) = headline(summary.present, summary.total, target);
    let below = summary.total > 0 && !logic::meets_target(summary.present, summary.total, target);
    let over = logic::skips_over_limit(summary.present, summary.total, target);
    let percent = logic::percent_text(summary.percent);
    let done = semester
        .as_ref()
        .filter(|s| s.started)
        .map(|s| format!("{}%", (s.fraction * 100.0).round()));
    let soon = semester.as_ref().and_then(caption);
    rsx! {
        div { class: "ui-card ui-card--plain ui-card--padded at-sum",
            div { class: "at-sum__head",
                div { class: "at-sum__todo",
                    if !lead.is_empty() {
                        span { class: "at-sum__lead", "{lead}" }
                    }
                    span { class: "at-sum__main", "{main}" }
                }
                if summary.percent.is_some() {
                    span {
                        class: if below { "at-sum__pct at-sum__pct--below" } else { "at-sum__pct" },
                        "{percent}"
                    }
                }
            }
            ProgressBar {
                value: summary.percent.unwrap_or(0.0),
                markers: vec![BarMarker {
                    at: f32::from(target.0),
                    label: Some(format!("Target {}%", target.0)),
                    caption: None,
                }],
                label: "Overall attendance",
            }
            if summary.total > 0 || done.is_some() {
                div { class: "at-sum__counts",
                    if summary.total > 0 {
                        Count { value: summary.present.to_string(), label: "Attended" }
                        Count {
                            value: summary.absent.to_string(),
                            label: "Missed",
                            note: (over > 0).then(|| format!("{over} over limit")),
                        }
                    }
                    if let Some(done) = done {
                        Count { value: done, label: "Semester" }
                    }
                }
            }
            if let Some(line) = soon {
                Text { variant: TextVariant::Caption, "{line}" }
            }
        }
    }
}

/// "Target 75%" with a pencil, for the title row; opens the stepper sheet.
#[component]
pub fn TargetButton(target: Target, on_open: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "at-target ui-press",
            r#type: "button",
            "aria-label": "Edit attendance target, {target.0}%",
            onclick: move |_| on_open.call(()),
            span { "Target {target.0}%" }
            Icon { name: IconName::Pencil, size: 16 }
        }
    }
}

/// Changes the target; every step applies at once, so the numbers behind the
/// sheet follow it.
#[component]
pub fn TargetSheet(
    target: Target,
    /// New target picked with the stepper (1..=100).
    on_target: EventHandler<Target>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Attendance target",
            footer: rsx! {
                Button { label: "Done", full_width: true, onclick: move |_| on_close.call(()) }
            },
            Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Between,
                Text { variant: TextVariant::Body, "Percentage to stay above" }
                Stepper {
                    label: "Attendance target",
                    value: i32::from(target.0),
                    min: 1,
                    max: 100,
                    format: format!("{}%", target.0),
                    onchange: move |v: i32| {
                        on_target.call(Target(u8::try_from(v.clamp(1, 100)).unwrap_or(75)));
                    },
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".at-sum{display:flex;flex-direction:column;gap:var(--space-xl);border:1px solid color-mix(in srgb,var(--c-border) 45%,var(--c-surface))}\
.at-sum__head{display:flex;flex-wrap:wrap;align-items:flex-end;justify-content:space-between;gap:var(--space-xs) var(--space-md)}\
.at-sum__todo{flex:1 1 6em;min-width:0;display:flex;flex-direction:column;gap:var(--space-xxs)}\
.at-sum__lead{font:var(--type-caption);color:var(--c-text-secondary)}\
.at-sum__main{font:var(--type-title);letter-spacing:-0.01em;color:var(--c-emphasis)}\
.at-sum__pct{flex:none;font:var(--type-display);letter-spacing:-0.01em;font-variant-numeric:tabular-nums;color:var(--c-text)}\
.at-sum__pct--below{color:var(--c-danger)}\
.at-sum .ui-bar{background:var(--c-primary-tint)}\
.at-sum .ui-bar__marker{top:-5px;bottom:-5px;background:var(--c-text);box-shadow:0 0 0 2px var(--c-surface)}\
.at-sum__counts{display:flex;flex-wrap:wrap;justify-content:space-between;gap:var(--space-md)}\
.at-sum__count{display:flex;flex-direction:column;min-width:0}\
.at-sum__value{font:var(--type-figure);font-variant-numeric:tabular-nums;color:var(--c-text)}\
.at-sum__label{font:var(--type-caption);color:var(--c-text-secondary)}\
.at-sum__note{font:var(--type-label);color:var(--c-danger)}\
.at-target{display:inline-flex;align-items:center;gap:var(--space-sm);min-height:var(--m-touch-min);font:var(--type-label);color:var(--c-text-secondary)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headline_is_one_short_instruction() {
        let t = Target(75);
        assert_eq!(headline(36, 40, t), ("You can skip", "8 hours".into()));
        assert_eq!(headline(30, 41, t), ("Attend the next", "3 hours".into()));
        assert_eq!(
            headline(9, 10, Target(100)),
            ("", "Target can't be reached".into())
        );
        assert_eq!(headline(0, 0, t), ("", "No classes marked yet".into()));
    }

    #[test]
    fn advice_says_how_far_past_the_limit() {
        let t = Target(75);
        assert_eq!(advice(36, 40, t), "You can skip 8 hours");
        // 30/41: 11 missed, 10 allowed; 3 more attended reach 33/44 = 75%.
        assert_eq!(
            advice(30, 41, t),
            "You skipped 1 hour more than allowed. Attend the next 3 hours"
        );
        assert_eq!(
            advice(9, 10, Target(100)),
            "You skipped 1 hour more than allowed. Target can't be reached"
        );
    }
}
