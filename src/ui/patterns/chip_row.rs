//! Horizontally scrolling row of Chips (filters, tags, quick picks).

use dioxus::prelude::*;

/// One chip.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipOption {
    pub key: String,
    pub label: String,
    pub count: Option<u32>,
}

/// - `options`, `selected` (keys).
/// - `multi`: multi-select; otherwise selecting replaces the selection.
/// - `allow_none`: tapping the only selected chip clears it (single mode).
/// - `wrap`: wrap onto lines instead of scrolling (tag editors).
/// - `onchange(new_selection)`.
/// - `on_add`: shows a trailing "+ Add" chip (custom tags).
#[component]
pub fn ChipRow(
    options: Vec<ChipOption>,
    selected: Vec<String>,
    #[props(default)] multi: bool,
    #[props(default)] allow_none: bool,
    #[props(default)] wrap: bool,
    onchange: EventHandler<Vec<String>>,
    on_add: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

/// Next selection after tapping `key` (pure).
pub fn toggle_selection(
    selected: &[String],
    key: &str,
    multi: bool,
    allow_none: bool,
) -> Vec<String> {
    todo!()
}
