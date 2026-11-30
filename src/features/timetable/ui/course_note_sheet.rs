//! Sheet to edit a per-course note (e.g. faculty cabin). Saved locally.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, Sheet, TextField};

/// Single text field with a length counter; saves on "Done", not per key.
#[component]
pub fn CourseNoteSheet(
    course_code: String,
    course_name: String,
    initial: String,
    on_save: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
