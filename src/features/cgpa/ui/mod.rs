//! CGPA UI: the screen plus one component per section. Built on `crate::ui` primitives.

mod arrears_notice;
mod calculator;
mod calculator_row;
mod combination_table;
mod grade_distribution;
mod hero;
mod planner;
mod screen;
mod semester_sheet;
mod semester_timeline;
mod sgpa_trend;

pub use screen::CgpaScreen;

// Current working views (raw portal data), used until `screen` is implemented.
mod courses_view;
mod portal_view;
pub use courses_view::CoursesView;
pub use portal_view::GradesView;
