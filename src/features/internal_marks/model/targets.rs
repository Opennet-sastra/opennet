//! Targets derived from an internal total.

/// Minimum overall percentage for a grade (internal /50 + end-sem /100 halved).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradeThreshold {
    pub grade: &'static str, // "S", "A+", ...
    pub min_total: f32,      // out of 100
}

/// Official grading: S>=91, A+>=86, A>=75, B>=66, C>=55, D>=50, else F.
pub const THRESHOLDS: [GradeThreshold; 6] = [
    GradeThreshold {
        grade: "S",
        min_total: 91.0,
    },
    GradeThreshold {
        grade: "A+",
        min_total: 86.0,
    },
    GradeThreshold {
        grade: "A",
        min_total: 75.0,
    },
    GradeThreshold {
        grade: "B",
        min_total: 66.0,
    },
    GradeThreshold {
        grade: "C",
        min_total: 55.0,
    },
    GradeThreshold {
        grade: "D",
        min_total: 50.0,
    },
];

/// End-semester mark (out of 100) needed for one grade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndSemTarget {
    pub grade: &'static str,
    pub required: u8,     // clamped to 0..=100
    pub attainable: bool, // raw requirement <= 100
    pub secured: bool,    // raw requirement <= 0 (no separate end-sem minimum)
}

/// Answer of the next-CIA planner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NextCia {
    Achieved,           // target internal already reached
    Need { paper: u8 }, // score needed on the next mid-term paper, out of 50
    Unreachable,        // even 50/50 on the next paper is not enough
    NoneLeft,           // all mid-terms written; nothing to plan
}

/// What-if inputs for missing components (paper marks out of 50, assignment raw).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct WhatIf {
    pub missing_papers: Vec<u8>, // one per not-yet-entered mid-term, out of 50
    pub assignment: Option<f32>, // only when the portal has no assignment mark yet
}
