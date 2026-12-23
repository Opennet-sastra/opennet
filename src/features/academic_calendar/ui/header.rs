//! TopBar for the calendar: title, track subtitle, actions.

use dioxus::prelude::*;

use crate::ui::{Button, ButtonVariant, IconName, TopBar};

/// `TopBar { title: "Academic calendar", subtitle: track label or
/// "Updating…", back }` with actions: Search and More options (programme and
/// legend).
#[component]
pub fn CalendarHeader(
    track_label: Option<String>,
    refreshing: bool,
    on_search: EventHandler<()>,
    on_menu: EventHandler<()>,
) -> Element {
    let subtitle = if refreshing {
        Some("Updating…".to_string())
    } else {
        track_label
    };
    rsx! {
        TopBar {
            title: "Academic calendar",
            subtitle,
            back: true,
            actions: rsx! {
                Button {
                    icon: IconName::Search,
                    aria_label: "Search",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_search.call(()),
                }
                Button {
                    icon: IconName::More,
                    aria_label: "More options",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_menu.call(()),
                }
            },
        }
    }
}
