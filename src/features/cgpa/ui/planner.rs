//! Target planner card: mode toggle (Project / Required), inputs (SGPA or target CGPA,
//! next-semester credits prefilled from the calculator), and the result line.

use dioxus::prelude::*;

use super::combination_table::CombinationTable;
use crate::features::cgpa::logic::gpa::format_gpa;
use crate::features::cgpa::logic::planner::projected_cgpa;
use crate::features::cgpa::model::RequiredSgpa;
use crate::features::cgpa::state::{history, next_credits, CgpaState, PlannerMode};
use crate::ui::primitives::{
    Card, FieldKind, Section, Stack, TabItem, Tabs, TabsVariant, Text, TextField, TextVariant,
};
use crate::ui::theme::{Space, Tone};
use crate::ui::Banner;

/// Parse a decimal typed by the user ("8.5" or "8,5"); `None` for blank/invalid/non-finite.
pub(super) fn parse_decimal(text: &str) -> Option<f32> {
    let v: f32 = text.trim().replace(',', ".").parse().ok()?;
    v.is_finite().then_some(v)
}

/// The planner's one-line answer and how to colour it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlanMessage {
    pub text: String,
    pub tone: Tone,
}

fn msg(text: impl Into<String>, tone: Tone) -> PlanMessage {
    PlanMessage {
        text: text.into(),
        tone,
    }
}

/// Result line for the current inputs.
/// - `Project`: `value` is the expected SGPA; shows the projected CGPA and its change.
/// - `Required`: `value` is the target CGPA; `required` is the planner result.
pub(super) fn plan_message(
    mode: PlannerMode,
    history: (f32, u32),
    value: Option<f32>,
    next_credits: Option<u32>,
    required: Option<RequiredSgpa>,
) -> PlanMessage {
    let (cgpa_now, credits_now) = history;
    let Some(value) = value else {
        return msg(
            match mode {
                PlannerMode::Project => "Enter the SGPA you expect (0 to 10).",
                PlannerMode::Required => "Enter the CGPA you want (0 to 10).",
            },
            Tone::Neutral,
        );
    };
    if !(0.0..=10.0).contains(&value) {
        return msg("The value must be between 0 and 10.", Tone::Danger);
    }
    let Some(credits) = next_credits else {
        return msg(
            "Enter next semester's credits, or add courses in the calculator.",
            Tone::Neutral,
        );
    };
    match mode {
        PlannerMode::Project => match projected_cgpa(cgpa_now, credits_now, value, credits) {
            Some(p) => {
                let delta = p.cgpa - cgpa_now;
                let text = if credits_now > 0 {
                    format!(
                        "Your CGPA would become {} ({}{} from now).",
                        format_gpa(p.cgpa, 2),
                        if delta >= 0.0 { "+" } else { "-" },
                        format_gpa(delta.abs(), 2)
                    )
                } else {
                    format!("Your CGPA would be {}.", format_gpa(p.cgpa, 2))
                };
                msg(
                    text,
                    if credits_now > 0 && delta < 0.0 {
                        Tone::Warning
                    } else {
                        Tone::Success
                    },
                )
            }
            None => msg("Enter next semester's credits.", Tone::Neutral),
        },
        PlannerMode::Required => match required {
            Some(RequiredSgpa::AlreadySecured) => msg(
                "Already secured: even a very low SGPA keeps you at this CGPA.",
                Tone::Success,
            ),
            Some(RequiredSgpa::Need(r)) => msg(
                format!(
                    "You need an SGPA of at least {} next semester.",
                    format_gpa(r, 2)
                ),
                Tone::Primary,
            ),
            Some(RequiredSgpa::Unreachable { best_possible }) => msg(
                format!(
                    "Not reachable: even all S grades give a CGPA of {}.",
                    format_gpa(best_possible, 2)
                ),
                Tone::Danger,
            ),
            None => msg("Enter a target between 0 and 10.", Tone::Neutral),
        },
    }
}

const PROJECT: &str = "project";
const REQUIRED: &str = "required";

#[component]
pub fn TargetPlanner(state: CgpaState) -> Element {
    let mut mode = state.planner_mode;
    let mut target = state.planner_target;
    let mut credits = state.planner_credits;
    // Keeps what the user is typing ("8." stays "8.").
    let mut target_text =
        use_signal(|| (*target.peek()).map(|v| v.to_string()).unwrap_or_default());

    let current_mode = mode();
    let rows = state.rows.read().clone();
    let next = next_credits(credits(), &rows);
    let message = plan_message(
        current_mode,
        history(&state.snapshot.read()),
        target(),
        next,
        (state.required)(),
    );
    let (value_label, value_hint) = match current_mode {
        PlannerMode::Project => ("Expected SGPA", "e.g. 8.5"),
        PlannerMode::Required => ("Target CGPA", "e.g. 9.0"),
    };
    let credits_text = credits().map(|c| c.to_string()).unwrap_or_default();
    let credits_hint = match next_credits(None, &rows) {
        Some(c) => format!("{c} from the calculator"),
        None => "e.g. 24".to_owned(),
    };
    let combinations = if current_mode == PlannerMode::Required {
        state.combinations.read().clone()
    } else {
        Vec::new()
    };

    let selected_tab = if current_mode == PlannerMode::Project {
        PROJECT
    } else {
        REQUIRED
    }
    .to_owned();
    rsx! {
        Section { title: "Target planner",
            Card {
                Stack { gap: Space::Md,
                    Tabs {
                        variant: TabsVariant::Pill,
                        equal_width: true,
                        selected: selected_tab,
                        items: vec![
                            TabItem { key: PROJECT.to_owned(), label: "Project".to_owned() },
                            TabItem { key: REQUIRED.to_owned(), label: "Required".to_owned() },
                        ],
                        onchange: move |key: String| {
                            mode.set(if key == REQUIRED { PlannerMode::Required } else { PlannerMode::Project });
                        },
                    }
                    TextField {
                        label: value_label,
                        placeholder: value_hint,
                        kind: FieldKind::Number,
                        value: target_text(),
                        oninput: move |text: String| {
                            target.set(parse_decimal(&text));
                            target_text.set(text);
                        },
                    }
                    TextField {
                        label: "Next semester credits",
                        placeholder: credits_hint,
                        kind: FieldKind::Number,
                        value: credits_text,
                        oninput: move |text: String| {
                            credits.set(text.trim().parse::<u32>().ok().filter(|c| *c <= 60));
                        },
                    }
                    if message.tone == Tone::Neutral {
                        Text { variant: TextVariant::Caption, "{message.text}" }
                    } else {
                        Banner { tone: message.tone, message: message.text.clone() }
                    }
                }
            }
            CombinationTable { combinations }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HIST: (f32, u32) = (8.0, 60);

    #[test]
    fn decimals_accept_comma_and_reject_junk() {
        assert_eq!(parse_decimal("8.5"), Some(8.5));
        assert_eq!(parse_decimal(" 8,5 "), Some(8.5));
        assert_eq!(parse_decimal("8."), Some(8.0));
        assert_eq!(parse_decimal(""), None);
        assert_eq!(parse_decimal("abc"), None);
        assert_eq!(parse_decimal("NaN"), None);
        assert_eq!(parse_decimal("inf"), None);
    }

    #[test]
    fn project_shows_new_cgpa_and_change() {
        let m = plan_message(PlannerMode::Project, HIST, Some(9.0), Some(20), None);
        assert_eq!(m.text, "Your CGPA would become 8.25 (+0.25 from now).");
        assert_eq!(m.tone, Tone::Success);
        let m = plan_message(PlannerMode::Project, HIST, Some(6.0), Some(20), None);
        assert_eq!(m.text, "Your CGPA would become 7.50 (-0.50 from now).");
        assert_eq!(m.tone, Tone::Warning);
    }

    #[test]
    fn project_without_history_is_just_the_sgpa() {
        let m = plan_message(PlannerMode::Project, (0.0, 0), Some(7.5), Some(24), None);
        assert_eq!(m.text, "Your CGPA would be 7.50.");
    }

    #[test]
    fn required_messages_cover_all_three_outcomes() {
        let need = plan_message(
            PlannerMode::Required,
            HIST,
            Some(8.5),
            Some(20),
            Some(RequiredSgpa::Need(9.5)),
        );
        assert_eq!(
            need.text,
            "You need an SGPA of at least 9.50 next semester."
        );
        let secured = plan_message(
            PlannerMode::Required,
            HIST,
            Some(7.0),
            Some(20),
            Some(RequiredSgpa::AlreadySecured),
        );
        assert_eq!(secured.tone, Tone::Success);
        let unreachable = plan_message(
            PlannerMode::Required,
            HIST,
            Some(9.9),
            Some(20),
            Some(RequiredSgpa::Unreachable { best_possible: 8.5 }),
        );
        assert_eq!(unreachable.tone, Tone::Danger);
        assert!(unreachable.text.contains("8.50"));
        // "secured" and "unreachable" are opposite verdicts.
        assert_ne!(secured.text, unreachable.text);
    }

    #[test]
    fn missing_or_bad_inputs_are_explained() {
        let m = plan_message(PlannerMode::Project, HIST, None, Some(20), None);
        assert_eq!(m.tone, Tone::Neutral);
        let m = plan_message(PlannerMode::Required, HIST, Some(11.0), Some(20), None);
        assert_eq!(m.tone, Tone::Danger);
        let m = plan_message(PlannerMode::Project, HIST, Some(-1.0), Some(20), None);
        assert_eq!(m.tone, Tone::Danger);
        let m = plan_message(PlannerMode::Project, HIST, Some(8.0), None, None);
        assert_eq!(m.tone, Tone::Neutral);
        assert!(m.text.contains("credits"));
        let m = plan_message(PlannerMode::Required, HIST, Some(8.0), Some(20), None);
        assert_eq!(m.tone, Tone::Neutral);
    }
}
