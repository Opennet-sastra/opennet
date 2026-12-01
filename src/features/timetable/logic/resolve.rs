//! Turning raw portal cells into courses; text cleanup and colours.

use crate::features::timetable::model::{Course, Timetable};

/// Max characters kept for a per-course note.
pub const COURSE_NOTE_MAX_LEN: usize = 120;

/// Number of distinct course colours in the UI palette.
pub const COURSE_COLOR_COUNT: usize = 11;

/// Collapses whitespace, decodes `&nbsp;`, trims.
pub fn normalize_text(raw: &str) -> String {
    todo!()
}

/// True for empty cells and placeholders ("-", "--", "NIL", "NA", "N/A",
/// "Free", "Free Hour", "Free Period"), case-insensitive.
pub fn is_placeholder_subject(raw: &str) -> bool {
    todo!()
}

/// Resolves a raw cell to a registered course. Order: exact code before a
/// batch suffix ("CSE305R01-A"), exact name match, then a code-shaped token
/// inside the text. Never a bare substring match on short codes.
pub fn resolve_course<'a>(raw: &str, courses: &'a [Course]) -> Option<&'a Course> {
    todo!()
}

/// Course code for a raw cell: resolved course code, else the first
/// code-shaped token, else `None` (caller treats it as unknown text).
pub fn course_code_of(raw: &str, courses: &[Course]) -> Option<String> {
    todo!()
}

/// Whether a course is a lab: name contains the *word* "lab"/"laboratory"
/// or "practical" (not substrings like "collaborative").
pub fn is_lab_course(course: &Course) -> bool {
    todo!()
}

/// Shortens a portal venue to something readable ("SOC306", or the last
/// comma segment), keeping "LAB, ..." style venues intact.
pub fn clean_room(raw: &str) -> Option<String> {
    todo!()
}

/// Title-cases a course name, keeping short words (< 3 chars) upper-case.
pub fn title_case(name: &str) -> String {
    todo!()
}

/// Stable colour index from the course code (hash, not list position), so
/// colours never shuffle when the course list order changes.
pub fn course_color_index(code: &str) -> usize {
    todo!()
}

/// Trims and length-caps a course note; empty means "remove".
pub fn sanitize_note(raw: &str) -> Option<String> {
    todo!()
}

/// Sorts entries/courses deterministically and normalises text, so two
/// snapshots can be compared for "did anything change" without UI churn.
pub fn normalize_timetable(tt: &mut Timetable) {
    todo!()
}
