//! This semester's registered courses, read from sastrakit's local store.
//! Layering: `service` (sastrakit reads) <- `ui`.

pub mod service;
pub mod ui;

pub use ui::screen::CoursesScreen;
