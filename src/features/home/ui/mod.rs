//! Home UI: the screen plus one component per widget. Built on `crate::ui` primitives.

mod attendance_card;
mod footer;
mod greeting;
mod header;
mod promo_banner;
mod quick_links;
mod screen;
mod stat_tiles;
mod ticker;
mod today_classes;

pub use screen::HomeScreen;
