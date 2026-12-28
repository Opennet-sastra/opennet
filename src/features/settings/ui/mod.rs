//! Settings UI: a screen each for Account, Themes, Notifications and Developer
//! tools, a generic row, and a file per section for anything beyond the
//! generic row patterns.

mod account;
pub(crate) mod campus_check;
mod confirm;
mod dev_tools;
pub(crate) mod first_theme;
mod notifications;
mod row;
mod screens;
mod sign_out;
pub(crate) mod theme_picker;
pub(crate) mod themes_screen;

pub use first_theme::FirstTheme;
pub use screens::{AccountScreen, DevToolsScreen, NotificationsScreen, ThemesScreen};
