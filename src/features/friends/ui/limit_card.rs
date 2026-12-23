//! The card shown instead of the add actions when someone is at the friend
//! limit (`friends::limit`). "Add 5 more" opens the Fundraiser screen.

use dioxus::prelude::*;

use crate::features::friends::limit::FRIEND_LIMIT;
use crate::ui::layout::Route;
use crate::ui::primitives::{
    Button, ButtonVariant, Card, CardVariant, Icon, IconName, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Title of the limit card.
pub(super) fn title() -> String {
    format!("You're at {FRIEND_LIMIT} friends")
}

/// Body of the limit card: two short sentences.
pub(super) const BODY: &str = "Running the servers for everyone costs real money, and our small team is stretched thin. If you'd like room for more, helping keep opennet going adds 5 more.";

#[component]
pub(super) fn LimitCard() -> Element {
    rsx! {
        Card { variant: CardVariant::Tinted,
            Stack { gap: Space::Md,
                span { style: "color:var(--c-primary)",
                    Icon { name: IconName::Users, size: 28 }
                }
                Text { variant: TextVariant::Heading, "{title()}" }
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
