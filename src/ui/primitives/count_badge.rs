//! Small numeric dot overlaid on an icon (unread notifications).

use dioxus::prelude::*;

/// Wraps `children` (usually an icon Button) and overlays a Danger dot.
/// - `count`: 0 hides the dot; above `max` shows "{max}+".
/// - `max`: default 9.
#[component]
pub fn CountBadge(count: u32, #[props(default = 9)] max: u32, children: Element) -> Element {
    todo!()
}

/// "0".."9" or "9+" (pure).
pub fn count_label(count: u32, max: u32) -> String {
    todo!()
}

pub(crate) const CSS: &str = "";
