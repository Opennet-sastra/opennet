//! Body of `DataTable`: group headers, rows, expanded detail, skeleton rows.

use super::model::Column;
use super::rows::{CellCtx, RowGroup, TableRow};
use dioxus::prelude::*;

/// Shared render settings passed from `DataTable` to the body parts.
#[derive(Clone, PartialEq)]
pub struct BodyCtx {
    /// Visible columns with their index into the full list (for `cells`).
    pub columns: Vec<(usize, Column)>,
    pub template: String,
    pub compact: bool,
    pub dense: bool,
    pub expanded: Vec<String>,
    pub render_cell: Option<Callback<CellCtx, Element>>,
    pub render_expanded: Option<Callback<String, Element>>,
    pub on_row_click: Option<EventHandler<String>>,
}

/// One group: header (unless `label` is empty for the single implicit
/// group) followed by its rows. Header sticks just below the column header
/// when `sticky`.
#[component]
pub fn GroupSection(
    group: RowGroup,
    ctx: BodyCtx,
    sticky: bool,
    render_group_header: Option<Callback<RowGroup, Element>>,
) -> Element {
    todo!()
}

/// Default group header: label (Label style) + caption on the right,
/// tone-tinted for Highlight/Accent. Spans all columns.
#[component]
pub fn DefaultGroupHeader(group: RowGroup) -> Element {
    todo!()
}

/// One row: cells via `render_cell` when set, else built-in `cells`
/// (missing → `Cell::Empty`); tone class applied to the whole row. Pressable
/// (role=button, `aria-expanded`) when `on_row_click` is set; the expanded
/// detail renders below, spanning all columns, via `render_expanded(key)`.
/// Gets `id="row-<key>"` for `scroll_to`.
#[component]
pub fn BodyRow(row: TableRow, ctx: BodyCtx) -> Element {
    todo!()
}

/// `count` Skeleton rows matching the column template (row-height aware).
#[component]
pub fn SkeletonRows(count: usize, ctx: BodyCtx) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
