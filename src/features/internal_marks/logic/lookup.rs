//! Internal mark per course code for other features (CGPA calculator hint).

use std::collections::{HashMap, HashSet};

use super::totals::{rounded, INTERNAL_MAX};
use crate::features::internal_marks::model::CourseMarks;

/// code -> rounded internal out of 50, only for courses whose total max is exactly 50.
/// Duplicate codes are kept only when they round to the same value.
pub fn by_code(courses: &[CourseMarks]) -> HashMap<String, u8> {
    let mut out: HashMap<String, u8> = HashMap::new();
    let mut conflicted: HashSet<String> = HashSet::new();
    for c in courses.iter().filter(|c| c.total.max == INTERNAL_MAX) {
        let v = rounded(c.total);
        match out.get(&c.code) {
            Some(existing) if *existing != v => {
                conflicted.insert(c.code.clone());
            }
            _ => {
                out.insert(c.code.clone(), v);
            }
        }
    }
    out.retain(|k, _| !conflicted.contains(k));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::internal_marks::model::{CourseKind, InternalTotal};

    fn course(code: &str, scored: f32, max: f32) -> CourseMarks {
        CourseMarks {
            code: code.into(),
            name: code.into(),
            kind: CourseKind::Theory,
            components: vec![],
            total: InternalTotal {
                scored,
                max,
                complete: true,
            },
        }
    }

    #[test]
    fn keeps_only_full_max_and_consistent_duplicates() {
        let m = by_code(&[
            course("A1", 37.6, 50.0),
            course("B1", 20.0, 30.0),
            course("C1", 40.0, 50.0),
            course("C1", 41.0, 50.0),
            course("D1", 40.2, 50.0),
            course("D1", 39.6, 50.0),
        ]);
        assert_eq!(m.get("A1"), Some(&38));
        assert!(!m.contains_key("B1"));
        assert!(!m.contains_key("C1"));
        assert_eq!(m.get("D1"), Some(&40));
    }
}
