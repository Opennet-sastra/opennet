//! Reads marks sastrakit already holds and listens to its change reports.
//! Per user spec the app never fetches, retries, persists or diffs portal data;
//! sastrakit's sync engine does, and reports what changed (see "Needs from sastrakit").

use sastrakit_legacy::PortalData;

use super::model::{CourseMarks, MarksChange};

/// Courses from cached `PortalData.marks` (`logic::parse::group`). Cheap; call from a memo.
pub fn courses(_portal: &PortalData) -> Vec<CourseMarks> {
    todo!()
}

/// Subscription to sastrakit's marks change feed; unsubscribes on drop.
pub struct ChangeSubscription {
    _private: (),
}

/// Register `on_change` for sastrakit's per-source change report for marks.
/// Called after each background sync with the changed components only; never for the
/// first-ever sync (sastrakit treats it as the baseline). Wraps the sastrakit API
/// requested under "Needs from sastrakit"; until it exists this is a no-op.
pub fn subscribe_changes(_on_change: impl FnMut(Vec<MarksChange>) + 'static) -> ChangeSubscription {
    todo!()
}

/// Load locally stored what-if inputs per course code (user edits stay in the app).
pub fn load_what_if() -> std::collections::HashMap<String, super::model::WhatIf> {
    todo!()
}

/// Persist what-if inputs (debounced by the caller).
pub fn save_what_if(_inputs: &std::collections::HashMap<String, super::model::WhatIf>) {
    todo!()
}
