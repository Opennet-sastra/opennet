//! On/off toggle (settings rows). Usually placed as `ListRow { trailing }`.

use dioxus::prelude::*;

/// Accessible switch (`role="switch"`, `aria-checked`).
/// - `checked`: current value (controlled).
/// - `label`: accessible name (required; the visual label usually lives in the row).
/// - `disabled`.
/// - `onchange(new_value)`.
#[component]
pub fn Switch(
    checked: bool,
    label: String,
    #[props(default)] disabled: bool,
    onchange: EventHandler<bool>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
