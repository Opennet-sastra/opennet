//! Month agenda: events in date order.

use dioxus::prelude::*;

use super::tone::{category_label, category_tone};
use crate::features::academic_calendar::logic::format::{distance_label, range_label};
use crate::features::academic_calendar::model::{AgendaItem, LocalDate};
use crate::ui::{
    Align, Axis, Badge, Card, EmptyState, IconName, ListRow, Space, Stack, Text, TextVariant,
};

/// `Card { padded: false }` of `AgendaRow`s; `EmptyState` "Nothing in this
/// month" when empty. Tapping a row selects its date and returns to Month.
#[component]
pub fn AgendaList(items: Vec<AgendaItem>, on_open: EventHandler<LocalDate>) -> Element {
    if items.is_empty() {
        return rsx! {
            EmptyState {
                icon: IconName::Calendar,
                title: "Nothing in this month",
                message: "Try another month or filter.",
            }
        };
    }
    rsx! {
        Card { padded: false,
            for item in items {
                AgendaRow {
                    key: "{item.event.id.0}",
                    item: item.clone(),
                    on_open,
                }
            }
        }
    }
}

/// `ListRow { title, subtitle: date range, value: "in 3 days" / "Today" /
/// "Ongoing", trailing: category Badge }`; past rows muted.
#[component]
pub fn AgendaRow(item: AgendaItem, on_open: EventHandler<LocalDate>) -> Element {
    let event = &item.event;
    let past = !item.ongoing && item.days_away < 0;
    let date = event.starts_on;
    let initial: String = category_label(event.category).chars().take(1).collect();
    let row = rsx! {
        ListRow {
            title: event.title.clone(),
            subtitle: range_label(event.starts_on, event.ends_on),
            initial,
            trailing: rsx! {
                Stack { axis: Axis::Vertical, gap: Space::Xs, align: Align::End,
                    Text { variant: TextVariant::Caption, "{distance_label(&item)}" }
                    Badge {
                        label: category_label(event.category),
                        tone: category_tone(event.category),
                    }
                }
            },
            onclick: move |_| on_open.call(date),
        }
    };
    if past {
        rsx! {
            div { class: "cal-past", {row} }
        }
    } else {
        row
    }
}
