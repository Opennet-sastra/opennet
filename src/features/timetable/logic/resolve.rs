//! Turning raw portal cells into courses; text cleanup and colours.

use crate::features::timetable::model::Course;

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

/// Whether a course is a lab: name contains the *word* "lab"/"laboratory"
/// or "practical" (not substrings like "collaborative").
pub fn is_lab_course(course: &Course) -> bool {
    course
        .name
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| matches!(w, "lab" | "laboratory" | "practical"))
}

/// Short forms with a vowel in them, which would otherwise read as words.
/// Those without one (HTML, DBMS) are recognised by `case_word`.
const SHORT_FORMS: &[&str] = &[
    "VLSI", "IoT", "IIoT", "CAD", "CAM", "CAE", "MATLAB", "HVAC", "MEMS", "API", "GIS", "GPU",
    "CMOS", "SCADA", "FPGA", "AIML", "FEM", "DSA", "OOP", "OOPS", "RTOS", "UML", "AWS", "ASIC",
];

/// Words kept in lower case inside a name ("Internet of Things").
const JOINING_WORDS: &[&str] = &[
    "an", "of", "in", "to", "on", "by", "at", "or", "as", "for", "and", "the", "with", "from",
];

fn capitalised(lower: &str) -> String {
    let mut chars = lower.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// One word of a course name; `edge` is the first or last word.
fn case_word(word: &str, edge: bool) -> String {
    let lower = word.to_lowercase();
    if let Some(known) = SHORT_FORMS.iter().find(|k| k.eq_ignore_ascii_case(word)) {
        return (*known).to_string();
    }
    if JOINING_WORDS.contains(&lower.as_str()) {
        return if edge { capitalised(&lower) } else { lower };
    }
    // Two letters or fewer are short forms (OS, AI) or numerals (II, IV);
    // longer ones have no vowel (HTML).
    let no_vowel = lower
        .chars()
        .all(|c| c.is_ascii_alphabetic() && !"aeiouy".contains(c));
    if word.chars().count() < 3 || no_vowel || matches!(lower.as_str(), "iii" | "vii" | "viii") {
        return word.to_uppercase();
    }
    capitalised(&lower)
}

/// Puts a portal course name ("DESIGN AND ANALYSIS OF ALGORITHMS") in normal
/// case ("Design and Analysis of Algorithms").
pub fn title_case(name: &str) -> String {
    let text = normalize_text(name);
    let in_word = |c: char| c.is_alphanumeric() || c == '\'' || c == '\u{2019}';
    // Runs of word characters, and the punctuation and spaces between them.
    let mut runs: Vec<(bool, String)> = Vec::new();
    for c in text.chars() {
        match runs.last_mut() {
            Some((word, run)) if *word == in_word(c) => run.push(c),
            _ => runs.push((in_word(c), c.to_string())),
        }
    }
    let first = runs.iter().position(|(word, _)| *word);
    let last = runs.iter().rposition(|(word, _)| *word);
    runs.iter()
        .enumerate()
        .map(|(i, (word, run))| {
            if *word {
                case_word(run, Some(i) == first || Some(i) == last)
            } else {
                run.clone()
            }
        })
        .collect()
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

/// One-line, length-capped course note (whitespace collapsed); `None`
/// (empty) means "remove the note".
pub fn sanitize_note(raw: &str) -> Option<String> {
    let line = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let capped: String = line.chars().take(COURSE_NOTE_MAX_LEN).collect();
    let capped = capped.trim_end().to_owned();
    (!capped.is_empty()).then_some(capped)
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
    }

    #[test]
    fn course_names_read_like_names() {
        for (portal, shown) in [
            (
                "DESIGN AND ANALYSIS OF ALGORITHMS",
                "Design and Analysis of Algorithms",
            ),
            ("THE INTERNET OF THINGS", "The Internet of Things"),
            (
                "ENGINEERING MATHEMATICS - III",
                "Engineering Mathematics - III",
            ),
            ("ENGINEERING PHYSICS II", "Engineering Physics II"),
            ("VLSI DESIGN LABORATORY", "VLSI Design Laboratory"),
            ("IOT AND AI", "IoT and AI"),
            ("AN INTRODUCTION TO DSA", "An Introduction to DSA"),
            ("PHP, HTML AND DBMS LAB", "PHP, HTML and DBMS Lab"),
            (
                "OBJECT-ORIENTED PROGRAMMING (C++)",
                "Object-Oriented Programming (C++)",
            ),
            ("Women's Studies", "Women's Studies"),
            ("", ""),
        ] {
            assert_eq!(title_case(portal), shown);
            assert_eq!(title_case(shown), shown);
        }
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
