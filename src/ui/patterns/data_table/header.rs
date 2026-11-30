//! Header row of `DataTable`.

use super::model::{Column, SortState};
use dioxus::prelude::*;

/// Row of visible column titles (Label text style, `surface_alt` fill,
/// alignment per column). Sticky at the top of the nearest scroll container
/// (below the TopBar) when `sticky`. Sortable headers are buttons (≥ 44px hit
/// area) showing ▲/▼ for the active column with `aria-sort`; a tap emits
/// `on_sort(column.key)` — the caller decides the new `SortState`.
#[component]
pub fn TableHeader(
    columns: Vec<Column>,
    template: String,
    sticky: bool,
    sort: Option<SortState>,
    on_sort: Option<EventHandler<&'static str>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
