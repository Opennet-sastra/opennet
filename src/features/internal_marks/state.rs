//! Reactive internal-marks state and the "new marks" toast hook.

use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;
use sastrakit_legacy::PortalData;

use super::model::{CourseMarks, WhatIf};

/// Handles the marks UI reads; `Copy` so sections can take it by value.
#[derive(Clone, Copy)]
pub struct MarksState {
    pub courses: Memo<Vec<CourseMarks>>, // recomputed when sastrakit updates `PortalData`
    pub expanded: Signal<Option<String>>, // course code with its calculators open
    pub what_if: Signal<HashMap<String, WhatIf>>,
    pub cia_target: Signal<HashMap<String, u8>>, // per-course target internal for the planner
    pub unseen: Signal<HashSet<String>>,         // course codes with new marks not yet viewed
}

/// Create screen state from the shared portal signal.
pub fn use_marks_state(_portal: ReadSignal<PortalData>) -> MarksState {
    todo!()
}

/// App-level hook (mount once under the shell, not in the screen, so toasts fire on any tab):
/// subscribes via `service::subscribe_changes`, shows `logic::changes::toast_message` with
/// `crate::ui::layout::use_toast().show(msg, Tone::Info)`, and adds codes to the shared
/// `unseen` set provided through context. Drops the subscription on unmount.
pub fn use_new_marks_toasts() -> Signal<HashSet<String>> {
    todo!()
}

/// Clear "new" badges once the marks screen has been shown.
pub fn mark_seen(_unseen: Signal<HashSet<String>>) {
    todo!()
}

/// Pull-to-refresh: ask sastrakit to sync marks now (it owns retries/priority).
pub async fn refresh() {
    todo!()
}
