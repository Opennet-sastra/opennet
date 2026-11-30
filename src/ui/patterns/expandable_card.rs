//! Card with an always-visible summary and a collapsible detail area
//! (attendance course row, hour-wise day card, exam detail).

use dioxus::prelude::*;

/// - `summary`: collapsed content (tap target, `aria-expanded`).
/// - `children`: detail, mounted only while expanded.
/// - `expanded`: controlled state; `ontoggle` flips it. Uncontrolled when
///   `expanded` is `None` (internal signal).
/// - `chevron`: show a rotating chevron at the summary's right (default true).
#[component]
pub fn ExpandableCard(
    summary: Element,
    expanded: Option<bool>,
    ontoggle: Option<EventHandler<bool>>,
    #[props(default = true)] chevron: bool,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
