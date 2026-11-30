//! Pure CGPA math. No IO, no signals, no UI. Every function is unit-testable.

pub mod attempts; // parse portal rows, pick the attempt that counts per course
pub mod calculator; // evaluate the SGPA calculator rows
pub mod combinations; // grade combinations that reach a target SGPA
pub mod distribution; // grade histogram
pub mod gpa; // SGPA, CGPA, credit totals, snapshot assembly
pub mod grade; // grade <-> points
pub mod planner; // projected CGPA, required SGPA
