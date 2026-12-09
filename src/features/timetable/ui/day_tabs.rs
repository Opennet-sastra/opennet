//! Mon–Sat chips for the day view; marks today and the selected day.

use dioxus::prelude::*;

use crate::features::timetable::logic::weekday_short;
use crate::features::timetable::model::{Weekday, TEACHING_DAYS};
use crate::ui::{TabItem, Tabs, TabsVariant};

/// Day selector built on `Tabs` (`Pill`). `today` is `None` when the
/// displayed week is not the current week (no "today" dot then).
#[component]
pub fn DayTabs(
    selected: Weekday,
    today: Option<Weekday>,
    on_select: EventHandler<Weekday>,
) -> Element {
    let items: Vec<TabItem> = TEACHING_DAYS
        .iter()
        .map(|&d| TabItem {
            key: weekday_short(d).into(),
            label: weekday_short(d).into(),
        })
        .collect();
    rsx! {
        Tabs {
            items,
            selected: weekday_short(selected).to_string(),
            highlight: today.map(|d| weekday_short(d).to_string()),
            variant: TabsVariant::Pill,
            equal_width: true,
            onchange: move |key: String| {
                if let Some(d) = TEACHING_DAYS.iter().find(|d| weekday_short(**d) == key) {
                    on_select.call(*d);
                }
            },
        }
    }
}
