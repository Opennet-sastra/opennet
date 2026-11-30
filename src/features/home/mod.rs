//! Home dashboard: read-only summary of other features plus quick links.
//! See docs/features/home.md. Not yet wired into main.rs.

pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use ui::HomeScreen;
