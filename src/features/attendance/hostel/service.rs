//! IO for hostel attendance.

use super::model::{HostelDetails, HostelLogEntry};
use crate::features::attendance::service::AttendanceError;

/// Hostel details from sastrakit (`PortalData.hostel`); None for day scholars.
pub fn details_from_portal(data: &sastrakit_legacy::PortalData) -> Option<HostelDetails> {
    todo!()
}

/// Fetches the hostel check-in log. MISSING FROM SASTRAKIT: needs a portal
/// page + `scrape_hostel_attendance` in sastrakit.
pub async fn fetch_log(
    session: &sastrakit_legacy::Session,
) -> Result<Vec<HostelLogEntry>, AttendanceError> {
    todo!()
}

/// Cached log for instant/offline display.
pub fn load_cached_log() -> Option<Vec<HostelLogEntry>> {
    todo!()
}

/// Caches the log after a successful fetch.
pub fn save_cached_log(entries: &[HostelLogEntry]) {
    todo!()
}
