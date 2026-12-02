//! Internal marks feature: CIA components per course, internal total out of 50,
//! end-semester marks needed per grade, next-CIA planner, what-if prediction,
//! and "new marks" toasts. See `docs/features/internal-marks.md`.
//!
//! Layering: `model` <- `logic` (pure math) <- `service` (reads sastrakit
//! `Sastrakit::internal_marks` + its change feed) <- `state` (signals, toast hook) <- `ui`.

pub mod logic; // parse rows, totals, end-sem targets, CIA planner, what-if, change text
pub mod model; // components, course marks, targets, change events
pub mod service; // adapts sastrakit marks; subscribes to marks change reports
pub mod state; // screen state + `use_new_marks_toasts`
pub mod ui; // screen + sections
