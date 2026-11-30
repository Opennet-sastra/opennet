//! Internal mark per course code for other features (CGPA calculator hint).

use std::collections::HashMap;

use crate::features::internal_marks::model::CourseMarks;

/// code -> rounded internal out of 50, only for courses whose total max is exactly 50.
/// Duplicate codes are kept only when they round to the same value.
pub fn by_code(_courses: &[CourseMarks]) -> HashMap<String, u8> {
    todo!()
}
