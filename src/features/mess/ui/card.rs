//! Home dashboard card: the current or next meal.

use dioxus::prelude::*;

#[allow(unused_imports)]
use crate::ui::{Badge, Card, EmptyState, Skeleton, Stack, Text, Tone};

use crate::features::mess::model::{MealPhase, MessCardView};

/// Reads `use_mess()` + `use_mess_card`, renders one `MessCardState`:
/// `Loading` -> `Skeleton` of the same height (no layout jump);
/// `NoMessChosen` -> one-line prompt, tap opens `MessPickerSheet`;
/// `Error` -> message + retry; `Ready` -> `ReadyBody`.
/// Tapping a ready card calls `MessState::open_sheet(slot.date)`.
#[component]
pub fn MessCard() -> Element {
    todo!()
}

/// Ready layout: header row (meal name, `PhaseBadge`, parity badge),
/// window line ("Tomorrow · 7:00 – 8:45 AM"), `MealItems` (max 6 then
/// "+N more"), optional special line.
#[component]
fn ReadyBody(view: MessCardView) -> Element {
    todo!()
}

/// "Now serving · 25 min left" (Success tone) or "In 1 h 20 min" /
/// "At 7:00 AM" when more than 60 min away (Neutral tone).
#[component]
fn PhaseBadge(phase: MealPhase) -> Element {
    todo!()
}
