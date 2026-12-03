//! Home dashboard: read-only summary of other features plus quick links.
//! See docs/features/home.md. `HomeScreen` is wired to the Home tab.

pub mod logic;
pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use ui::HomeScreen;
