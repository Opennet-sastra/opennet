//! Pure table helpers (unit-testable, no Dioxus).

use super::model::{Cell, Column, SortState};
use super::rows::{RowGroup, TableRow};

/// Indices (into the full column list) of columns shown in this mode: drops
/// `hide_when_compact` columns when `compact`. Used for both header and the
/// built-in `cells` lookup.
pub fn visible_indices(columns: &[Column], compact: bool) -> Vec<usize> {
    todo!()
}

/// CSS `grid-template-columns` for the given visible columns
/// (`Auto` → `auto`, `Px(n)` → `npx`, `Flex{min}` → `minmax(minpx, 1fr)`).
pub fn grid_template(columns: &[&Column]) -> String {
    todo!()
}

/// True when the measured `width_px` is below `breakpoint_px`.
pub fn is_compact(width_px: f64, breakpoint_px: u16) -> bool {
    todo!()
}

/// Wraps plain `rows` as a single headerless group so the body renders one
/// code path (`groups` empty + `rows` given).
pub fn as_single_group(rows: &[TableRow]) -> Vec<RowGroup> {
    todo!()
}

/// Sort key text for a built-in cell (Stacked → primary, Badge → label).
pub fn cell_sort_key(cell: &Cell) -> &str {
    todo!()
}

/// Optional helper for callers whose rows use built-in cells: stable,
/// numeric-aware ("9" < "10"). Callers with domain keys (dates) sort their own
/// data; the table renders rows in the order given.
pub fn sort_rows(columns: &[Column], rows: &[TableRow], sort: Option<SortState>) -> Vec<TableRow> {
    todo!()
}

/// Suggested next state for a header tap: none → Asc → Desc → none.
pub fn next_sort(current: Option<SortState>, column: &'static str) -> Option<SortState> {
    todo!()
}
