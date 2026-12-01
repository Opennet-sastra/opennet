//! Cell renderers. Each takes one `ExamRow` and renders text/badges only;
//! row tone (dim / highlight) is applied by the table, not by cells.

use dioxus::prelude::*;

use crate::features::exam_schedule::model::ExamRow;

use super::columns::ExamColumn;

/// Dispatches to the renderer for `col`.
#[component]
pub fn ExamCell(row: ExamRow, col: ExamColumn, compact: bool) -> Element {
    todo!()
}

/// Countdown pill: Today = Primary solid, Tomorrow = Warning, <= 7 d = Info, else muted text.
#[component]
pub fn CountdownCell(days_left: Option<i32>) -> Element {
    todo!()
}
