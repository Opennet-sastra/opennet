//! Indeterminate loading indicator (CSS animation, no JS timers).

use dioxus::prelude::*;

/// Spinner with optional caption.
/// - `size`: px (default 24).
/// - `label`: caption under the spinner and `aria-label`.
/// - `centered`: fill the parent and centre (full-screen/section loading).
#[component]
pub fn Spinner(
    #[props(default = 24)] size: u16,
    label: Option<String>,
    #[props(default)] centered: bool,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
