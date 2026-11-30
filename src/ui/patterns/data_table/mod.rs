//! Reusable data table (exam schedule, marks, grades, fee breakdown).
//!
//! - `model`:   columns, built-in cells, sort state (pure data).
//! - `rows`:    rows, row tones, row groups, custom-cell context (pure data).
//! - `logic`:   visible columns, grid template, sort helpers (pure).
//! - `measure`: observes the table's own width for responsive compact mode.
//! - `header`:  sticky header row with sort affordance.
//! - `body`:    group headers, rows, expanded detail, skeleton rows.
//! - `table`:   the `DataTable` component (props + composition).

pub mod body;
pub mod header;
pub mod logic;
pub mod measure;
pub mod model;
pub mod rows;
pub mod table;

pub use model::{Cell, ColAlign, ColWidth, Column, SortDir, SortState};
pub use rows::{CellCtx, RowGroup, RowTone, TableRow};
pub use table::DataTable;
