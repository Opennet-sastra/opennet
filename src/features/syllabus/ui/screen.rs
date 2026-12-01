//! Course syllabus list: my current courses, then any other portal rows.

use dioxus::prelude::*;

/// `Screen` + `TopBar` ("Syllabus"), `AsyncView` over `LoadState`
/// (Skeleton rows / EmptyState "No syllabus listed"), then a `Section` of
/// `CourseRow`s. Tapping a ready row navigates to the viewer; offline taps
/// on a missing file toast "Not downloaded yet".
#[component]
pub fn SyllabusScreen() -> Element {
    todo!()
}
