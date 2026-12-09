//! Turning raw portal cells into courses; text cleanup and colours.

use crate::features::timetable::model::{Course, Timetable};

/// Max characters kept for a per-course note.
pub const COURSE_NOTE_MAX_LEN: usize = 120;

/// Number of distinct course colours in the UI palette.
pub const COURSE_COLOR_COUNT: usize = 11;

/// Collapses whitespace, decodes `&nbsp;`, trims.
pub fn normalize_text(raw: &str) -> String {
    raw.replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// True for empty cells and placeholders ("-", "--", "NIL", "NA", "N/A",
/// "Free", "Free Hour", "Free Period"), case-insensitive.
pub fn is_placeholder_subject(raw: &str) -> bool {
    let t = normalize_text(raw).to_lowercase();
    matches!(
        t.as_str(),
        "" | "-" | "--" | "nil" | "na" | "n/a" | "free" | "free hour" | "free period"
    )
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
    course
        .name
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "lab" | "laboratory" | "practical"))
}

/// Shortens a portal venue to something readable ("SOC306", or the last
/// comma segment), keeping "LAB, ..." style venues intact.
pub fn clean_room(raw: &str) -> Option<String> {
    todo!()
}

/// Title-cases a course name, keeping short words (< 3 chars) upper-case.
pub fn title_case(name: &str) -> String {
    normalize_text(name)
        .split(' ')
        .map(|w| {
            if w.chars().count() < 3 {
                w.to_uppercase()
            } else {
                let mut cs = w.chars();
                match cs.next() {
                    Some(f) => f
                        .to_uppercase()
                        .chain(cs.flat_map(char::to_lowercase))
                        .collect(),
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}

/// Stable colour index from the course code (hash, not list position), so
/// colours never shuffle when the course list order changes.
pub fn course_color_index(code: &str) -> usize {
    // FNV-1a: stable across runs and platforms (unlike `DefaultHasher`).
    let mut h: u32 = 0x811c_9dc5;
    for b in code.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    }
    h as usize % COURSE_COLOR_COUNT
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

#[cfg(test)]
mod tests {
    use super::*;

    fn course(name: &str) -> Course {
        Course {
            name: name.into(),
            ..Course::default()
        }
    }

    #[test]
    fn text_helpers() {
        assert_eq!(normalize_text("  a&nbsp;  b\n c "), "a b c");
        assert!(is_placeholder_subject(" NIL "));
        assert!(is_placeholder_subject("Free Period"));
        assert!(!is_placeholder_subject("CSE305"));
        assert_eq!(
            title_case("DATABASE MANAGEMENT of SYSTEMS"),
            "Database Management OF Systems"
        );
    }

    #[test]
    fn lab_detection_is_word_based() {
        assert!(is_lab_course(&course("Networks Lab")));
        assert!(is_lab_course(&course("Physics Laboratory")));
        assert!(!is_lab_course(&course("Collaborative Design")));
    }

    #[test]
    fn colour_is_stable_and_in_range() {
        assert_eq!(course_color_index("CSE305"), course_color_index("CSE305"));
        assert!(course_color_index("CSE305") < COURSE_COLOR_COUNT);
    }
}
