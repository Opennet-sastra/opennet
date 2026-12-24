//! Payment history (`logic::sort_receipts` + `logic::filter_receipts`).

use dioxus::prelude::*;

use super::receipt_filter::ReceiptFilter;
use super::receipt_row::ReceiptRow;
use crate::features::fees::logic;
use crate::features::fees::state::use_fees;
use crate::ui::primitives::{Card, EmptyState, IconName, Section};

/// Section "Payments" with filtered total in the SectionHeader, the category
/// chips, a Card of
/// ReceiptRow, or EmptyState("No payments yet").
#[component]
pub fn ReceiptList() -> Element {
    let (state, _) = use_fees();
    let selected = state.receipt_filter.read().clone();
    let receipts = state
        .snapshot
        .read()
        .as_ref()
        .map(|s| logic::filter_receipts(&logic::sort_receipts(&s.receipts), &selected))
        .unwrap_or_default();
    if receipts.is_empty() {
        return rsx! {
            ReceiptFilter {}
            EmptyState {
                icon: IconName::FileText,
                title: "No payments yet",
                message: "Receipts for fees you pay show up here.",
            }
        };
    }
    let total = logic::format_inr(logic::sum(receipts.iter().map(|r| r.amount)));
    rsx! {
        Section { title: "Payments", caption: total,
            ReceiptFilter {}
            Card { padded: false,
                for r in receipts {
                    ReceiptRow { key: "{r.id.0}", id: r.id.clone() }
                }
            }
        }
    }
}
