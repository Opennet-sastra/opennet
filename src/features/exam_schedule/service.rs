//! IO edge: reads exams from sastrakit storage and subscribes to its update
//! events. Per user spec this service never fetches, caches or schedules
//! refreshes itself; sastrakit owns all of that.

use super::model::{Exam, ExamChange};

/// Error surfaced to the UI (maps to banner / empty-state copy).
#[derive(Clone, Debug, PartialEq)]
pub enum ExamScheduleError {
    NoSession,       // sastrakit has no session -> "Log in" banner
    Network(String), // last sastrakit refresh failed; cached rows still shown
    Parse(String),   // portal markup changed
}

/// One update pushed by sastrakit for the exams slice.
#[derive(Clone, Debug, PartialEq)]
pub struct ExamUpdate {
    pub exams: Vec<Exam>,
    pub changes: Vec<ExamChange>, // empty on first load
    pub fetched_at_unix: Option<i64>,
}

/// Current exams from sastrakit storage (persisted snapshot; instant on start).
pub fn read_exams(sync: &sastrakit_legacy::SyncService, lab_codes: &[String]) -> Vec<Exam> {
    todo!()
}

/// Subscribes to sastrakit exam updates; `on_update` runs on the UI thread.
/// MISSING FROM SASTRAKIT: needs a change stream (e.g. `Storage::subscribe`
/// emitting per-slice events with diffs). Until then: re-read after each
/// `SyncService::refresh` and use `logic::diff`.
pub fn subscribe(
    sync: &sastrakit_legacy::SyncService,
    on_update: impl Fn(Result<ExamUpdate, ExamScheduleError>) + 'static,
) -> Subscription {
    todo!()
}

/// Asks sastrakit to bump exams to the front of its refresh queue
/// (pull-to-refresh). MISSING FROM SASTRAKIT: priority hint; interim = `refresh()`.
pub async fn request_refresh(sync: &sastrakit_legacy::SyncService) -> Result<(), ExamScheduleError> {
    todo!()
}

/// Drop handle; unsubscribes on drop.
pub struct Subscription {
    _private: (),
}
