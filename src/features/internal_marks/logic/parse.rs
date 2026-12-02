//! Turn sastrakit `InternalMarkView` rows into per-course marks.

use sastrakit::InternalMarkView;

use crate::features::internal_marks::model::{ComponentKind, CourseKind, CourseMarks, MarkValue};

/// Parse a mark cell: number (with stray chars stripped) -> Scored, "AB" -> Absent,
/// blank/"-" -> NotEntered. Never coerces text to 0.
pub fn parse_value(_raw: &str) -> MarkValue {
    todo!()
}

/// Parse a max-marks cell; None if not a positive number.
pub fn parse_max(_raw: &str) -> Option<f32> {
    todo!()
}

/// Classify a component label ("1st Mid-term Test", "CIA-II", "Assignment/Quiz").
/// Assignment words win over "mid"/"cia" so "CIA assignment" is an Assignment.
pub fn classify(_label: &str) -> ComponentKind {
    todo!()
}

/// Short display label for a component ("Mid-term 1", "Assignment").
pub fn display_label(_kind: ComponentKind, _raw: &str) -> String {
    todo!()
}

/// Lab when any component is Practical or the course title says "laboratory"/"practical"
/// as a whole word (never a bare "lab" substring).
pub fn course_kind(_name: &str, _kinds: &[ComponentKind]) -> CourseKind {
    todo!()
}

/// True for table header rows leaking from the portal ("Sub Code", "Component").
pub fn is_header_row(_row: &InternalMarkView) -> bool {
    todo!()
}

/// Group rows by normalised course code, skip headers/blank codes, compute totals.
pub fn group(_rows: &[InternalMarkView]) -> Vec<CourseMarks> {
    todo!()
}
