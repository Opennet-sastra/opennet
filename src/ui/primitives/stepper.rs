//! Numeric − value + control (hours per weekday, day corrections).

use dioxus::prelude::*;

/// Bounded integer stepper; buttons are `TOUCH_MIN` squares and disable at bounds.
/// - `value`, `min`, `max`, `step` (default 1).
/// - `label`: accessible name (visible label usually in the surrounding ListRow).
/// - `format`: optional display override for the value (e.g. "+2").
/// - `onchange(new_value)`.
#[component]
pub fn Stepper(
    value: i32,
    min: i32,
    max: i32,
    #[props(default = 1)] step: i32,
    label: String,
    format: Option<String>,
    onchange: EventHandler<i32>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
