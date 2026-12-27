//! Home dashboard card: the current or next meal.

use dioxus::prelude::*;

use super::mess_picker::MessPickerSheet;
use crate::features::mess::logic::{format_minutes, format_start};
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
            Card { variant: CardVariant::Plain, Skeleton { height: 20, lines: 3 } }
        },
        MessCardState::NoMessChosen => rsx! {
            Card { variant: CardVariant::Plain, onclick: move |_| picker.set(true),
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
            Card { variant: CardVariant::Plain,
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

/// Places in the dish grid. A longer menu gives the last one to "3 more".
const PLACES: usize = 6;

/// The meal on now or next: its name and time in one quiet line, then the
/// dishes as the main text; the whole menu is one tap away.
#[component]
pub(crate) fn MealCard(view: MessCardView, onopen: EventHandler<()>) -> Element {
    let slot = view.slot.window;
    let (shown, more) = split(view.items.len());
    let time = time_line(view.phase, view.is_tomorrow, &format_start(&slot));
    rsx! {
        style { "{CSS}" }
        div { class: "mc-edge",
            Card { onclick: move |_| onopen.call(()),
                div { class: "mc",
                    div { class: "mc-head",
                        span { class: "mc-meal", "{slot.kind.label()}" }
                        span { class: "mc-time", "{time}" }
                    }
                    if view.items.is_empty() {
                        Text { variant: TextVariant::Body, muted: true, "Menu not listed" }
                    } else {
                        ul { class: "mc-dishes",
                            for (i , item) in view.items.iter().take(shown).enumerate() {
                                li { key: "{i}", "{item.name}" }
                            }
                            if more > 0 {
                                li { class: "mc-more", "{more} more" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// (dishes shown, dishes left for "N more"); never "1 more" in a place that
/// could hold the dish itself.
fn split(dishes: usize) -> (usize, usize) {
    if dishes <= PLACES {
        (dishes, 0)
    } else {
        (PLACES - 1, dishes - (PLACES - 1))
    }
}

/// "25 min left" while served, "in 40 min" within the hour before, else when
/// it starts: "4:30 PM", "Tomorrow, 7:00 AM".
fn time_line(phase: MealPhase, tomorrow: bool, start: &str) -> String {
    match phase {
        MealPhase::Serving { minutes_left } => format!("{} left", format_minutes(minutes_left)),
        MealPhase::Upcoming { .. } if tomorrow => format!("Tomorrow, {start}"),
        MealPhase::Upcoming { minutes_until } if minutes_until <= 60 => {
            format!("in {}", format_minutes(minutes_until))
        }
        MealPhase::Upcoming { .. } => start.to_owned(),
    }
}

const CSS: &str = "\
.mc-edge>.ui-card{border:1px solid color-mix(in srgb,var(--c-border) 45%,var(--c-surface))}\
.mc{display:flex;flex-direction:column;gap:var(--space-lg);padding:var(--space-xs)}\
.mc-head{display:flex;flex-wrap:wrap;align-items:baseline;justify-content:space-between;gap:var(--space-xs) var(--space-md)}\
.mc-meal{font-size:var(--fs-lg);font-weight:600;line-height:1.3;letter-spacing:-.015em;color:var(--c-text)}\
.mc-time{font-size:var(--fs-md);font-weight:600;color:var(--c-text-secondary)}\
.mc-dishes{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,8em),1fr));gap:var(--space-md) var(--space-lg);font-size:var(--fs-row);font-weight:500;line-height:1.35;color:var(--c-text)}\
.mc-dishes li{min-width:0;overflow-wrap:anywhere}\
.mc-dishes .mc-more{font-weight:600;color:var(--c-emphasis)}";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_is_a_countdown_only_when_it_is_near() {
        let next = |m| MealPhase::Upcoming { minutes_until: m };
        let line = |phase, tomorrow| time_line(phase, tomorrow, "4:30 PM");
        let now = MealPhase::Serving { minutes_left: 25 };
        assert_eq!(line(now, false), "25 min left");
        assert_eq!(line(next(40), false), "in 40 min");
        assert_eq!(line(next(61), false), "4:30 PM");
        assert_eq!(line(next(600), true), "Tomorrow, 4:30 PM");
    }

    #[test]
    fn a_long_menu_gives_its_last_place_to_the_count() {
        assert_eq!(split(0), (0, 0));
        assert_eq!(split(3), (3, 0));
        assert_eq!(split(6), (6, 0));
        assert_eq!(split(7), (5, 2));
        assert_eq!(split(12), (5, 7));
    }
}
