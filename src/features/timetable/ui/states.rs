//! Non-data states: loading skeleton, empty, error, not-supported, no-class day.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, EmptyState, Skeleton};

use crate::features::timetable::model::NoClassReason;
use crate::features::timetable::service::TimetableError;

/// Skeleton of ~5 card rows while the first load runs.
#[component]
pub fn TimetableLoading() -> Element {
    todo!()
}

/// Portal returned no timetable for this semester.
#[component]
pub fn TimetableEmpty(on_retry: EventHandler<()>) -> Element {
    todo!()
}

/// Error with nothing cached: message per error kind + retry / re-login.
#[component]
pub fn TimetableFailed(error: TimetableError, on_retry: EventHandler<()>) -> Element {
    todo!()
}

/// Inline banner when a refresh failed but cached data is shown.
#[component]
pub fn StaleBanner(error: TimetableError, fetched_at: i64) -> Element {
    todo!()
}

/// Empty day: "Holiday — Pongal", "No classes on Sunday", or
/// "Saturday schedule unknown" with a button to set it.
#[component]
pub fn NoClassesDay(reason: Option<NoClassReason>, on_set_order: EventHandler<()>) -> Element {
    todo!()
}
