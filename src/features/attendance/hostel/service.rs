//! IO for hostel attendance.

use super::model::{HostelDetails, HostelLogEntry};
use crate::features::attendance::model::LocalDate;
use crate::features::attendance::service::AttendanceError;

/// Hostel details from sastrakit (`Sastrakit::hostel`); None for day scholars.
pub fn details_from_portal(data: &sastrakit::Sastrakit) -> Option<HostelDetails> {
    data.hostel().ok().flatten()
}

/// Fetches the hostel check-in log (current semester) when the hostel
/// attendance screen opens. Not part of any general sync: it is the slowest
/// portal page (see `auth::service::ON_OPEN_ONLY`). On a failed fetch the
/// previously stored log is returned, if there is one.
pub async fn fetch_log(
    session: &sastrakit::Sastrakit,
) -> Result<Vec<HostelLogEntry>, AttendanceError> {
    let report = crate::core::sync_worker::sync(
        session,
        sastrakit::SyncOptions::only([sastrakit::Resource::HostelLogs]),
    )
    .await;
    let rows = session.hostel_logs().unwrap_or_default();
    if let Err(e) = report {
        if rows.is_empty() {
            return Err(AttendanceError::Network(e.to_string()));
        }
    }
    Ok(entries_from_rows(rows))
}

/// The log as last stored by sastrakit (no network); empty if never fetched.
pub fn stored_log(session: &sastrakit::Sastrakit) -> Vec<HostelLogEntry> {
    entries_from_rows(session.hostel_logs().unwrap_or_default())
}

fn entries_from_rows(rows: Vec<sastrakit::HostelLogView>) -> Vec<HostelLogEntry> {
    use chrono::{Datelike, Timelike};
    rows.into_iter()
        .map(|r| HostelLogEntry {
            date: LocalDate {
                year: r.log_date.year(),
                #[allow(clippy::cast_possible_truncation)] // 1..=12, 1..=31
                month: r.log_date.month() as u8,
                #[allow(clippy::cast_possible_truncation)]
                day: r.log_date.day() as u8,
            },
            log_time: r
                .log_time
                .map(|t| format!("{:02}:{:02}", t.hour(), t.minute()))
                .unwrap_or_default(),
            status: super::logic::parse_status(&r.direction),
            raw_status: r.direction,
        })
        .collect()
}

/// Cached log for instant/offline display. sastrakit's own store is the cache
/// (see `stored_log`), so there is no separate app-side copy.
pub fn load_cached_log() -> Option<Vec<HostelLogEntry>> {
    None
}

/// Caches the log after a successful fetch. sastrakit stores it itself during
/// `fetch_log`, so there is nothing to persist here.
pub fn save_cached_log(_entries: &[HostelLogEntry]) {}
