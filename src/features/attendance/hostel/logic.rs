//! Pure hostel-log helpers.

use super::model::{HostelLogEntry, HostelStatus, MonthCounts, MonthGroup};

/// Maps a portal label ("P", "Present", "A", "Absent", "Permission", ...) to a status.
pub fn parse_status(label: &str) -> HostelStatus {
    match label.trim().to_ascii_lowercase().as_str() {
        "p" | "present" => HostelStatus::Present,
        "a" | "absent" => HostelStatus::Absent,
        l if l.starts_with("perm") || l.contains("leave") || l.contains("outing") => {
            HostelStatus::Permission
        }
        _ => HostelStatus::Other,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_portal_labels() {
        assert_eq!(parse_status(" Present "), HostelStatus::Present);
        assert_eq!(parse_status("A"), HostelStatus::Absent);
        assert_eq!(parse_status("Permission"), HostelStatus::Permission);
        assert_eq!(parse_status("On Leave"), HostelStatus::Permission);
        assert_eq!(parse_status("OUT"), HostelStatus::Other);
    }
}
