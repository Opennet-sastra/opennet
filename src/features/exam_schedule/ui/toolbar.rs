//! Above-table controls: group-by `Tabs` (Pills: Date | Type | None) and a
//! "Show past (n)" `Chip`. Sorting lives on the column headers.

use dioxus::prelude::*;

use crate::features::exam_schedule::model::GroupBy;
use crate::features::exam_schedule::state::use_exam_schedule;
use crate::ui::{Chip, Space, Stack, TabItem, Tabs, TabsVariant};

fn key_of(by: GroupBy) -> &'static str {
    match by {
        GroupBy::Date => "date",
        GroupBy::Kind => "kind",
        GroupBy::None => "none",
    }
}

fn group_from_key(key: &str) -> GroupBy {
    match key {
        "kind" => GroupBy::Kind,
        "none" => GroupBy::None,
        _ => GroupBy::Date,
    }
}

/// Group-by + past toggle.
#[component]
pub fn ExamToolbar() -> Element {
    let (state, derived) = use_exam_schedule();
    let mut group_by = state.group_by;
    let mut show_past = state.show_past;
    let past = (derived.past_count)();
    let items = [
        (GroupBy::Date, "Date"),
        (GroupBy::Kind, "Type"),
        (GroupBy::None, "None"),
    ]
    .map(|(by, label)| TabItem {
        key: key_of(by).to_string(),
        label: label.to_string(),
    })
    .to_vec();

    rsx! {
        Stack { gap: Space::Sm,
            Tabs {
                items,
                selected: key_of(group_by()),
                variant: TabsVariant::Pill,
                equal_width: true,
                onchange: move |key: String| group_by.set(group_from_key(&key)),
            }
            Chip {
                label: format!("Show past ({past})"),
                selected: show_past(),
                onclick: move |_| show_past.toggle(),
            }
        }
    }
}
