//! Turn change events into toast copy and "new" badges.

use std::collections::HashSet;

use crate::features::internal_marks::model::MarksChange;

/// Toast text: one change -> "New marks: Mid-term 2 in Data Structures";
/// several in one course -> "New marks in Data Structures";
/// several courses -> "New marks in 3 courses". None for an empty slice.
pub fn toast_message(changes: &[MarksChange]) -> Option<String> {
    let first = changes.first()?;
    let courses = unseen_courses(changes);
    if courses.len() > 1 {
        Some(format!("New marks in {} courses", courses.len()))
    } else if changes.len() == 1 {
        Some(format!(
            "New marks: {} in {}",
            first.label, first.course_name
        ))
    } else {
        Some(format!("New marks in {}", first.course_name))
    }
}

/// Course codes to badge as "New" until the user opens the marks screen.
pub fn unseen_courses(changes: &[MarksChange]) -> HashSet<String> {
    changes.iter().map(|c| c.course_code.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::internal_marks::model::MarksChangeKind;

    fn ch(code: &str, name: &str, label: &str) -> MarksChange {
        MarksChange {
            component_id: format!("{code}::{label}"),
            course_code: code.into(),
            course_name: name.into(),
            label: label.into(),
            kind: MarksChangeKind::Added,
        }
    }

    #[test]
    fn copy_variants() {
        assert_eq!(toast_message(&[]), None);
        assert_eq!(
            toast_message(&[ch("DS", "Data Structures", "Mid-term 2")]).as_deref(),
            Some("New marks: Mid-term 2 in Data Structures")
        );
        assert_eq!(
            toast_message(&[
                ch("DS", "Data Structures", "Mid-term 2"),
                ch("DS", "Data Structures", "Assignment")
            ])
            .as_deref(),
            Some("New marks in Data Structures")
        );
        assert_eq!(
            toast_message(&[ch("A", "A", "x"), ch("B", "B", "x"), ch("C", "C", "x")]).as_deref(),
            Some("New marks in 3 courses")
        );
    }

    #[test]
    fn unseen_is_distinct_codes() {
        assert_eq!(
            unseen_courses(&[ch("A", "A", "x"), ch("A", "A", "y")]).len(),
            1
        );
    }
}
