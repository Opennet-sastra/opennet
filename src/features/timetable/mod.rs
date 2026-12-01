//! Timetable feature: day/week views, current/next class, free slots,
//! user edits (lab days, slot overrides, day orders, course notes) and
//! class reminders. Design: `docs/features/timetable.md`.
//!
//! Layering: `model` (plain data) <- `logic` (pure, clock passed in, unit
//! tested) <- `service` (IO: sastrakit, local persistence, notifications)
//! <- `state` (Dioxus signals + actions) <- `ui` (components only).

pub mod logic;
pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use ui::screen::TimetableScreen;
pub use ui::today_card::TodayCard;
