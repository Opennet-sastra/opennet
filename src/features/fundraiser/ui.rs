//! The Support opennet screen.

use dioxus::prelude::*;

use crate::features::upi::SupportSheet;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Button, ButtonVariant, Card, CardVariant, IconName, ListRow, Section, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

/// Support route body.
#[component]
pub fn FundraiserScreen() -> Element {
    let mut sheet = use_signal(|| false);
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Support opennet", back: true } },
            SupportPitch { on_support: move |()| sheet.set(true) }
            SupportSheet { open: sheet(), on_close: move |()| sheet.set(false) }
        }
    }
}

/// Why support matters, the button, then what the money pays for.
#[component]
pub(crate) fn SupportPitch(on_support: EventHandler<()>) -> Element {
    rsx! {
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Title, "Keep opennet running" }
                Text { variant: TextVariant::Body, "Free, with no ads and no tracking. If it helps you, even ₹10 a month keeps it going." }
                Button {
                    label: "Choose an amount",
                    variant: ButtonVariant::Primary,
                    full_width: true,
                    onclick: move |_| on_support.call(()),
                }
            }
        }
        Section { title: "Why it needs help",
            Card { padded: false,
                ListRow {
                    title: "Servers cost real money",
                    subtitle: "Friends and the live map need them",
                    leading: IconName::Map,
                }
                ListRow {
                    title: "Built by students",
                    subtitle: "A small team working between classes",
                    leading: IconName::Users,
                }
            }
        }
    }
}
