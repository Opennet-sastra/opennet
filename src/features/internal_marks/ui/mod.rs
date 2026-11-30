//! Internal-marks UI: the screen plus one component per section.

mod breakdown_row;
mod cia_planner;
mod course_card;
mod empty;
mod grade_targets;
mod screen;
mod what_if;

pub use screen::InternalMarksScreen;

// Current working views (raw portal data), used until `screen` is implemented.
mod portal_view;
pub use portal_view::MarksView;
