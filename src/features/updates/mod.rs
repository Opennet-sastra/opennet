//! Public-site announcements (academic updates, news and events), read from
//! sastrakit's local store. Layering: `service` (sastrakit reads, pure
//! helpers) <- `ui`.

pub mod service;
pub mod ui;

pub use ui::screen::UpdatesScreen;
