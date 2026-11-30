//! Non-data states: no track chosen, loading, failed, stale banner.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Banner, Button, EmptyState, Skeleton};

use crate::features::academic_calendar::service::CalendarError;

/// First run: "Choose your programme" + button opening the track sheet.
#[component]
pub fn NeedsTrack(on_pick: EventHandler<()>) -> Element {
    todo!()
}

/// Grid-shaped skeleton (header row + 5 week rows) and two detail rows.
#[component]
pub fn CalendarLoading() -> Element {
    todo!()
}

/// No cache and the fetch failed: message per error kind + Retry.
#[component]
pub fn CalendarFailed(error: CalendarError, on_retry: EventHandler<()>) -> Element {
    todo!()
}

/// Cached data shown but refresh failed: Warning banner with last update.
#[component]
pub fn StaleBanner(error: CalendarError, fetched_at: i64) -> Element {
    todo!()
}
