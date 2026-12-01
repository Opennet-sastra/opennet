//! TopBar for the calendar: title, track subtitle, actions.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, IconName, TopBar};

/// `TopBar { title: "Academic calendar", subtitle: track label or
/// "Updating…", back }` with actions: Search, Today, Settings (track picker).
#[component]
pub fn CalendarHeader(
    track_label: Option<String>,
    refreshing: bool,
    on_search: EventHandler<()>,
    on_today: EventHandler<()>,
    on_pick_track: EventHandler<()>,
) -> Element {
    todo!()
}
