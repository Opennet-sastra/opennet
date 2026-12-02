//! Hostel attendance types. Hostel details reuse `sastrakit_legacy::HostelDetails`.

pub use sastrakit_legacy::HostelDetails;

use crate::features::attendance::model::LocalDate;

/// Normalised status of one log entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostelStatus {
    Present,
    Absent,
    Permission, // approved leave/outing; NOT an absence
    Other,      // unknown label, shown verbatim in neutral tone
}

/// One row of the hostel log. MISSING FROM SASTRAKIT.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostelLogEntry {
    pub date: LocalDate,
    pub log_time: String, // as shown by the portal, e.g. "21:42"
    pub status: HostelStatus,
    pub raw_status: String, // portal label for display
}

/// Entries of one month, newest first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonthGroup {
    pub year: u16,
    pub month: u8,
    pub entries: Vec<HostelLogEntry>,
}

/// Month-level counts shown in the section header.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MonthCounts {
    pub present: u32,
    pub absent: u32,
    pub permission: u32,
}
