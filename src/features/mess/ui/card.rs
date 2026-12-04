//! Home dashboard card: the current or next meal.

use dioxus::prelude::*;

use super::meal_items::MealItems;
use super::mess_picker::MessPickerSheet;
use crate::features::mess::logic::{format_minutes, format_window};
use crate::features::mess::model::{MealPhase, MessCardState, MessCardView};
use crate::features::mess::state::{use_mess, use_mess_card, use_mess_ticker};
use crate::ui::theme::Space;
use crate::ui::{
    Align, Axis, Badge, Button, ButtonVariant, Card, CardVariant, IconName, Skeleton, Stack, Text,
    TextVariant, Tone,
};

/// Reads `use_mess()` + `use_mess_card`, renders one `MessCardState`:
/// `Loading` -> `Skeleton` of the same height (no layout jump);
/// `NoMessChosen` -> one-line prompt, tap opens `MessPickerSheet`;
/// `Error` -> message + retry; `Ready` -> `ReadyBody`.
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
                    Text { variant: TextVariant::Heading, muted: true, "›" }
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
                Card { variant: CardVariant::Tinted, onclick: move |_| state.open_sheet(date),
                    ReadyBody { view }
                }
            }
        }
    };
    let selected = state.prefs.read().mess_override.clone();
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

/// Ready layout: header row (meal name, `PhaseBadge`), mess · parity ·
/// window line, `MealItems` (max 6 then "+N more"), optional special line.
#[component]
fn ReadyBody(view: MessCardView) -> Element {
    let meal = view.slot.window.kind.label();
    let title = match view.phase {
        MealPhase::Serving { .. } => meal.to_string(),
        MealPhase::Upcoming { .. } if view.is_tomorrow => format!("{meal} · Tomorrow"),
        MealPhase::Upcoming { .. } => format!("Next: {meal}"),
    };
    let window = format_window(&view.slot.window);
    let meta = format!(
        "{} · {} · {window}",
        view.mess_name,
        view.slot.parity.label()
    );
    rsx! {
        Stack { gap: Space::Sm,
            Stack { axis: Axis::Horizontal, align: Align::Between, gap: Space::Sm,
                Text { variant: TextVariant::Heading, "{title}" }
                PhaseBadge { phase: view.phase, start: view.slot.window.start }
            }
            Text { variant: TextVariant::Caption, "{meta}" }
            MealItems { items: view.items.clone(), limit: Some(6) }
            if let Some(special) = view.special.clone() {
                Text { variant: TextVariant::Caption, tone: Tone::Primary, "Special: {special}" }
            }
        }
    }
}

/// "Now serving · 25 min left" (Success tone) or "In 1 h 20 min" /
/// "At 7:00 AM" when more than 60 min away (Neutral tone).
#[component]
fn PhaseBadge(phase: MealPhase, start: crate::features::mess::model::ClockTime) -> Element {
    let (label, tone) = match phase {
        MealPhase::Serving { minutes_left } => (
            format!("Now serving · {} left", format_minutes(minutes_left)),
            Tone::Success,
        ),
        MealPhase::Upcoming { minutes_until } if minutes_until <= 60 => (
            format!("In {}", format_minutes(minutes_until)),
            Tone::Neutral,
        ),
        MealPhase::Upcoming { .. } => {
            let at = crate::features::timetable::logic::format_clock(start);
            (format!("At {at}"), Tone::Neutral)
        }
    };
    rsx! {
        Badge { label, tone, icon: if tone == Tone::Success { Some(IconName::Check) } else { None } }
    }
}
