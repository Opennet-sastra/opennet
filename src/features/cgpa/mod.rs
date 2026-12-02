//! CGPA feature: semester GPA history, CGPA, grade distribution, an SGPA
//! calculator for the running semester and a target planner.
//! See `docs/features/cgpa.md`.
//!
//! Layering: `model` (plain data) <- `logic` (pure math, no IO, no UI)
//! <- `service` (reads sastrakit `grades` + `semester_results`, local calculator draft)
//! <- `state` (signals) <- `ui`.

pub mod logic; // grade points, SGPA/CGPA, attempts, planner, combinations, distribution
pub mod model; // grades, course attempts, semester results, planner types
pub mod service; // adapts sastrakit grades/gpa/course history; calculator draft IO
pub mod state; // reactive screen state shared through Dioxus context
pub mod ui; // screen + sections
