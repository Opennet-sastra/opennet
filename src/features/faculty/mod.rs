//! Faculty directory from the public SASTRA site (no login). sastrakit does
//! not store it, so it is fetched when the screen opens and kept in memory
//! for the session. Layering: `service` (scraper call, session cache, search)
//! <- `ui`.

pub mod service;
pub mod ui;

pub use ui::screen::FacultyScreen;
