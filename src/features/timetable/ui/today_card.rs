//! Compact "Today" card for the home screen: now/next class and the rest
//! of today's classes. Reuses `logic` via the same memos as the screen.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::Card;

/// Self-contained card (needs the timetable provider above it or builds
/// its own read-only state). Hidden on no-class days; tap opens the tab.
#[component]
pub fn TodayCard(on_open: EventHandler<()>) -> Element {
    todo!()
}
