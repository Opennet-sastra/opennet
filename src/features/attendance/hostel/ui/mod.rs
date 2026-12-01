//! Hostel attendance UI.

pub mod details_header; // hostel name / room / mess card
pub mod log_row; // one check-in row
pub mod month_section; // month header + rows
pub mod screen; // HostelAttendanceScreen

pub use screen::HostelAttendanceScreen;

// Current working views (raw portal data), used until `screen` is implemented.
pub mod portal_view;
pub use portal_view::HostelView;
