//! Target planner ("what do I need next semester?") types.

use super::grade::Grade;

/// Result of "if I score SGPA x over n credits, my CGPA becomes ...".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projection {
    pub cgpa: f32,
    pub total_credits: u32,
}

/// Result of "what SGPA do I need next semester to reach CGPA T?".
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RequiredSgpa {
    /// Target met even with SGPA 0 (required <= 0).
    AlreadySecured,
    /// Need at least this SGPA (0 < x <= 10).
    Need(f32),
    /// Required > 10; `best_possible` is the CGPA reached with SGPA 10.
    Unreachable { best_possible: f32 },
}

/// How a grade combination search orders the courses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombinationStrategy {
    Balanced,   // alternate heaviest / lightest course
    HeavyFirst, // high grades go to high-credit courses first
    LightFirst, // high grades go to low-credit courses first
}

/// "n courses of c credits with grade g".
#[derive(Clone, Debug, PartialEq)]
pub struct CombinationRow {
    pub credits: u32,
    pub grade: Grade,
    pub count: u32,
}

/// One way to hit a target SGPA with the actual credit mix of next semester.
#[derive(Clone, Debug, PartialEq)]
pub struct GradeCombination {
    pub rows: Vec<CombinationRow>, // credits desc, then grade best-first
    pub total_credits: u32,
    pub achieved_sgpa: f32,        // >= target, as close as the search got
}
