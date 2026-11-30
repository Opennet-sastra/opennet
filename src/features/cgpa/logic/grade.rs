//! Grade scale: parsing and grade points.

use crate::features::cgpa::model::Grade;

/// Parse portal text ("S", "A+", "a", "Ab", " B ") into a grade; unknown text -> `Grade::Other`.
pub fn parse_grade(_raw: &str) -> Grade {
    todo!()
}

/// Portal spelling of a grade ("A+", "Ab").
pub fn label(_grade: &Grade) -> &str {
    todo!()
}

/// Grade points: S10 A+9 A8 B7 C6 D5 F0 Ab0; `None` for `Other` (not GPA-bearing).
pub fn points(_grade: &Grade) -> Option<u8> {
    todo!()
}

/// True for S..=D (aggregate >= 50%).
pub fn is_pass(_grade: &Grade) -> bool {
    todo!()
}

/// True for F and Absent (course must be re-attempted).
pub fn is_arrear(_grade: &Grade) -> bool {
    todo!()
}

/// Next better / worse grade on the pickable scale (used by the combination search).
pub fn step(_grade: &Grade, _better: bool) -> Option<Grade> {
    todo!()
}
