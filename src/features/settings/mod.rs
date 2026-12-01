//! Settings: data-driven list of sections and rows (theme, account, prefs,
//! storage, about). See docs/features/settings.md. Not yet wired into main.rs.

pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use ui::SettingsScreen;
