//! Personal note editor for one date.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Button, Sheet, TextField};

use crate::features::academic_calendar::model::LocalDate;

/// `Sheet { Center, title: date }` with a multi-line field ("Add a note…"),
/// Save and Delete (shown when a note exists). Saving blank deletes.
#[component]
pub fn NoteSheet(
    date: LocalDate,
    initial: Option<String>,
    on_save: EventHandler<(LocalDate, String)>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
