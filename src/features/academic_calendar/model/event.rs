//! Labelled events (single day or a window) shown in the month/agenda views.

use super::LocalDate;

/// Supabase `calendar_events.id`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EventId(pub i64);

/// Which exam an exam event is. Structured in the schema, never parsed
/// from the title.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExamKind {
    Cia1,
    Cia2,
    Cia3,
    Lab,
    EndSemester,
    Arrear,
    Other,
}

/// Event category; drives colour (via `Tone`), legend and filters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventCategory {
    Exam(ExamKind),
    Holiday,
    /// Cultural / technical fest.
    Fest,
    /// Fee or registration last dates.
    Deadline,
    /// Reopening, semester start, schedule / result releases.
    Academic,
    /// Anything else worth listing.
    Notice,
}

/// A calendar event. Single-day events have `starts_on == ends_on`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarEvent {
    pub id: EventId,
    pub title: String,
    pub category: EventCategory,
    pub starts_on: LocalDate,
    pub ends_on: LocalDate,
    pub note: Option<String>,
}
