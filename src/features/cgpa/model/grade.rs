//! Letter grade scale used on the portal result page.

/// One letter grade as printed by the portal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Grade {
    S,     // 10 points
    APlus, // 9 points ("A+")
    A,     // 8 points
    B,     // 7 points
    C,     // 6 points
    D,     // 5 points
    F,     // 0 points (per user spec), arrear: aggregate < 50%
    /// "Ab" / "AB": absent for the end-semester exam; an arrear, 0 points.
    Absent,
    /// Anything else the portal prints (withheld, pass/fail-only, blank).
    /// Never counted in GPA; surfaced so it is not silently dropped.
    Other(String),
}

/// Display order, best first (also the order of the distribution chart and pickers).
pub const GRADE_ORDER: [Grade; 8] = [
    Grade::S,
    Grade::APlus,
    Grade::A,
    Grade::B,
    Grade::C,
    Grade::D,
    Grade::F,
    Grade::Absent,
];

/// Grades a user may pick in the calculator / planner (no Absent, no Other).
pub const PICKABLE: [Grade; 7] = [
    Grade::S,
    Grade::APlus,
    Grade::A,
    Grade::B,
    Grade::C,
    Grade::D,
    Grade::F,
];
