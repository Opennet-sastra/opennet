//! IO for attendance: reads sastrakit portal data, fetches what sastrakit
//! does not expose yet, and persists small per-user settings on device.

use super::model::{AttendanceSnapshot, CumulativeMonth, DayRecord, Target, ViewMode};

/// Error surfaced to the UI (maps to banner copy).
#[derive(Clone, Debug, PartialEq)]
pub enum AttendanceError {
    NoSession,       // portal session missing/expired -> show captcha/login
    Network(String), // transport failure; keep showing cached snapshot
    Parse(String),   // portal markup changed
    NotAvailable,    // portal says "details not found" (start of semester)
}

/// Builds a snapshot from an already-fetched `sastrakit_legacy::PortalData`
/// (attendance + absent_hours); `days`/`cumulative` stay empty until sastrakit grows them.
pub fn snapshot_from_portal(
    data: &sastrakit_legacy::PortalData,
    fetched_at_unix: i64,
) -> AttendanceSnapshot {
    todo!()
}

/// Fetches the hour-wise day grid. MISSING FROM SASTRAKIT: needs a
/// `scrape_hourwise_attendance` in sastrakit; until then returns Ok(vec![]).
pub async fn fetch_hourwise(
    session: &sastrakit_legacy::Session,
) -> Result<Vec<DayRecord>, AttendanceError> {
    todo!()
}

/// Fetches the monthly cumulative table. MISSING FROM SASTRAKIT.
pub async fn fetch_cumulative(
    session: &sastrakit_legacy::Session,
) -> Result<Vec<CumulativeMonth>, AttendanceError> {
    todo!()
}

/// Loads the last snapshot from on-device cache (shown instantly / offline).
pub fn load_cached_snapshot() -> Option<AttendanceSnapshot> {
    todo!()
}

/// Persists the snapshot after a successful refresh.
pub fn save_cached_snapshot(snapshot: &AttendanceSnapshot) {
    todo!()
}

/// Loads the user's target percentage (default 75).
pub fn load_target() -> Target {
    todo!()
}

/// Saves the user's target percentage (clamped to 1..=100).
pub fn save_target(target: Target) {
    todo!()
}

/// Loads the last chosen list mode.
pub fn load_view_mode() -> ViewMode {
    todo!()
}

/// Saves the chosen list mode.
pub fn save_view_mode(mode: ViewMode) {
    todo!()
}
