//! Column specs for `crate::ui::DataTable`. See the table spec in the doc.

use crate::features::exam_schedule::model::{GroupBy, SortKey};

/// Column ids, in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExamColumn {
    Date,      // "08 Dec" (hidden when GroupBy::Date: the sticky header shows it)
    Day,       // "Mon"   (merged into Date below the compact breakpoint)
    Time,      // "10:00–13:00" + FN/AN; collapses to "FN"/"AN" when compact
    Course,    // code (mono, bold) over name (1 line, ellipsis)
    Kind,      // Badge; hidden when GroupBy::Kind
    Venue,     // hidden while no row has a venue/seat (sastrakit lacks it)
    Countdown, // right-aligned "in 3 d" / "Today"
}

/// Visible columns for a group mode, width class and data availability.
pub fn visible_columns(group_by: GroupBy, compact: bool, has_venue: bool) -> Vec<ExamColumn> {
    todo!()
}

/// Sort key bound to a column header (None = not sortable).
pub fn sort_key(col: ExamColumn) -> Option<SortKey> {
    todo!()
}

/// Header label (short form when compact: "Date", "Time", "Course", "Left").
pub fn header_label(col: ExamColumn, compact: bool) -> &'static str {
    todo!()
}
