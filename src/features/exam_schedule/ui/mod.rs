//! Exam schedule UI. Built from `crate::ui` pieces and `crate::ui::DataTable`;
//! components read `state::use_exam_schedule()` instead of prop-drilling.

pub mod banners; // stale / session-expired notices
pub mod cells; // date, time, course, countdown cell renderers
pub mod columns; // DataTable column definitions + responsive rules
pub mod next_card; // "Next exam" summary above the table
pub mod screen; // ExamScheduleScreen
pub mod table; // DataTable wiring: groups, sticky headers, row tones
pub mod toolbar; // group-by tabs + "Show past (n)" toggle

pub use screen::ExamScheduleScreen;

// Current working views (raw portal data), used until `screen` is implemented.
pub mod portal_view;
pub use portal_view::ExamsView;
