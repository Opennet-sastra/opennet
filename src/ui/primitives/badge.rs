//! Small status label (pill shape). Covers both "badge" and "pill" roles.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Inline tinted pill.
/// - `label`: text.
/// - `tone`: colour role (tinted background + solid text in that role).
/// - `icon`: optional leading icon.
/// - `solid`: filled background with `on-*` text instead of tinted.
#[component]
pub fn Badge(
    label: String,
    #[props(default)] tone: Tone,
    icon: Option<IconName>,
    #[props(default)] solid: bool,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
