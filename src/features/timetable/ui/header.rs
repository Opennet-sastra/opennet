//! Day/Friends switch under the title bar.

use dioxus::prelude::*;

use crate::features::timetable::model::ViewMode;
use crate::ui::{TabItem, Tabs, TabsVariant};

/// Day/Friends toggle: `Tabs` (`Pill`, `equal_width`). The title and the round
/// actions live in the screen's `TopBar`.
#[component]
pub fn TimetableHeader(view: ViewMode, on_view: EventHandler<ViewMode>) -> Element {
    let items = vec![
        TabItem {
            key: "day".into(),
            label: "Day".into(),
        },
        TabItem {
            key: "friends".into(),
            label: "Friends".into(),
        },
    ];
    let selected = match view {
        ViewMode::Day => "day",
        ViewMode::Friends => "friends",
    };
    rsx! {
        Tabs {
            items,
            selected: selected.to_string(),
            variant: TabsVariant::Pill,
            equal_width: true,
            onchange: move |key: String| {
                on_view.call(if key == "friends" { ViewMode::Friends } else { ViewMode::Day });
            },
        }
    }
}
