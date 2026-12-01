//! Date heading for day-grouped content.

use dioxus::prelude::*;

/// "Tue, 3 Dec" (bold) + optional relative tag ("Today" Badge) + optional
/// `note` line ("Follows Monday order", "Holiday · Pongal") + optional right
/// `summary` ("5/7 present").
/// - `title`: pre-formatted date text (formatting is feature logic).
/// - `today`: show the "Today" badge and primary accent.
/// - `note`, `summary`.
/// - `sticky`: stick under the TopBar (inside `GroupedList`).
/// - `onclick`: e.g. open the day-order sheet.
#[component]
pub fn DateHeader(
    title: String,
    #[props(default)] today: bool,
    note: Option<String>,
    summary: Option<String>,
    #[props(default)] sticky: bool,
    onclick: Option<EventHandler<()>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
