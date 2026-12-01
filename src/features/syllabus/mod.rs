//! Course syllabus: one PDF per registered course, kept on the device so it
//! opens fully offline. Design: `docs/features/syllabus.md`.
//!
//! Layering: `model` (plain data) <- `logic` (pure: matching, status,
//! download/eviction planning, integrity checks) <- `storage` (interim
//! on-disk blob store + manifest; moves into sastrakit) <- `service` (facade
//! over sastrakit + storage) <- `state` (Dioxus signals + actions) <- `ui`.

pub mod logic;
pub mod model;
pub mod service;
pub mod state;
pub mod storage;
pub mod ui;

pub use state::{use_syllabus, use_syllabus_provider, SyllabusState};
pub use ui::screen::SyllabusScreen;
pub use ui::storage_section::SyllabusStorageSection;
pub use ui::viewer::SyllabusViewerScreen;
