//! Settings: data-driven sections and rows, shown on the Account, Themes,
//! Notifications and Developer tools screens.

pub mod model;
pub mod service;
pub mod state;
pub mod theme_choice;
pub mod ui;

pub use ui::{AccountScreen, DevToolsScreen, FirstTheme, NotificationsScreen, ThemesScreen};
