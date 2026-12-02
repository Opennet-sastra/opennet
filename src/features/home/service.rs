//! Pure aggregation: turns cached portal/public data into a `HomeSummary`.
//! Requirement: no I/O here; widgets never fetch. Timetable and fees come from
//! their own features once they exist (sastrakit has no fields for them yet).

use sastrakit_legacy::{AttendanceRecord, PortalData, PublicData};

use super::model::{
    AttendanceSummary, ClassSlot, Greeting, HomePrefs, HomeSummary, QuickLink, StatTiles,
    TickerItem, Today, TodayInfo,
};

/// Build the whole dashboard in one pass from cached data.
pub fn build_summary(
    _portal: &PortalData,
    _public: &PublicData,
    _prefs: HomePrefs,
    _today: Today,
) -> HomeSummary {
    todo!()
}

/// Greeting from the student profile, if logged in.
pub fn greeting(_portal: &PortalData) -> Option<Greeting> {
    todo!()
}

/// Sum per-course attendance into overall totals; `None` when there are no records.
pub fn attendance_summary(_records: &[AttendanceRecord]) -> Option<AttendanceSummary> {
    todo!()
}

/// Resolve today's status and effective day order (holiday, exam, Saturday swap) from the calendar.
pub fn today_info(_public: &PublicData, _today: Today) -> TodayInfo {
    todo!()
}

/// Today's subject periods with per-hour marks; empty when `info.day_order` is `None`.
pub fn todays_classes(_portal: &PortalData, _info: &TodayInfo, _today: Today) -> Vec<ClassSlot> {
    todo!()
}

/// Values for the CGPA / Today / Fee tiles.
pub fn stat_tiles(_portal: &PortalData, _prefs: HomePrefs, _info: &TodayInfo) -> StatTiles {
    todo!()
}

/// Quick-link tiles; hostel links only for hostellers, CGPA/calendar only on wide layouts.
pub fn quick_links(_is_hosteller: bool, _wide: bool) -> Vec<QuickLink> {
    todo!()
}

/// Ticker lines from the public site's academic updates and news.
pub fn ticker_items(_public: &PublicData) -> Vec<TickerItem> {
    todo!()
}
