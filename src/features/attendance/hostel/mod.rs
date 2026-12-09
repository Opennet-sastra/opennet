//! Hostel attendance: the hostel check-in log (date, log time, status),
//! grouped by month, with the student's hostel details on top. Opened from Home.

pub mod logic; // status tone, month grouping, sorting
pub mod model; // HostelLogEntry, MonthGroup
pub mod service; // fetch log (missing from sastrakit) + hostel details (sastrakit)
pub mod state; // screen signals
pub mod ui; // screen + sections
