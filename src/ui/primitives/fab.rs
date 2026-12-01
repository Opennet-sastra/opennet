//! Floating action button anchored bottom-right above the tab bar.

use super::icon::IconName;
use dioxus::prelude::*;

/// - `icon`, `label` (accessible name; shown as text when `extended`).
/// - `extended`: pill with icon + label instead of a circle (e.g. "Done").
/// - `onclick`.
/// Position: right `Space::Lg`, bottom = tab bar height + inset + `Space::Lg`.
#[component]
pub fn Fab(
    icon: IconName,
    label: String,
    #[props(default)] extended: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
