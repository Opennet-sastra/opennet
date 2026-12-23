//! Month title with prev/next buttons and the Month/Agenda toggle.

use dioxus::prelude::*;

use crate::features::academic_calendar::logic::format::month_title;
use crate::features::academic_calendar::model::MonthCursor;
use crate::features::academic_calendar::state::BodyMode;
use crate::ui::primitives::TabsVariant;
use crate::ui::{
    Align, Axis, Button, ButtonVariant, IconName, Stack, TabItem, Tabs, Text, TextVariant,
};

fn mode_key(mode: BodyMode) -> &'static str {
    match mode {
        BodyMode::Month => "month",
        BodyMode::Agenda => "agenda",
    }
}

/// "January 2027" between Back/ChevronRight icon buttons; below it a
/// `Tabs { Pill }` switching Month / Agenda, and "Today".
#[component]
pub fn MonthNav(
    cursor: MonthCursor,
    mode: BodyMode,
    on_shift: EventHandler<i32>,
    on_mode: EventHandler<BodyMode>,
    on_today: EventHandler<()>,
) -> Element {
    let items = vec![
        TabItem {
            key: mode_key(BodyMode::Month).into(),
            label: "Month".into(),
        },
        TabItem {
            key: mode_key(BodyMode::Agenda).into(),
            label: "Agenda".into(),
        },
    ];
    rsx! {
        Stack { gap: crate::ui::Space::Md,
            Stack { axis: Axis::Horizontal, align: Align::Between,
                Button {
                    icon: IconName::Back,
                    aria_label: "Previous month",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_shift.call(-1),
                }
                Text { variant: TextVariant::Heading, "{month_title(cursor)}" }
                Button {
                    icon: IconName::ChevronRight,
                    aria_label: "Next month",
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_shift.call(1),
                }
            }
            Stack { axis: Axis::Horizontal, gap: crate::ui::Space::Sm, align: Align::Center, wrap: true,
                div { style: "flex:1 1 11em;min-width:0",
                    Tabs {
                        items,
                        selected: mode_key(mode).to_string(),
                        variant: TabsVariant::Pill,
                        equal_width: true,
                        onchange: move |key: String| {
                            on_mode.call(if key == "agenda" { BodyMode::Agenda } else { BodyMode::Month });
                        },
                    }
                }
                Button {
                    label: "Today",
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| on_today.call(()),
                }
            }
        }
    }
}
