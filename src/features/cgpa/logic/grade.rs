//! Grade scale: parsing and grade points.

use crate::features::cgpa::model::grade::PICKABLE;
use crate::features::cgpa::model::Grade;

/// Parse portal text ("S", "A+", "a", "Ab", " B ") into a grade; unknown text -> `Grade::Other`.
pub fn parse_grade(raw: &str) -> Grade {
    let text = raw.trim();
    match text.to_uppercase().as_str() {
        "S" => Grade::S,
        "A+" => Grade::APlus,
        "A" => Grade::A,
        "B" => Grade::B,
        "C" => Grade::C,
        "D" => Grade::D,
        "F" => Grade::F,
        "AB" | "ABSENT" => Grade::Absent,
        _ => Grade::Other(text.to_owned()),
    }
}

/// Portal spelling of a grade ("A+", "Ab").
pub fn label(grade: &Grade) -> &str {
    match grade {
        Grade::S => "S",
        Grade::APlus => "A+",
        Grade::A => "A",
        Grade::B => "B",
        Grade::C => "C",
        Grade::D => "D",
        Grade::F => "F",
        Grade::Absent => "Ab",
        Grade::Other(text) => text,
    }
}

/// Grade points: S10 A+9 A8 B7 C6 D5 F0 Ab0; `None` for `Other` (not GPA-bearing).
pub fn points(grade: &Grade) -> Option<u8> {
    match grade {
        Grade::S => Some(10),
        Grade::APlus => Some(9),
        Grade::A => Some(8),
        Grade::B => Some(7),
        Grade::C => Some(6),
        Grade::D => Some(5),
        Grade::F | Grade::Absent => Some(0),
        Grade::Other(_) => None,
    }
}

/// True for S..=D (aggregate >= 50%).
pub fn is_pass(grade: &Grade) -> bool {
    matches!(
        grade,
        Grade::S | Grade::APlus | Grade::A | Grade::B | Grade::C | Grade::D
    )
}

/// True for F and Absent (course must be re-attempted).
pub fn is_arrear(grade: &Grade) -> bool {
    matches!(grade, Grade::F | Grade::Absent)
}

/// Next better / worse grade on the pickable scale (used by the combination search).
pub fn step(grade: &Grade, better: bool) -> Option<Grade> {
    let index = PICKABLE.iter().position(|g| g == grade)?;
    // PICKABLE is best first, so "better" moves towards index 0.
    let next = if better {
        index.checked_sub(1)?
    } else {
        index + 1
    };
    PICKABLE.get(next).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::cgpa::model::grade::GRADE_ORDER;

    #[test]
    fn parses_case_insensitively_and_trims() {
        assert_eq!(parse_grade("S"), Grade::S);
        assert_eq!(parse_grade(" a+ "), Grade::APlus);
        assert_eq!(parse_grade("a"), Grade::A);
        assert_eq!(parse_grade("b"), Grade::B);
        assert_eq!(parse_grade("C"), Grade::C);
        assert_eq!(parse_grade("d"), Grade::D);
        assert_eq!(parse_grade("f"), Grade::F);
    }

    #[test]
    fn absent_spellings() {
        assert_eq!(parse_grade("Ab"), Grade::Absent);
        assert_eq!(parse_grade("AB"), Grade::Absent);
        assert_eq!(parse_grade(" ab "), Grade::Absent);
    }

    #[test]
    fn unknown_text_is_other_and_keeps_text() {
        assert_eq!(parse_grade("RA"), Grade::Other("RA".into()));
        assert_eq!(parse_grade(" w "), Grade::Other("w".into()));
        assert_eq!(parse_grade(""), Grade::Other(String::new()));
        // There is no E grade.
        assert_eq!(parse_grade("E"), Grade::Other("E".into()));
    }

    #[test]
    fn labels_round_trip() {
        for g in GRADE_ORDER {
            assert_eq!(parse_grade(label(&g)), g);
        }
        assert_eq!(label(&Grade::Other("RA".into())), "RA");
    }

    #[test]
    fn points_follow_the_scale() {
        let pts: Vec<_> = GRADE_ORDER.iter().map(points).collect();
        assert_eq!(
            pts,
            [10, 9, 8, 7, 6, 5, 0, 0].map(Some).to_vec(),
            "S A+ A B C D F Ab"
        );
        assert_eq!(points(&Grade::Other("W".into())), None);
    }

    #[test]
    fn pass_and_arrear_are_disjoint() {
        for g in GRADE_ORDER {
            assert_ne!(is_pass(&g), is_arrear(&g), "{g:?}");
        }
        assert!(is_pass(&Grade::D));
        assert!(is_arrear(&Grade::F));
        assert!(is_arrear(&Grade::Absent));
        let other = Grade::Other("W".into());
        assert!(!is_pass(&other) && !is_arrear(&other));
    }

    #[test]
    fn step_moves_along_the_pickable_scale() {
        assert_eq!(step(&Grade::A, true), Some(Grade::APlus));
        assert_eq!(step(&Grade::A, false), Some(Grade::B));
        assert_eq!(step(&Grade::S, true), None);
        assert_eq!(step(&Grade::D, false), Some(Grade::F));
        assert_eq!(step(&Grade::F, false), None);
        assert_eq!(step(&Grade::F, true), Some(Grade::D));
        assert_eq!(step(&Grade::Absent, true), None);
        assert_eq!(step(&Grade::Other("W".into()), false), None);
    }
}
