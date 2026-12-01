//! The cached, fully parsed calendar for one track.

use std::collections::BTreeMap;

use super::{CalendarEvent, CalendarTrack, DayEntry, LocalDate, Semester};

/// Server revision (max `updated_at` across the track's rows, RFC 3339).
/// Compared for equality only; used to skip re-downloads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision(pub String);

/// Everything known about one track. Immutable once built; replaced whole
/// on refresh so consumers never see a half-updated calendar.
#[derive(Clone, Debug, PartialEq)]
pub struct AcademicCalendar {
    pub track: CalendarTrack,
    pub revision: Revision,
    /// Unix seconds of the successful fetch.
    pub fetched_at: i64,
    /// Keyed by date for O(log n) lookup.
    pub days: BTreeMap<LocalDate, DayEntry>,
    /// Sorted by `starts_on`, then `id`.
    pub events: Vec<CalendarEvent>,
    /// Sorted by `instruction.start`, non-overlapping.
    pub semesters: Vec<Semester>,
}

/// Personal notes keyed by local date (device-only, never uploaded).
pub type DateNotes = BTreeMap<LocalDate, String>;
