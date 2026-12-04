//! One date cell in the month grid.

use dioxus::prelude::*;

use super::tone::{category_tone, day_kind_tone};
use crate::features::academic_calendar::logic::format::{month_name, weekday_name};
use crate::features::academic_calendar::model::{DayCell, DayKind, LocalDate};
use crate::features::timetable::logic::weekday_short;
use crate::ui::Tone;

/// Screen-reader text: "14 January, holiday, has a note".
fn aria_label(cell: &DayCell) -> String {
    let mut label = format!("{} {}", cell.date.day, month_name(cell.date.month));
    if cell.is_today {
        label.push_str(", today");
    }
    match cell.kind {
        Some(DayKind::Holiday) => label.push_str(", holiday"),
        Some(DayKind::NoClasses) => label.push_str(", no classes"),
        Some(DayKind::Instructional) => label.push_str(", classes"),
        None => {}
    }
    if let Some(day) = cell.swapped_to {
        label.push_str(&format!(", follows {}", weekday_name(day)));
    }
    if cell.has_note {
        label.push_str(", has a note");
    }
    label
}

/// Day number, tinted by `kind` (holiday / no classes via `tone`);
/// ring for today, filled for selected; tiny "Wed" caption on a Saturday
/// swap; up to 3 category dots; note dot. Out-of-month cells are muted.
/// Accessible label: "14 January, holiday".
#[component]
pub fn DayCellView(cell: DayCell, on_select: EventHandler<LocalDate>) -> Element {
    let mut class = String::from("cal-day ui-press");
    if !cell.in_month {
        class.push_str(" cal-day--out");
    }
    if let Some(kind) = cell.kind {
        let tone = day_kind_tone(kind);
        if tone != Tone::Neutral {
            class.push_str(" cal-day--");
            class.push_str(tone.class());
        }
    }
    if cell.is_today {
        class.push_str(" cal-day--today");
    }
    if cell.is_selected {
        class.push_str(" cal-day--selected");
    }
    let label = aria_label(&cell);
    let date = cell.date;
    rsx! {
        button {
            class,
            "aria-label": "{label}",
            "aria-pressed": if cell.is_selected { "true" } else { "false" },
            "aria-current": if cell.is_today { "date" },
            onclick: move |_| on_select.call(date),
            if let Some(day) = cell.swapped_to {
                span { class: "cal-day__swap", "{weekday_short(day)}" }
            }
            span { class: "cal-day__num", "{cell.date.day}" }
            if !cell.markers.is_empty() || cell.has_note {
                span { class: "cal-day__dots",
                    for category in cell.markers.iter() {
                        span {
                            key: "{category:?}",
                            class: "cal-dot",
                            style: "background:{category_tone(*category).var()}",
                        }
                    }
                    if cell.has_note {
                        span { class: "cal-dot cal-dot--note" }
                    }
                }
            }
        }
    }
}
