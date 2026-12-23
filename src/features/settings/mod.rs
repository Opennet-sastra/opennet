//! Settings: data-driven sections and rows, shown on the Account, Themes,
//! Notifications and Developer tools screens.

pub mod model;
pub mod service;
pub mod state;
pub mod theme_draft;
pub mod ui;

pub use ui::{AccountScreen, DevToolsScreen, NotificationsScreen, ThemesScreen};
