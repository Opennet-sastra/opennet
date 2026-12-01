//! Validates and converts Supabase rows (`service::dto`) into the model.
//! Pure: no IO. Rejects the whole bundle on structural errors so a broken
//! publish never replaces a good cache.

use crate::features::academic_calendar::model::{
    AcademicCalendar, CalendarTrack, DayKind, EventCategory, LocalDate, Weekday,
};
use crate::features::academic_calendar::service::dto::{BundleDto, TrackDto};

/// Why a server payload was rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    BadDate(String),
    UnknownEnum {
        field: &'static str,
        value: String,
    },
    /// Same date twice, ends_on < starts_on, overlapping semesters, etc.
    Inconsistent(String),
}

/// "YYYY-MM-DD" (Postgres `date`) -> `LocalDate`. No timezone involved.
pub fn parse_date(s: &str) -> Result<LocalDate, ParseError> {
    todo!()
}

/// Formats a date as "YYYY-MM-DD" (query params and cache keys).
pub fn format_date(date: LocalDate) -> String {
    todo!()
}

/// ISO weekday number 1..=5 (Mon..Fri) -> `Weekday` (`follows_weekday`).
pub fn weekday_from_iso(n: i16) -> Option<Weekday> {
    todo!()
}

/// `kind` column -> `DayKind`.
pub fn day_kind(s: &str) -> Result<DayKind, ParseError> {
    todo!()
}

/// `category` + optional `exam_kind` columns -> `EventCategory`.
pub fn event_category(
    category: &str,
    exam_kind: Option<&str>,
) -> Result<EventCategory, ParseError> {
    todo!()
}

/// One `calendars` row -> `CalendarTrack`.
pub fn track(dto: &TrackDto) -> Result<CalendarTrack, ParseError> {
    todo!()
}

/// Whole RPC bundle -> `AcademicCalendar` (sorted, indexed, validated).
pub fn bundle(
    track: CalendarTrack,
    dto: BundleDto,
    fetched_at: i64,
) -> Result<AcademicCalendar, ParseError> {
    todo!()
}
