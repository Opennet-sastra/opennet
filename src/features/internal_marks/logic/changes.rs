//! Turn change events into toast copy and "new" badges.

use std::collections::HashSet;

use crate::features::internal_marks::model::MarksChange;

/// Toast text: one change -> "New marks: Mid-term 2 in Data Structures";
/// several in one course -> "New marks in Data Structures";
/// several courses -> "New marks in 3 courses". None for an empty slice.
pub fn toast_message(_changes: &[MarksChange]) -> Option<String> {
    todo!()
}

/// Course codes to badge as "New" until the user opens the marks screen.
pub fn unseen_courses(_changes: &[MarksChange]) -> HashSet<String> {
    todo!()
}
