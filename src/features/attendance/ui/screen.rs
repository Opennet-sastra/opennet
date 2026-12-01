//! Attendance tab root.

use dioxus::prelude::*;

/// Layout: banners -> SummaryCard -> BunkCard -> ViewModeToggle ->
/// CourseList | DayList; ActionMenu floating; sheets mounted on demand.
/// States: Loading (Skeleton cards), Ready, Refreshing (content + spinner),
/// Failed with no cache (EmptyState + Retry), empty portal list (EmptyState).
#[component]
pub fn AttendanceScreen() -> Element {
    todo!()
}
