//! List with sticky group headers (hour-wise days, absent dates by month,
//! updates by date, grades by semester).

use crate::ui::theme::Space;
use dioxus::prelude::*;

/// Container. Each child group is typically
/// `DateHeader { sticky: true }` / `SectionHeader` followed by its rows; the
/// header sticks under the TopBar until the next group's header pushes it.
/// - `children`: alternating headers and row containers (any primitives).
/// - `gap`: vertical gap between groups (default `Space::Lg`).
/// - `empty`: shown when there are no children groups.
#[component]
pub fn GroupedList(
    #[props(default = Space::Lg)] gap: Space,
    empty: Option<Element>,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
