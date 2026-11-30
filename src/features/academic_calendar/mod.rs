//! Academic calendar: month view, agenda, filters, upcoming events and
//! personal date notes. Also the single source of truth for "day order of
//! date X", holidays and semester bounds consumed by timetable, attendance
//! and home. Design: `docs/features/academic-calendar.md`.
//!
//! Data comes from Supabase (PostgREST over HTTPS), cached locally per
//! calendar track. Not sastrakit.
//!
//! Layering: `model` (plain data) <- `logic` (pure, `today` passed in)
//! <- `service` (IO: Supabase, file cache, prefs, notes) <- `state`
//! (Dioxus signals + actions, provided app-wide) <- `ui` (components only).

pub mod logic;
pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use state::{use_calendar, use_calendar_provider, CalendarState};
pub use ui::screen::AcademicCalendarScreen;
pub use ui::upcoming_card::UpcomingCard;
