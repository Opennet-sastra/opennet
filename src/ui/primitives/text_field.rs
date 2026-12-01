//! Labelled text input with helper/error text.

use dioxus::prelude::*;

/// Input type; controls keyboard and masking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    Password,
    /// Numeric keypad (register number, captcha digits).
    Number,
    Date,
}

/// Controlled input.
/// - `label`, `placeholder`.
/// - `value`: current text (controlled).
/// - `kind`.
/// - `error`: shown in danger tone below; also sets `aria-invalid`.
/// - `helper`: muted hint below (hidden when `error` is set).
/// - `disabled`.
/// - `oninput(new_value)`, `onsubmit` (Enter key).
/// Font size is >= 16px to stop mobile webviews zooming on focus.
#[component]
pub fn TextField(
    label: Option<String>,
    placeholder: Option<String>,
    value: String,
    #[props(default)] kind: FieldKind,
    error: Option<String>,
    helper: Option<String>,
    #[props(default)] disabled: bool,
    oninput: EventHandler<String>,
    onsubmit: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
