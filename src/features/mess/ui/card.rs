//! Home dashboard card: the current or next meal.

use dioxus::prelude::*;

use super::meal_look::icon;
use super::mess_picker::MessPickerSheet;
use crate::features::mess::logic::{format_minutes, format_window};
use crate::features::mess::model::{MealPhase, MessCardState, MessCardView};
use crate::features::mess::state::{use_mess, use_mess_card, use_mess_ticker};
use crate::ui::theme::Space;
use crate::ui::{
    Align, Axis, Button, ButtonVariant, Card, CardVariant, Icon, IconName, Skeleton, Stack, Text,
    TextVariant, Tone,
};

/// Reads `use_mess()` + `use_mess_card`, renders one `MessCardState`:
/// `Loading` -> `Skeleton` of the same height (no layout jump);
/// `NoMessChosen` -> one-line prompt, tap opens `MessPickerSheet`;
/// `Error` -> message + retry; `Ready` -> `MealCard`.
/// Tapping a ready card calls `MessState::open_sheet(slot.date)`.
#[component]
pub fn MessCard() -> Element {
    let state = use_mess();
    let card = use_mess_card(state);
    use_mess_ticker(state);
    let mut picker = state.picker;
    let body = match card.read().clone() {
        MessCardState::Loading => rsx! {
            Card { variant: CardVariant::Tinted, Skeleton { height: 20, lines: 3 } }
        },
        MessCardState::NoMessChosen => rsx! {
            Card { variant: CardVariant::Tinted, onclick: move |_| picker.set(true),
                Stack { axis: Axis::Horizontal, align: Align::Between,
                    Stack { gap: Space::Xs,
                        Text { variant: TextVariant::Heading, "Choose your mess" }
                        Text { variant: TextVariant::Caption, "Pick a mess to see today's menu here." }
                    }
                    Icon { name: IconName::ChevronRight, size: 18, tone: Tone::Neutral }
                }
            }
        },
        MessCardState::Error(message) => rsx! {
            Card { variant: CardVariant::Tinted,
                Stack { gap: Space::Sm,
                    Text { variant: TextVariant::Heading, "Mess menu unavailable" }
                    Text { variant: TextVariant::Caption, "{message}" }
                    Stack { axis: Axis::Horizontal, gap: Space::Sm,
                        Button {
                            label: "Retry",
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| state.refresh(true),
                        }
                        Button {
                            label: "Change mess",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| picker.set(true),
                        }
                    }
                }
            }
        },
        MessCardState::Ready(view) => {
            let date = view.slot.date;
            rsx! {
                MealCard { view, onopen: move |()| state.open_sheet(date) }
            }
        }
    };
    let selected = state.active_override();
    rsx! {
        {body}
        MessPickerSheet {
            open: picker(),
            on_close: move |()| picker.set(false),
            directory: state.directory.read().clone(),
            selected,
        }
    }
}

/// Dishes on the card before "+3 more".
const SHOWN: usize = 6;

/// The meal on now or next. Reads top down: when, which meal, how long is
/// left, then the first dishes; the whole menu is one tap away.
#[component]
pub(crate) fn MealCard(view: MessCardView, onopen: EventHandler<()>) -> Element {
    let slot = view.slot.window;
    let window = format_window(&slot);
    let served = served_percent(view.phase, slot.start.0, slot.end.0);
    let when = when_line(view.phase, view.is_tomorrow, &window);
    let more = view.items.len().saturating_sub(SHOWN);
    rsx! {
        style { "{CSS}" }
        Card { variant: CardVariant::Tinted, onclick: move |_| onopen.call(()),
            div { class: "mc",
                div { class: "mc-head",
                    span { class: "mc-icon", "aria-hidden": "true",
                        Icon { name: icon(slot.kind), size: 24 }
                    }
                    div { class: "mc-name",
                        span { class: "mc-when", "{when}" }
                        span { class: "mc-meal", "{slot.kind.label()}" }
                    }
                    if let Some((time, word)) = time_left(view.phase, view.is_tomorrow) {
                        div { class: "mc-left",
                            span { class: "mc-left__time", "{time}" }
                            span { class: "mc-when", "{word}" }
                        }
                    }
                }
                if let Some(value) = served {
                    // The time left is in words above.
                    div { class: "mc-bar", "aria-hidden": "true",
                        div { style: "width:{value:.0}%" }
                    }
                }
                if view.items.is_empty() {
                    Text { variant: TextVariant::Body, muted: true, "Menu not listed" }
                } else {
                    ul { class: "mc-dishes",
                        for (i , item) in view.items.iter().take(SHOWN).enumerate() {
                            li { key: "{i}", "{item.name}" }
                        }
                    }
                }
                div { class: "mc-more",
                    span { if more > 0 { "Full menu, {more} more" } else { "Full menu" } }
                    Icon { name: IconName::ChevronRight, size: 16 }
                }
            }
        }
    }
}

/// "Now serving, until 2:00 PM", "Next, 5:30 – 6:30 PM" or "Tomorrow, …".
fn when_line(phase: MealPhase, tomorrow: bool, window: &str) -> String {
    match phase {
        MealPhase::Serving { .. } => {
            let end = window.rsplit(" – ").next().unwrap_or(window);
            format!("Now, until {end}")
        }
        MealPhase::Upcoming { .. } if tomorrow => format!("Tomorrow, {window}"),
        MealPhase::Upcoming { .. } => format!("Next, {window}"),
    }
}

/// ("25 min", "left") while served, ("40 min", "to go") within the hour before.
fn time_left(phase: MealPhase, tomorrow: bool) -> Option<(String, &'static str)> {
    match phase {
        MealPhase::Serving { minutes_left } => Some((format_minutes(minutes_left), "left")),
        MealPhase::Upcoming { minutes_until } if minutes_until <= 60 && !tomorrow => {
            Some((format_minutes(minutes_until), "to go"))
        }
        MealPhase::Upcoming { .. } => None,
    }
}

/// How much of the serving time is over, 0 to 100; `None` before it starts.
fn served_percent(phase: MealPhase, start: u16, end: u16) -> Option<f32> {
    let MealPhase::Serving { minutes_left } = phase else {
        return None;
    };
    let total = f32::from(end.saturating_sub(start));
    (total > 0.0).then(|| (100.0 - f32::from(minutes_left) / total * 100.0).clamp(0.0, 100.0))
}

const CSS: &str = "\
.mc{display:flex;flex-direction:column;gap:var(--space-md)}\
.mc-head{display:flex;flex-wrap:wrap;align-items:center;gap:var(--space-sm) var(--space-md)}\
.mc-icon{flex:none;width:48px;height:48px;border-radius:16px;display:flex;align-items:center;justify-content:center;background:var(--c-primary);color:var(--c-on-primary)}\
.mc-name{flex:1 1 7em;min-width:0;display:flex;flex-direction:column}\
.mc-when{font-size:var(--fs-sm);line-height:1.35;color:var(--c-text-secondary)}\
.mc-meal{font-size:var(--fs-title);font-weight:700;line-height:1.2;color:var(--c-text)}\
.mc-left{flex:none;display:flex;flex-direction:column;align-items:flex-end}\
.mc-left__time{font-size:var(--fs-lg);font-weight:700;line-height:1.2;color:var(--c-text)}\
.mc-bar{height:6px;border-radius:3px;overflow:hidden;background:var(--c-primary-tint)}\
.mc-bar div{height:100%;border-radius:3px;background:var(--c-primary)}\
.mc-dishes{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,8em),1fr));gap:var(--space-sm) var(--space-lg);font-size:var(--fs-row);line-height:1.35;color:var(--c-text)}\
.mc-dishes li{min-width:0;overflow-wrap:anywhere}\
.mc-more{display:flex;align-items:center;gap:var(--space-xs);font-size:var(--fs-md);font-weight:600;color:var(--c-emphasis)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_says_when_and_how_long() {
        let next = |m| MealPhase::Upcoming { minutes_until: m };
        let now = MealPhase::Serving { minutes_left: 25 };
        assert_eq!(
            when_line(now, false, "11:45 AM – 2:00 PM"),
            "Now, until 2:00 PM"
        );
        assert_eq!(
            when_line(next(600), true, "7:00 – 8:45 AM"),
            "Tomorrow, 7:00 – 8:45 AM"
        );
        assert_eq!(time_left(now, false), Some(("25 min".to_string(), "left")));
        assert_eq!(
            time_left(next(40), false),
            Some(("40 min".to_string(), "to go"))
        );
        assert_eq!(time_left(next(61), false), None);
    }

    #[test]
    fn the_bar_fills_as_the_meal_goes_on() {
        let left = |m| served_percent(MealPhase::Serving { minutes_left: m }, 700, 800);
        assert_eq!(left(100), Some(0.0));
        assert_eq!(left(25), Some(75.0));
        assert_eq!(
            served_percent(MealPhase::Upcoming { minutes_until: 5 }, 700, 800),
            None
        );
        assert_eq!(
            served_percent(MealPhase::Serving { minutes_left: 5 }, 700, 700),
            None
        );
    }
}
