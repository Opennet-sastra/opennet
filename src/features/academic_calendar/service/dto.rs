//! Wire shapes of the Supabase rows (serde). Converted by `logic::parse`;
//! never used by UI or consumers.

use serde::{Deserialize, Serialize};

/// `calendars` row.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrackDto {
    pub id: String,
    pub campus: String,
    pub label: String,
    pub audience: String,
    pub first_year: bool,
    pub sort_order: i16,
}

/// `calendar_revisions` row.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RevisionDto {
    pub calendar_id: String,
    pub revision: String,
}

/// `calendar_days` row (dates as "YYYY-MM-DD").
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DayDto {
    pub date: String,
    pub kind: String,
    pub follows_weekday: Option<i16>,
    pub instructional_day_no: Option<i16>,
    pub label: Option<String>,
}

/// `calendar_events` row.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EventDto {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub exam_kind: Option<String>,
    pub starts_on: String,
    pub ends_on: String,
    pub note: Option<String>,
}

/// `calendar_semesters` row.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SemesterDto {
    pub academic_year: String,
    pub term: String,
    pub starts_on: String,
    pub ends_on: String,
    pub exams_start: Option<String>,
    pub exams_end: Option<String>,
}

/// `calendar_bundle` RPC result; also the on-disk cache body.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BundleDto {
    pub revision: String,
    pub days: Vec<DayDto>,
    pub events: Vec<EventDto>,
    pub semesters: Vec<SemesterDto>,
}
