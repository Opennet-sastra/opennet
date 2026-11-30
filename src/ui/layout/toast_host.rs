//! Toast queue context + the overlay that renders it.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Queued toast.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastMsg {
    pub id: u64,
    pub message: String,
    pub tone: Tone,
}

/// Handle returned by `use_toast`.
#[derive(Clone, Copy, PartialEq)]
pub struct ToastHandle {
    queue: Signal<Vec<ToastMsg>>,
}

impl ToastHandle {
    /// Enqueues a message; auto-dismissed after `DURATION_MS`.
    pub fn show(&self, message: impl Into<String>, tone: Tone) {
        todo!()
    }
    /// Removes a toast early (tap).
    pub fn dismiss(&self, id: u64) {
        todo!()
    }
}

/// Visible time per toast.
pub const DURATION_MS: u64 = 2_500;

/// Returns the toast handle from context.
pub fn use_toast() -> ToastHandle {
    todo!()
}

/// Renders the newest toast above the tab bar (one at a time, `aria-live=polite`).
#[component]
pub fn ToastHost() -> Element {
    todo!()
}
