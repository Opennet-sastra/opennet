//! Course syllabus PDFs and the curriculum browser.
//!
//! sastrakit downloads each course's syllabus once (after a real Courses
//! sync, only for course codes it has not stored) and keeps the bytes in its
//! database. The app only reads them back: `service` (sastrakit reads, the
//! file handed to the viewer) <- `ui`.

pub mod service;
pub mod ui;

pub use ui::viewer::SyllabusViewerScreen;
