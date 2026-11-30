//! Pure hostel-log helpers.

use super::model::{HostelLogEntry, HostelStatus, MonthCounts, MonthGroup};

/// Maps a portal label ("P", "Present", "A", "Absent", "Permission", ...) to a status.
pub fn parse_status(label: &str) -> HostelStatus {
    todo!()
}

/// Groups entries by (year, month), months newest first, entries newest first
/// (date then log_time), using numeric keys, not string concatenation.
pub fn group_by_month(entries: &[HostelLogEntry]) -> Vec<MonthGroup> {
    todo!()
}

/// Present / absent / permission counts for one month.
pub fn month_counts(group: &MonthGroup) -> MonthCounts {
    todo!()
}

/// "November 2026" style title.
pub fn month_title(year: u16, month: u8) -> String {
    todo!()
}
