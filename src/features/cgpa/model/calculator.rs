//! SGPA calculator for the running semester (user-entered expected grades).

use super::grade::Grade;

/// Where a calculator row came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowSource {
    Registered, // current-semester course from sastrakit; name/code read-only
    Manual,     // user-added row; everything editable
}

/// One course in the calculator.
#[derive(Clone, Debug, PartialEq)]
pub struct CalcRow {
    pub id: u64,
    pub code: Option<String>,
    pub name: String,
    pub credits: Option<u32>,        // None = unknown; user must enter it
    pub credits_editable: bool,      // true when sastrakit gave no credits
    pub grade: Option<Grade>,        // expected grade, None until picked
    pub included: bool,              // user can exclude e.g. a minor / audit course
    pub source: RowSource,
    pub internal_out_of_50: Option<u8>, // hint from the internal-marks feature
}

/// Outcome of evaluating the calculator.
#[derive(Clone, Debug, PartialEq)]
pub enum CalcOutcome {
    /// An included row has no credits.
    MissingCredits { row_ids: Vec<u64> },
    /// An included row has no grade.
    MissingGrades { row_ids: Vec<u64> },
    Ready {
        sgpa: f32,
        credits: u32,
        projected_cgpa: f32, // equals sgpa when there is no history
    },
}
