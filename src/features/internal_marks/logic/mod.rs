//! Pure internal-marks math. No IO, no signals, no UI.

pub mod changes; // toast text and "new" badges from change events
pub mod cia_plan; // score needed on the next mid-term
pub mod end_sem; // end-sem marks needed per grade
pub mod lookup; // internal mark /50 by course code (used by the CGPA calculator)
pub mod parse; // sastrakit rows -> CourseMarks
pub mod totals; // internal total formula
pub mod what_if; // predicted total from hypothetical marks
