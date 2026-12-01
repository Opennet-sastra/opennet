//! Matching the portal's syllabus index to the user's registered courses.

use crate::features::syllabus::model::{Course, CourseKind, RemoteSyllabus, SyllabusKey};

/// Decodes HTML entities (`&amp;` ...), collapses whitespace, upper-cases.
/// Used for keys and for name-based matching only, never for display.
pub fn normalize_title(raw: &str) -> String {
    todo!()
}

/// `SyllabusKey` from a course code when present, else from the title.
pub fn key_for(course_code: Option<&str>, title: &str) -> SyllabusKey {
    todo!()
}

/// Pairs each current course with its index row: by code first, then by
/// normalised name. Index rows matching no course are returned separately
/// (still listed, so nothing the portal offers is hidden).
pub fn match_courses(
    courses: &[Course],
    index: &[RemoteSyllabus],
) -> (Vec<(Course, Option<RemoteSyllabus>)>, Vec<RemoteSyllabus>) {
    todo!()
}

/// Theory/Lab for the badge, from data other features already have
/// (marks/timetable), keyed by course code. `None` when unknown — do not
/// guess from words in the title.
pub fn kind_for(code: &str, known: &[(String, CourseKind)]) -> Option<CourseKind> {
    todo!()
}
