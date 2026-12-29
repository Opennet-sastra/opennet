//! The card shown instead of the add actions when someone is at the friend
//! limit (`friends::limit`). On the free cap, "Add 5 more" opens the
//! Fundraiser screen; a supporter at their cap just sees the limit, and so
//! does everyone in the Microsoft Store build (no payments there).

use dioxus::prelude::*;

use crate::features::friends::limit::{limit_message, FREE_LIMIT};
use crate::ui::layout::Route;
use crate::ui::primitives::{
    Button, ButtonVariant, Card, CardVariant, Icon, IconName, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Title of the limit card.
pub(super) fn title(cap: usize) -> String {
    if cap > FREE_LIMIT {
        limit_message(cap)
    } else {
        format!("You're at {cap} friends")
    }
}

/// Body of the limit card on the free cap: two short sentences.
pub(super) const BODY: &str = "Friends on the live map is the one feature that costs us money. Supporters get 10 friends and 150 requests a day, from ₹10.";

/// Body for a supporter at their cap.
pub(super) const SUPPORTER_BODY: &str = "Remove a friend to make room for someone new.";

/// The limit card for a friend cap of `cap`.
#[component]
pub(crate) fn LimitCard(cap: usize) -> Element {
    let supporter = cap > FREE_LIMIT;
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack { gap: Space::Md,
                span { style: "color:var(--c-accent)",
                    Icon { name: IconName::Users, size: 28 }
                }
                Text { variant: TextVariant::Heading, "{title(cap)}" }
                if supporter || crate::core::channel::STORE || crate::features::demo::active() {
                    Text { variant: TextVariant::Body, "{SUPPORTER_BODY}" }
                } else {
                    Text { variant: TextVariant::Body, "{BODY}" }
                    Button {
                        label: "Add 5 more",
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        onclick: move |_| { navigator().push(Route::Fundraiser {}); },
                    }
                }
            }
        }
    }
}
