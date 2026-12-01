//! Full-track event search.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Sheet, TextField};

use crate::features::academic_calendar::model::{AgendaItem, LocalDate};

/// `Sheet { Bottom, title: "Search" }` with a `TextField` ("Search events
/// or dates") and `AgendaRow`s from `logic::search`. Picking a row closes
/// the sheet and selects that date.
#[component]
pub fn SearchSheet(
    query: String,
    results: Vec<AgendaItem>,
    on_query: EventHandler<String>,
    on_pick: EventHandler<LocalDate>,
    on_close: EventHandler<()>,
) -> Element {
    todo!()
}
