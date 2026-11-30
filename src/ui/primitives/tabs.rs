//! In-screen tab switcher / segmented control (day picker, semester picker,
//! filter chips). Not the bottom navigation — see `layout::TabBar`.

use dioxus::prelude::*;

/// One selectable option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabItem {
    /// Stable key passed to `onchange`.
    pub key: String,
    /// Visible text.
    pub label: String,
}

/// Look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    /// Underlined text tabs, horizontally scrollable.
    #[default]
    Underline,
    /// Rounded pill buttons (segmented control / chips).
    Pill,
}

/// Horizontal single-select.
/// - `items`, `selected` (key), `onchange(key)`.
/// - `variant`.
/// - `highlight`: key that gets a dot marker (e.g. today's weekday) without
///   being selected.
/// - `equal_width`: stretch items to fill (segmented control look).
/// Selected item scrolls into view on mount/change.
#[component]
pub fn Tabs(
    items: Vec<TabItem>,
    selected: String,
    onchange: EventHandler<String>,
    #[props(default)] variant: TabsVariant,
    highlight: Option<String>,
    #[props(default)] equal_width: bool,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
