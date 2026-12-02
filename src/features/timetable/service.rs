//! IO for the timetable: portal data via sastrakit, local persistence of
//! the cached snapshot and user edits, calendar day orders, and platform
//! notifications. No UI and no time logic here.

use sastrakit_legacy::{DomainError, SyncService};

use super::model::{CalendarDay, Reminder, Timetable, UserEdits};

/// Errors surfaced to the timetable state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimetableError {
    /// sastrakit cannot scrape the timetable yet (see doc: data sources).
    NotSupportedYet,
    /// Portal session expired; user must log in again.
    SessionExpired,
    /// Network unreachable / portal down; cached data stays visible.
    Offline,
    /// Portal page changed or returned garbage; never show partial data.
    Parse(String),
    /// Local read/write failed.
    Storage(String),
}

impl From<DomainError> for TimetableError {
    /// Maps sastrakit errors to user-facing categories.
    fn from(err: DomainError) -> Self {
        todo!()
    }
}

/// Thin facade over sastrakit + local storage for this feature.
#[derive(Clone)]
pub struct TimetableService {
    sync: SyncService,
}

impl TimetableService {
    /// Wraps the app-wide `SyncService` (shared via Dioxus context).
    pub fn new(sync: SyncService) -> Self {
        todo!()
    }

    /// Last stored snapshot of the user's own timetable, if any. Rejects a
    /// snapshot whose semester differs from the profile's current semester.
    pub fn cached(&self) -> Option<Timetable> {
        todo!()
    }

    /// Fetches a fresh timetable from the portal, normalises it and stores
    /// it. An empty result never overwrites a non-empty cached snapshot.
    pub async fn refresh(&self) -> Result<Timetable, TimetableError> {
        todo!()
    }

    /// Loads user edits (lab days, overrides, day orders, notes, reminders).
    pub fn load_edits(&self) -> UserEdits {
        todo!()
    }

    /// Persists user edits atomically (write temp + rename).
    pub fn save_edits(&self, edits: &UserEdits) -> Result<(), TimetableError> {
        todo!()
    }

    /// Dated day orders from the academic calendar source (holidays,
    /// exam days, Saturday working orders). Empty until a source exists.
    pub fn calendar_days(&self) -> Vec<CalendarDay> {
        todo!()
    }

    /// Replaces all scheduled class reminders with `reminders`.
    /// No-op (Ok) on platforms without local notifications.
    pub fn schedule_reminders(&self, reminders: &[Reminder]) -> Result<(), TimetableError> {
        todo!()
    }

    /// Cancels every class reminder this feature scheduled.
    pub fn cancel_reminders(&self) -> Result<(), TimetableError> {
        todo!()
    }
}

/// Reads the device's local date/time (the only clock access in the feature).
pub fn local_now() -> super::model::LocalDateTime {
    todo!()
}
