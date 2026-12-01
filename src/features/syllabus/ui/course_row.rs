//! One course: `ListRow` title = course name, subtitle = code, leading
//! `Badge` Theory/Lab when known, trailing offline badge.

use dioxus::prelude::*;

use crate::features::syllabus::model::SyllabusRow;

/// Trailing element by status: Ready → "Offline" (Success tone, pin icon
/// when pinned); NotDownloaded → download icon button; Downloading →
/// `ProgressRing`; UpdateAvailable → "Update" (Info); Failed → Retry;
/// Unavailable → disabled row "Not on portal".
#[component]
pub fn CourseRow(
    row: SyllabusRow,
    on_open: EventHandler<()>,
    on_download: EventHandler<()>,
) -> Element {
    todo!()
}
