//! Full-track event search.

use dioxus::prelude::*;

use super::agenda_list::AgendaRow;
use crate::features::academic_calendar::model::{AgendaItem, LocalDate};
use crate::ui::primitives::SheetPlacement;
use crate::ui::theme::Space;
use crate::ui::{Card, EmptyState, IconName, Sheet, Stack, TextField};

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
    rsx! {
        Sheet {
            open: true,
            placement: SheetPlacement::Bottom,
            title: "Search",
            on_close,
            Stack { gap: Space::Lg,
                TextField {
                    placeholder: "Search events or dates",
                    value: query.clone(),
                    oninput: move |v: String| on_query.call(v),
                }
                if results.is_empty() {
                    EmptyState {
                        icon: IconName::Search,
                        title: "No matches",
                        message: "Try an event name, or a date like 14 Jan.",
                    }
                } else {
                    Card { padded: false,
                        for item in results {
                            AgendaRow {
                                key: "{item.event.id.0}",
                                item: item.clone(),
                                on_open: on_pick,
                            }
                        }
                    }
                }
            }
        }
    }
}
