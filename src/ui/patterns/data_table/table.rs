//! The `DataTable` component: props + composition of header and body.

use super::model::{Column, SortState};
use super::rows::{CellCtx, RowGroup, TableRow};
use dioxus::prelude::*;

/// Grid-based table (`role="table"`; CSS grid, not `<table>`, so column
/// templates and sticky headers behave the same in the mobile webview).
/// Wrapped in a Card (`padded: false`); scrolls horizontally inside the card,
/// never the page. Rows render in the order given (sorting is the caller's).
///
/// Data — pass `groups` OR `rows` (`rows` is ignored when `groups` is non-empty):
/// - `columns`: full column list; `rows[i].cells` follow this order.
/// - `groups` + `sticky_group_headers` (default true) + `render_group_header`
///   (custom header per group; default = label + caption).
/// - `render_cell(CellCtx)`: custom cell renderer; overrides built-in `cells`.
/// Layout:
/// - `compact`: `Some(v)` forces the mode; `None` = auto from the table's own
///   width vs `compact_below` (default `measure::COMPACT_BELOW_PX` 480).
///   Compact hides `hide_when_compact` columns and is passed to `render_cell`.
/// - `on_width(px)`: reports measured width (callers can derive their own modes).
/// - `dense`: `TABLE_ROW_H_COMPACT` rows + `FontSize::Sm`, independent of compact.
/// - `sticky_header` (default true), `sticky_first_column`, `striped`.
/// Behaviour:
/// - `sort` + `on_sort(column_key)`: controlled; header shows the indicator.
/// - `expanded` (row keys) + `on_row_click(row_key)` + `render_expanded(row_key)`.
/// - `scroll_to`: row key scrolled into view (centred) whenever it changes.
/// - `loading_rows`: when > 0, show that many skeleton rows instead of data.
/// - `empty`: shown when there are no rows (default compact EmptyState).
/// - `caption`: accessible table name.
#[component]
pub fn DataTable(
    columns: Vec<Column>,
    #[props(default)] rows: Vec<TableRow>,
    #[props(default)] groups: Vec<RowGroup>,
    #[props(default = true)] sticky_group_headers: bool,
    render_group_header: Option<Callback<RowGroup, Element>>,
    render_cell: Option<Callback<CellCtx, Element>>,
    compact: Option<bool>,
    compact_below: Option<u16>,
    on_width: Option<EventHandler<f64>>,
    #[props(default)] dense: bool,
    #[props(default = true)] sticky_header: bool,
    #[props(default)] sticky_first_column: bool,
    #[props(default)] striped: bool,
    sort: Option<SortState>,
    on_sort: Option<EventHandler<&'static str>>,
    #[props(default)] expanded: Vec<String>,
    on_row_click: Option<EventHandler<String>>,
    render_expanded: Option<Callback<String, Element>>,
    scroll_to: Option<String>,
    #[props(default)] loading_rows: usize,
    empty: Option<Element>,
    caption: Option<String>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
