//! Agenda filter chips.

use dioxus::prelude::*;

use super::tone::category_tone;
use crate::features::academic_calendar::model::{CalendarFilter, EventCategory};
use crate::ui::{Axis, Chip, Space, Stack, Tone};

const FILTERS: [(CalendarFilter, &str); 4] = [
    (CalendarFilter::All, "All"),
    (CalendarFilter::Holidays, "Holidays"),
    (CalendarFilter::Fests, "Fests"),
    (CalendarFilter::Deadlines, "Deadlines"),
];

fn tone_of(filter: CalendarFilter) -> Tone {
    match filter {
        CalendarFilter::All => Tone::Primary,
        CalendarFilter::Holidays => category_tone(EventCategory::Holiday),
        CalendarFilter::Fests => category_tone(EventCategory::Fest),
        CalendarFilter::Deadlines => category_tone(EventCategory::Deadline),
    }
}

/// Horizontal `Stack` of single-select `Chip`s: All · Holidays · Fests ·
/// Deadlines (`tone` per category via `tone::category_tone`).
#[component]
pub fn FilterTabs(selected: CalendarFilter, on_change: EventHandler<CalendarFilter>) -> Element {
    rsx! {
        Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
            for (filter, label) in FILTERS {
                Chip {
                    key: "{label}",
                    label,
                    selected: filter == selected,
                    tone: tone_of(filter),
                    onclick: move |_| on_change.call(filter),
                }
            }
        }
    }
}
