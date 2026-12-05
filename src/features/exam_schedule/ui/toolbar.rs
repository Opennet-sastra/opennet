//! Upcoming / Past switch above the timeline.

use dioxus::prelude::*;

use crate::features::exam_schedule::state::use_exam_schedule;
use crate::ui::{TabItem, Tabs, TabsVariant};

/// Pill tabs with counts; selecting "Past" sets `show_past`.
#[component]
pub fn ExamToolbar() -> Element {
    let (state, derived) = use_exam_schedule();
    let mut show_past = state.show_past;
    let past = (derived.past_count)();
    let upcoming = state.exams.read().len().saturating_sub(past);
    let items = vec![
        TabItem {
            key: "upcoming".to_string(),
            label: format!("Upcoming ({upcoming})"),
        },
        TabItem {
            key: "past".to_string(),
            label: format!("Past ({past})"),
        },
    ];
    rsx! {
        Tabs {
            items,
            selected: if show_past() { "past" } else { "upcoming" },
            variant: TabsVariant::Pill,
            equal_width: true,
            onchange: move |key: String| show_past.set(key == "past"),
        }
    }
}
