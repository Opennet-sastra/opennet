//! Month agenda: events in date order.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Card, EmptyState, ListRow};

use crate::features::academic_calendar::model::{AgendaItem, LocalDate};

/// `Card { padded: false }` of `AgendaRow`s; `EmptyState` "Nothing in this
/// month" when empty. Tapping a row selects its date and returns to Month.
#[component]
pub fn AgendaList(items: Vec<AgendaItem>, on_open: EventHandler<LocalDate>) -> Element {
    todo!()
}

/// `ListRow { title, subtitle: date range, value: "in 3 days" / "Today" /
/// "Ongoing", trailing: category Badge }`; past rows muted.
#[component]
pub fn AgendaRow(item: AgendaItem, on_open: EventHandler<LocalDate>) -> Element {
    todo!()
}
