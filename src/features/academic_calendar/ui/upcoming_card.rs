//! Home widget: what's next on the calendar.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Card, ListRow, Section, Text};

/// Reads `use_calendar()` + today, renders `logic::upcoming_summary`:
/// next holiday, next exam, "N working days left", up to 3 events.
/// Tap opens the calendar screen. Renders nothing without a calendar.
#[component]
pub fn UpcomingCard() -> Element {
    todo!()
}
