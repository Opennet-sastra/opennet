//! Headline card: overall %, present/total, standing, and the one actionable
//! number (bunks available OR classes to recover).

use dioxus::prelude::*;

use super::course_row::{hours, standing_tone};
use super::semester_progress_bar::SemesterProgressBar;
use crate::features::attendance::logic;
use crate::features::attendance::model::{Summary, Target};
use crate::features::attendance::semester_progress::model::SemesterProgress;
use crate::ui::primitives::{Align, Axis, Button, ButtonSize, ButtonVariant, IconName, Stepper};
use crate::ui::primitives::{Card, CardVariant, ProgressRing, Stack, Text, TextVariant};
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

/// The one thing to do about the overall percentage, in a few words.
pub fn headline(present: u32, total: u32, target: Target) -> String {
    if total == 0 {
        return "No classes marked yet".to_string();
    }
    if logic::meets_target(present, total, target) {
        return advice(present, total, target);
    }
    logic::classes_to_recover(present, total, target).map_or_else(
        || "Target can't be reached".to_string(),
        |n| format!("Attend the next {}", hours(n)),
    )
}

/// "36 of 40 hours", "Target 75%", and how far past the limit when over it.
pub fn details(present: u32, total: u32, target: Target) -> Vec<String> {
    let mut lines = vec![format!("Target {}%", target.0)];
    if total == 0 {
        return lines;
    }
    lines.insert(0, format!("{present} of {total} hours"));
    let over = logic::skips_over_limit(present, total, target);
    if over > 0 {
        lines.push(format!("{} over your limit", hours(over)));
    }
    lines
}

// TODO(attendance): long-press compact/detailed mode (semester progress bar).
/// ProgressRing with overall percent coloured by `Standing`, a pencil on the
/// right that turns into a vertical target stepper in place (✓ hides it), and the
/// semester timeline under it when the student's calendar is known.
#[component]
pub fn SummaryCard(
    summary: Summary,
    target: Target,
    #[props(default)] semester: Option<SemesterProgress>,
    /// New target picked with the stepper (1..=100).
    on_target: EventHandler<Target>,
) -> Element {
    let mut editing = use_signal(|| false);
    let tone = standing_tone(summary.present, summary.total, target);
    let pct = summary.percent.unwrap_or(0.0);
    rsx! {
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Lg,
                Stack { axis: Axis::Horizontal, gap: Space::Md, align: Align::Between,
                    Stack { axis: Axis::Horizontal, gap: Space::Lg, align: Align::Center, wrap: true,
                        ProgressRing { value: pct, size: 88, tone,
                            // Two decimals need a smaller figure to fit inside the ring.
                            span { style: "font-size:0.72em", "{logic::percent_text(summary.percent)}" }
                        }
                        Stack { gap: Space::Xs, align: Align::Start,
                            Text { variant: TextVariant::Headline,
                                "{headline(summary.present, summary.total, target)}"
                            }
                            for line in details(summary.present, summary.total, target) {
                                Text { key: "{line}", variant: TextVariant::Caption, "{line}" }
                            }
                        }
                    }
                    if editing() {
                        // Never squeezed, so the Done button keeps its width.
                        div { style: "flex:none",
                            Stack { gap: Space::Xs, align: Align::Center,
                                Stepper {
                                    label: "Attendance target",
                                    value: i32::from(target.0),
                                    min: 1,
                                    max: 100,
                                    format: format!("{}%", target.0),
                                    vertical: true,
                                    onchange: move |v: i32| {
                                        on_target.call(Target(u8::try_from(v.clamp(1, 100)).unwrap_or(75)));
                                    },
                                }
                                Button {
                                    icon: IconName::Check,
                                    aria_label: "Done editing target",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| editing.set(false),
                                }
                            }
                        }
                    } else {
                        // In the card's corner, level with the headline.
                        div { style: "align-self:flex-start;flex:none;margin:calc(-1 * var(--space-md)) calc(-1 * var(--space-md)) 0 0",
                            Button {
                                icon: IconName::Pencil,
                                aria_label: "Edit attendance target",
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| editing.set(true),
                            }
                        }
                    }
                }
                if let Some(progress) = semester {
                    SemesterProgressBar { progress }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headline_is_one_short_instruction() {
        let t = Target(75);
        assert_eq!(headline(36, 40, t), "You can skip 8 hours");
        assert_eq!(details(36, 40, t), ["36 of 40 hours", "Target 75%"]);
        assert_eq!(headline(30, 41, t), "Attend the next 3 hours");
        assert_eq!(
            details(30, 41, t),
            ["30 of 41 hours", "Target 75%", "1 hour over your limit"]
        );
        assert_eq!(headline(9, 10, Target(100)), "Target can't be reached");
        assert_eq!(headline(0, 0, t), "No classes marked yet");
        assert_eq!(details(0, 0, t), ["Target 75%"]);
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
