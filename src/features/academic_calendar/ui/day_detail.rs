//! Card under the grid for the selected date.

use dioxus::prelude::*;

use super::tone::{category_label, category_tone};
use crate::features::academic_calendar::logic::format::{day_status, day_title, range_label};
use crate::features::academic_calendar::model::{CalendarEvent, DayEntry, LocalDate};
use crate::ui::{
    Badge, Button, ButtonVariant, Card, ListRow, Section, Space, Stack, Text, TextVariant,
};

/// Section titled with the full date ("Thu, 14 January"). Rows: day status
/// ("Classes · follows Wednesday", "Holiday — Pongal", "No data"), each
/// event (`Badge` by category, window dates), then the personal note with
/// an Add/Edit button opening the note sheet.
#[component]
pub fn DayDetail(
    date: LocalDate,
    entry: Option<DayEntry>,
    events: Vec<CalendarEvent>,
    note: Option<String>,
    on_edit_note: EventHandler<LocalDate>,
) -> Element {
    let status = day_status(date, entry.as_ref());
    let has_note = note.is_some();
    let note_text = match &note {
        Some(text) => format!("Note: {text}"),
        None => "Note: none".to_string(),
    };
    rsx! {
        Section { title: day_title(date),
            Card {
                Stack { gap: Space::Md,
                    Stack { gap: Space::Xs,
                        span { class: "ui-text", style: "font:var(--type-row)", "{status}" }
                        Text { variant: TextVariant::Caption, "{note_text}" }
                    }
                    Button {
                        label: if has_note { "Edit note" } else { "Add note" },
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| on_edit_note.call(date),
                    }
                }
            }
            if !events.is_empty() {
                Card { padded: false,
                    for event in events {
                        ListRow {
                            key: "{event.id.0}",
                            title: event.title.clone(),
                            subtitle: range_label(event.starts_on, event.ends_on),
                            trailing: rsx! {
                                Badge {
                                    label: category_label(event.category),
                                    tone: category_tone(event.category),
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}
