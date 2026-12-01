//! Root timetable screen: provides state, picks the body for the current
//! load state and view mode, and hosts the open sheet.

use dioxus::prelude::*;

/// Timetable tab. Layout: header, now banner, day tabs (day view only),
/// day note, then `DayView` or `WeekView`; sheets render on top.
#[component]
pub fn TimetableScreen() -> Element {
    // Gets `SyncService` from context, builds `TimetableService`,
    // calls `use_timetable_provider`, then renders per `LoadState`.
    todo!()
}

/// Renders whichever sheet `state.sheet` holds (or nothing).
#[component]
fn ActiveSheet() -> Element {
    todo!()
}
