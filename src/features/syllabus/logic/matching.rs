//! Matching the portal's syllabus index to the user's registered courses.

use crate::features::syllabus::model::{Course, CourseKind, RemoteSyllabus, SyllabusKey};

/// Decodes the HTML entities the portal emits (`&amp;` ...).
fn decode_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest.find(';').filter(|&end| end <= 8).and_then(|end| {
            let ch = match &rest[1..end] {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                num => num.strip_prefix('#').and_then(|n| {
                    let code = match n.strip_prefix(['x', 'X']) {
                        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                        None => n.parse().ok()?,
                    };
                    char::from_u32(code)
                }),
            };
            ch.map(|c| (c, end))
        });
        match decoded {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Decodes HTML entities (`&amp;` ...), collapses whitespace, upper-cases.
/// Used for keys and for name-based matching only, never for display.
pub fn normalize_title(raw: &str) -> String {
    decode_entities(raw)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase()
}

/// `SyllabusKey` from a course code when present, else from the title.
pub fn key_for(course_code: Option<&str>, title: &str) -> SyllabusKey {
    match course_code.map(str::trim).filter(|c| !c.is_empty()) {
        Some(code) => SyllabusKey(code.to_uppercase()),
        None => SyllabusKey(format!("title:{}", normalize_title(title))),
    }
}

/// Pairs each current course with its index row: by code first, then by
/// normalised name. Index rows matching no course are returned separately
/// (still listed, so nothing the portal offers is hidden).
pub fn match_courses(
    courses: &[Course],
    index: &[RemoteSyllabus],
) -> (Vec<(Course, Option<RemoteSyllabus>)>, Vec<RemoteSyllabus>) {
    let mut taken = vec![false; index.len()];
    let mut matched: Vec<Option<usize>> = vec![None; courses.len()];

    // Pass 1: by code. Pass 2: by normalised name. A row is used at most once.
    for by_code in [true, false] {
        for (ci, course) in courses.iter().enumerate() {
            if matched[ci].is_some() {
                continue;
            }
            let name = normalize_title(&course.name);
            let found = index.iter().enumerate().position(|(ri, r)| {
                !taken[ri]
                    && if by_code {
                        r.course_code
                            .as_deref()
                            .is_some_and(|c| c.trim().eq_ignore_ascii_case(course.code.trim()))
                    } else {
                        !name.is_empty() && normalize_title(&r.title) == name
                    }
            });
            if let Some(ri) = found {
                taken[ri] = true;
                matched[ci] = Some(ri);
            }
        }
    }

    let pairs = courses
        .iter()
        .zip(&matched)
        .map(|(c, m)| (c.clone(), m.map(|ri| index[ri].clone())))
        .collect();
    let rest = index
        .iter()
        .zip(&taken)
        .filter(|(_, t)| !**t)
        .map(|(r, _)| r.clone())
        .collect();
    (pairs, rest)
}

/// Theory/Lab for the badge, from data other features already have
/// (marks/timetable), keyed by course code. `None` when unknown — do not
/// guess from words in the title.
pub fn kind_for(code: &str, known: &[(String, CourseKind)]) -> Option<CourseKind> {
    known
        .iter()
        .find(|(c, _)| c.trim().eq_ignore_ascii_case(code.trim()))
        .map(|(_, k)| *k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::syllabus::model::RemoteRev;

    fn course(code: &str, name: &str) -> Course {
        Course {
            code: code.into(),
            name: name.into(),
            ..Course::default()
        }
    }

    fn remote(code: Option<&str>, title: &str) -> RemoteSyllabus {
        RemoteSyllabus {
            key: key_for(code, title),
            course_code: code.map(Into::into),
            title: title.into(),
            url: "https://x/attachment/1".into(),
            rev: RemoteRev::default(),
        }
    }

    #[test]
    fn normalises_entities_spaces_and_case() {
        assert_eq!(normalize_title("  Data  &amp; Algo\t"), "DATA & ALGO");
        assert_eq!(
            normalize_title("A &#38; B &unknown; C"),
            "A & B &UNKNOWN; C"
        );
        assert_eq!(normalize_title("R&D"), "R&D");
    }

    #[test]
    fn key_prefers_code() {
        assert_eq!(key_for(Some("cs301"), "x").0, "CS301");
        assert_eq!(key_for(None, "Data &amp; Algo").0, "title:DATA & ALGO");
        assert_eq!(key_for(Some("  "), "T").0, "title:T");
    }

    #[test]
    fn matches_by_code_then_name_and_keeps_extras() {
        let courses = [
            course("CS301", "DBMS"),
            course("CS302", "Operating Systems"),
        ];
        let index = [
            remote(Some("cs301"), "Database Management"),
            remote(None, "operating  systems"),
            remote(None, "Spare"),
        ];
        let (pairs, rest) = match_courses(&courses, &index);
        assert_eq!(
            pairs[0].1.as_ref().map(|r| r.title.as_str()),
            Some("Database Management")
        );
        assert_eq!(
            pairs[1].1.as_ref().map(|r| r.title.as_str()),
            Some("operating  systems")
        );
        assert_eq!(rest.len(), 1);
        assert_eq!(rest[0].title, "Spare");
    }

    #[test]
    fn never_matches_one_row_twice() {
        let courses = [course("A", "Same"), course("B", "Same")];
        let index = [remote(None, "Same")];
        let (pairs, rest) = match_courses(&courses, &index);
        assert!(pairs[0].1.is_some());
        assert!(pairs[1].1.is_none());
        assert!(rest.is_empty());
    }

    #[test]
    fn kind_lookup() {
        let known = vec![("CS305".to_string(), CourseKind::Lab)];
        assert_eq!(kind_for("cs305", &known), Some(CourseKind::Lab));
        assert_eq!(kind_for("CS999", &known), None);
    }
}
