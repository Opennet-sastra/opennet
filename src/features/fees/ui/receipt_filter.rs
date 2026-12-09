//! Category chips filtering the receipt list (multi-select; none = all).

use dioxus::prelude::*;

use crate::features::fees::logic;
use crate::features::fees::state::use_fees;
use crate::ui::primitives::{Axis, Chip, Stack};
use crate::ui::theme::Space;

/// Row of Chip toggles bound to `state.receipt_filter`; shows only
/// categories present in the receipts.
#[component]
pub fn ReceiptFilter() -> Element {
    let (state, _) = use_fees();
    let present: Vec<_> = {
        let snap = state.snapshot.read();
        logic::CATEGORIES
            .into_iter()
            .filter(|c| {
                snap.as_ref()
                    .is_some_and(|s| s.receipts.iter().any(|r| r.category == *c))
            })
            .collect()
    };
    if present.len() < 2 {
        return rsx! {};
    }
    let selected = state.receipt_filter.read().clone();
    rsx! {
        Stack { axis: Axis::Horizontal, gap: Space::Sm, wrap: true,
            for category in present {
                Chip {
                    key: "{logic::category_name(category)}",
                    label: logic::category_name(category),
                    selected: selected.contains(&category),
                    onclick: move |_| {
                        let mut filter = state.receipt_filter;
                        filter
                            .with_mut(|f| {
                                if let Some(i) = f.iter().position(|c| *c == category) {
                                    f.remove(i);
                                } else {
                                    f.push(category);
                                }
                            });
                    },
                }
            }
        }
    }
}
