//! Full-width placeholder for empty, error and "not available" states.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Centered icon + title + message + optional action.
/// - `icon`: large illustration icon.
/// - `title`: one-line headline ("No classes today").
/// - `message`: optional explanation.
/// - `tone`: `Danger` for errors (icon tinted), `Neutral` for empty.
/// - `action_label` + `on_action`: optional button (e.g. "Retry", "Log in").
#[component]
pub fn EmptyState(
    icon: IconName,
    title: String,
    message: Option<String>,
    #[props(default)] tone: Tone,
    action_label: Option<String>,
    on_action: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
