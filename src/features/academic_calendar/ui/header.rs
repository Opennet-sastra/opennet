//! TopBar for the calendar: title, track subtitle, actions.

use dioxus::prelude::*;

use crate::ui::{Button, ButtonVariant, IconName, TopBar};

/// `TopBar { title: "Academic calendar", subtitle: track label or
/// "Updating…", back }` with actions: Search, Today, Settings (track picker),
/// and Info (legend) when `on_legend` is given.
#[component]
pub fn CalendarHeader(
    track_label: Option<String>,
    refreshing: bool,
    on_search: EventHandler<()>,
    on_today: EventHandler<()>,
    on_pick_track: EventHandler<()>,
    on_legend: Option<EventHandler<()>>,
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
                    icon: IconName::Calendar,
                    aria_label: "Today",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_today.call(()),
                }
                if let Some(on_legend) = on_legend {
                    Button {
                        icon: IconName::Info,
                        aria_label: "Legend",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| on_legend.call(()),
                    }
                }
                Button {
                    icon: IconName::Settings,
                    aria_label: "Choose programme",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_pick_track.call(()),
                }
            },
        }
    }
}
