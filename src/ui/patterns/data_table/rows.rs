//! Row-level data: rows, tones, groups, and the context passed to custom cells.

use super::model::Cell;

/// Visual emphasis of a whole row (applied by the table, never by cells).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RowTone {
    #[default]
    Normal,
    /// Muted text colour (past items, superseded rows).
    Dimmed,
    /// `surface_alt` fill + semibold (today / next item).
    Highlight,
    /// Primary-coloured 3px leading edge bar (flagged / current item).
    Accent,
}

/// One body row.
#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    /// Stable key: diffing, `expanded`, `scroll_to`, `on_row_click`.
    pub key: String,
    /// One built-in cell per column, in the order of the table's FULL column
    /// list. May be empty when the table is given `render_cell`.
    pub cells: Vec<Cell>,
    pub tone: RowTone,
}

/// A labelled run of rows rendered under one (optionally sticky) header.
#[derive(Clone, Debug, PartialEq)]
pub struct RowGroup {
    /// Stable key (also passed to `render_group_header`).
    pub key: String,
    /// Default header text ("Mon, 8 Dec", "Theory").
    pub label: String,
    /// Default right-aligned header text ("3 exams").
    pub caption: Option<String>,
    /// Tone of the default header (e.g. Highlight for today's group).
    pub tone: RowTone,
    pub rows: Vec<TableRow>,
}

/// Argument to `render_cell`: which cell to draw and in which mode.
#[derive(Clone, Debug, PartialEq)]
pub struct CellCtx {
    pub row_key: String,
    pub column: &'static str,
    pub compact: bool,
}
