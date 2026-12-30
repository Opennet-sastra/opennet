//! The Support opennet screen.

use dioxus::prelude::*;

use crate::features::friends::support::{Support, Supporter, SUPPORT};
use crate::features::upi::SupportSheet;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Button, ButtonVariant, Card, CardVariant, Icon, IconName, ListRow, Section, Stack, Text,
    TextVariant,
};
use crate::ui::theme::Space;

/// Support route body.
#[component]
pub fn FundraiserScreen() -> Element {
    let mut sheet = use_signal(|| false);
    let support = SUPPORT.read().clone();
    if crate::core::channel::STORE {
        return rsx! {
            Screen {
                header: rsx! { TopBar { title: "Support opennet", back: true } },
                StoreSupport { support }
            }
        };
    }
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Support opennet", back: true } },
            SupportPitch { support, on_support: move |()| sheet.set(true) }
            SupportSheet { open: sheet(), on_close: move |()| sheet.set(false) }
        }
    }
}

/// How to be added, said once under the tiers.
pub(crate) const BY_HAND: &str = "We add it by hand after your payment arrives, usually within a day. Your register number goes in the payment note so we know it's you.";

/// The thank-you title for a supporter with `friends` friends.
pub(crate) fn thanks_title(friends: usize) -> String {
    format!("You're a supporter — {friends} friends")
}

/// The thank-you line: "Thank you. Your support is on until 30 Jun 2027."
pub(crate) fn thanks_body(supporter: &Supporter) -> String {
    format!("Thank you. Your support is on {}.", supporter.duration())
}

/// A supporter's thank-you (if any), why support matters and the button, what
/// each amount gives, then what the money pays for.
/// - `support`: the server's friend cap and `supporter` field (`None`: not one).
#[component]
pub(crate) fn SupportPitch(support: Support, on_support: EventHandler<()>) -> Element {
    rsx! {
        Thanks { support }
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Headline, "Keep opennet free" }
                Text { variant: TextVariant::Body, "No ads, no tracking, nothing to sell. If opennet helps you, even ₹10 helps." }
                Button {
                    label: "Choose an amount",
                    variant: ButtonVariant::Primary,
                    full_width: true,
                    onclick: move |_| on_support.call(()),
                }
            }
        }
        Section { title: "What you get",
            Card { padded: false,
                ListRow {
                    title: "₹10 to ₹99",
                    subtitle: "10 friends and 150 friend and map requests a day, until the end of the semester",
                    leading: IconName::Users,
                }
                ListRow {
                    title: "₹100 or more",
                    subtitle: "The same, for good",
                    leading: IconName::Check,
                }
                ListRow {
                    title: "₹500 and ₹1000",
                    subtitle: "For good, plus more perks coming later",
                    leading: IconName::Award,
                }
            }
            Text { variant: TextVariant::Caption, "{BY_HAND}" }
        }
        WhyItNeedsHelp {}
    }
}

/// The screen in a store build: the same reasons, and where to go, in words.
#[component]
pub(crate) fn StoreSupport(support: Support) -> Element {
    rsx! {
        Thanks { support }
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Title, "Keep opennet free" }
                Text { variant: TextVariant::Body, "No ads, no tracking, nothing to sell." }
                Text { variant: TextVariant::Body, "{STORE_WHERE}" }
            }
        }
        Section { title: "What supporters get",
            Card { padded: false,
                ListRow {
                    title: "10 friends",
                    subtitle: "Instead of 5, on the live map",
                    leading: IconName::Users,
                }
                ListRow {
                    title: "150 requests a day",
                    subtitle: "Instead of 100, for friends and the map",
                    leading: IconName::Check,
                }
            }
        }
        WhyItNeedsHelp {}
    }
}

/// Plain words only: a link or a button here breaks Google Play's rules.
pub(crate) const STORE_WHERE: &str =
    "Nothing is sold in this app. To support opennet, visit our website or our GitHub page.";

/// A supporter's thank-you; nothing for everyone else.
#[component]
fn Thanks(support: Support) -> Element {
    rsx! {
        if let Some(s) = support.supporter {
            Card { variant: CardVariant::Tinted,
                Stack { gap: Space::Sm,
                    span { style: "color:var(--c-accent)",
                        Icon { name: IconName::Heart, size: 28 }
                    }
                    Text { variant: TextVariant::Heading, "{thanks_title(support.friends)}" }
                    Text { variant: TextVariant::Body, "{thanks_body(&s)}" }
                }
            }
        }
    }
}

/// What the money pays for.
#[component]
fn WhyItNeedsHelp() -> Element {
    rsx! {
        Section { title: "Why it needs help",
            Card { padded: false,
                ListRow {
                    title: "Only the map costs us money",
                    subtitle: "Friends on the live map is the one paid part; everything else is free to run",
                    leading: IconName::Map,
                }
                ListRow {
                    title: "Built by students",
                    subtitle: "We're not selling opennet. We build it to make life at SASTRA better.",
                    leading: IconName::Users,
                }
                ListRow {
                    title: "Free and open source",
                    subtitle: "opennet-sastra gives the code away free. Build your own version and even share it, with credit.",
                    leading: IconName::Share,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::STORE_WHERE;

    #[test]
    fn the_store_text_has_no_price_and_no_address() {
        for word in ["₹", "http", "www", ".tech", "upi", "UPI", "pay"] {
            assert!(!STORE_WHERE.contains(word), "{word}");
        }
    }
}
