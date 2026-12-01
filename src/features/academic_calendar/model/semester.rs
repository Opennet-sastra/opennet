//! Semester bounds published explicitly in Supabase (never inferred).

use super::LocalDate;

/// Odd (Jul–Dec) or even (Jan–Jun) semester.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Term {
    Odd,
    Even,
}

/// Inclusive date range of instruction. Replaces
/// `attendance::bunk_planner::model::SemesterBounds` (see doc: consumers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemesterBounds {
    pub start: LocalDate,
    pub end: LocalDate,
}

/// One semester of a track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Semester {
    /// "2026-27".
    pub academic_year: String,
    pub term: Term,
    /// First and last instructional day.
    pub instruction: SemesterBounds,
    /// End-semester exam window, if published.
    pub exams: Option<SemesterBounds>,
}
