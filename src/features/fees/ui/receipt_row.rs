//! One receipt row.

use dioxus::prelude::*;

use super::dom_id;
use crate::features::fees::change::FeeFocus;
use crate::features::fees::logic;
use crate::features::fees::model::ReceiptId;
use crate::features::fees::service::today_ist;
use crate::features::fees::state::use_fees;
use crate::ui::primitives::{Align, Axis, Badge, BadgeFill, ListRow, Stack};
use crate::ui::theme::{Space, Tone};

/// ListRow: particulars, subtitle = date + "Receipt <no>", value = amount;
/// "New" Badge when unseen; highlighted when focused.
#[component]
pub fn ReceiptRow(id: ReceiptId) -> Element {
    let (state, _) = use_fees();
    let today = today_ist();
    let receipt = state
        .snapshot
        .read()
        .as_ref()
        .and_then(|s| s.receipts.iter().find(|r| r.id == id).cloned());
    let Some(r) = receipt else {
        return rsx! {};
    };
    let focus = FeeFocus::Receipt(id.clone());
    let unseen = state.unseen.read().contains(&focus);
    let focused = state.focus.read().as_ref() == Some(&focus);
    let subtitle = match r.date {
        Some(d) => format!("{} · Receipt {}", logic::format_date(d, today), id.0),
        None => format!("Receipt {}", id.0),
    };
    let amount = logic::format_inr(r.amount);
    let anchor = dom_id("r", &id.0);
    let trailing = rsx! {
        span { id: "{anchor}" }
        Stack { gap: Space::Xs, align: Align::End,
            span { class: "ui-text", style: "font:var(--type-body);font-weight:600", "{amount}" }
            if unseen || focused {
                Stack { axis: Axis::Horizontal, gap: Space::Xs,
                    Badge { label: "New", tone: Tone::Primary, solid: focused, fill: BadgeFill::Outline }
                }
            }
        }
    };
    rsx! {
        ListRow { title: r.particulars, subtitle, trailing }
    }
}
