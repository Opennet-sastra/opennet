//! Headline card: total due, overdue part, processing, next due date, Go to Webstream.

use dioxus::prelude::*;

use crate::features::fees::logic;
use crate::features::fees::service::{open_payment_portal, today_ist};
use crate::features::fees::state::use_fees;
use crate::ui::layout::use_toast;
use crate::ui::primitives::{
    Axis, Badge, BadgeFill, Button, ButtonVariant, Card, CardVariant, Stack, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// Card(Main) with Text(total due), Badge(Danger "₹X overdue") when
/// overdue > 0, Badge(Info "₹Y processing") when processing > 0, next-due
/// line, and Button("Go to Webstream") -> `service::open_payment_portal`.
/// Shows "No dues" (Success) when due == 0.
#[component]
pub fn BalanceCard() -> Element {
    let (_, derived) = use_fees();
    let toast = use_toast();
    let totals = (derived.totals)();
    let today = today_ist();
    let has_dues = totals.due.0 > 0;
    let next_due = totals.next_due.map(|d| {
        let when = logic::format_date(d, today);
        match logic::days_between(today, d) {
            n if n < 0 => format!("Oldest due date: {when}"),
            _ => format!("Next due: {when}"),
        }
    });
    rsx! {
        Card { variant: CardVariant::Main,
            Stack { gap: Space::Md,
                Stack { gap: Space::Xs,
                    Text { variant: TextVariant::Caption, "Total due" }
                    if has_dues {
                        Text { variant: TextVariant::Title, "{logic::format_inr(totals.due)}" }
                    } else {
                        Text { variant: TextVariant::Headline, tone: Tone::Success, "No dues" }
                    }
                }
                // Left out when empty: an empty row would still take a gap.
                if totals.overdue.0 > 0 || totals.processing.0 > 0 {
                    Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
                        if totals.overdue.0 > 0 {
                            Badge {
                                label: format!("{} overdue", logic::format_inr(totals.overdue)),
                                tone: Tone::Danger,
                                fill: BadgeFill::Outline,
                            }
                        }
                        if totals.processing.0 > 0 {
                            Badge {
                                label: format!("{} processing", logic::format_inr(totals.processing)),
                                tone: Tone::Info,
                                fill: BadgeFill::Outline,
                            }
                        }
                    }
                }
                if has_dues {
                    if let Some(line) = next_due {
                        Text { variant: TextVariant::Caption, "{line}" }
                    }
                }
                if has_dues {
                    Button {
                        label: "Go to Webstream",
                        variant: ButtonVariant::Primary,
                        full_width: true,
                        onclick: move |_| {
                            if let Err(message) = open_payment_portal() {
                                toast.show(message, Tone::Danger);
                            }
                        },
                    }
                }
            }
        }
    }
}
