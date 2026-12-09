//! Personal note editor for one date.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::day_title;
use crate::features::academic_calendar::model::LocalDate;
use crate::ui::primitives::SheetPlacement;
use crate::ui::{Button, ButtonVariant, Sheet, TextField};

/// `Sheet { Center, title: date }` with a field ("Add a note…"),
/// Save and Delete (shown when a note exists). Saving blank deletes.
#[component]
pub fn NoteSheet(
    date: LocalDate,
    initial: Option<String>,
    on_save: EventHandler<(LocalDate, String)>,
    on_close: EventHandler<()>,
) -> Element {
    let has_note = initial.is_some();
    let mut text = use_signal(|| initial.clone().unwrap_or_default());
    let footer = rsx! {
        if has_note {
            Button {
                label: "Delete",
                variant: ButtonVariant::Danger,
                onclick: move |_| on_save.call((date, String::new())),
            }
        }
        Button {
            label: "Save",
            onclick: move |_| on_save.call((date, text())),
        }
    };
    rsx! {
        Sheet {
            open: true,
            placement: SheetPlacement::Center,
            title: day_title(date),
            on_close,
            footer,
            TextField {
                placeholder: "Add a note…",
                value: text(),
                oninput: move |v: String| text.set(v),
                onsubmit: move |()| on_save.call((date, text())),
            }
        }
    }
}
