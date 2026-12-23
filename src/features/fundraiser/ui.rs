//! The Support opennet screen.

use dioxus::prelude::*;

use crate::features::upi::SupportSheet;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Button, ButtonVariant, Card, CardVariant, Icon, IconName, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

const HEADING: &str = "Keep opennet running";
const LINES: &[&str] = &[
    "opennet is free, with no ads and no tracking. A few students build it between classes.",
    "The servers behind friends and the live map cost real money every month, and our small team is stretched thin.",
    "If opennet helps you, even ₹10 a month keeps it going.",
];

/// Support route body.
#[component]
pub fn FundraiserScreen() -> Element {
    let mut sheet = use_signal(|| false);
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Support opennet", back: true } },
            Stack { gap: Space::Lg,
                Card { variant: CardVariant::Tinted,
                    Stack { gap: Space::Md,
                        span { style: "color:var(--c-primary)",
                            Icon { name: IconName::Users, size: 32 }
                        }
                        Text { variant: TextVariant::Title, "{HEADING}" }
                        for line in LINES.iter() {
                            Text { key: "{line}", variant: TextVariant::Body, "{line}" }
                        }
                    }
                }
                Button {
                    label: "Support opennet",
                    variant: ButtonVariant::Primary,
                    full_width: true,
                    onclick: move |_| sheet.set(true),
                }
                SupportSheet { open: sheet(), on_close: move |()| sheet.set(false) }
            }
        }
    }
}
