//! Reactive state, provided once via context. Derived values are memos over
//! pure `logic` calls; "today" comes from a day-ticking signal.

use dioxus::prelude::*;

use super::model::{Exam, ExamGroup, ExamHint, ExamRow, GroupBy, LocalDate, SortDir, SortKey};
use super::service::ExamScheduleError;

/// Load lifecycle.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum LoadState {
    #[default]
    Loading,                    // nothing in sastrakit yet -> skeleton table
    Ready,
    Failed(ExamScheduleError),  // nothing to show -> error empty state
}

/// Source signals.
#[derive(Clone, Copy)]
pub struct ExamScheduleState {
    pub exams: Signal<Vec<Exam>>,
    pub load: Signal<LoadState>,
    pub stale_error: Signal<Option<ExamScheduleError>>, // refresh failed, rows shown
    pub today: Signal<LocalDate>,                       // updated at local midnight
    pub group_by: Signal<GroupBy>,                      // remembered per device
    pub sort: Signal<(SortKey, SortDir)>,
    pub show_past: Signal<bool>,                        // past rows collapsed by default
}

/// Derived values.
#[derive(Clone, Copy)]
pub struct ExamScheduleDerived {
    pub rows: Memo<Vec<ExamRow>>,     // logic::build_rows
    pub groups: Memo<Vec<ExamGroup>>, // sorted + grouped (+ past filtered)
    pub hint: Memo<ExamHint>,         // logic::exam_hint
    pub past_count: Memo<usize>,
}

/// Creates signals, reads sastrakit, subscribes to updates (toasting
/// `logic::change_toast`), registers the "exams" refresh key.
pub fn use_exam_schedule_provider() -> (ExamScheduleState, ExamScheduleDerived) {
    todo!()
}

/// Reads the provided state from context.
pub fn use_exam_schedule() -> (ExamScheduleState, ExamScheduleDerived) {
    todo!()
}

/// Home "Today" tile: exam today / next exam. Read-only memo.
pub fn use_exam_hint() -> Memo<ExamHint> {
    todo!()
}

/// Pull-to-refresh: asks sastrakit for priority refresh; sets `stale_error` on failure.
pub async fn refresh(state: ExamScheduleState) {
    todo!()
}
