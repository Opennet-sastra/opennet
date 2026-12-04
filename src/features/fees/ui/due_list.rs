//! Outstanding demands grouped by category (`logic::group_demands`).

use dioxus::prelude::*;

use super::demand_row::DemandRow;
use crate::features::fees::logic;
use crate::features::fees::model::DemandStatus;
use crate::features::fees::service::today_ist;
use crate::features::fees::state::use_fees;
use crate::ui::primitives::{Card, Section, Stack};
use crate::ui::theme::Space;

/// One Section + SectionHeader(category, group total) per category, each
/// a Card { padded: false } of DemandRow. Hidden when there are no demands.
#[component]
pub fn DueList() -> Element {
    let (state, _) = use_fees();
    let today = today_ist();
    let groups = state
        .snapshot
        .read()
        .as_ref()
        .map(|s| logic::group_demands(&s.demands, today))
        .unwrap_or_default();
    if groups.is_empty() {
        return rsx! {};
    }
    rsx! {
        Stack { gap: Space::Lg,
            for (category , items) in groups {
                Section {
                    key: "{logic::category_name(category)}",
                    title: logic::category_name(category),
                    caption: logic::format_inr(
                        logic::sum(
                            items
                                .iter()
                                .filter(|d| d.status == DemandStatus::Pending)
                                .map(|d| d.amount),
                        ),
                    ),
                    Card { padded: false,
                        for d in items {
                            DemandRow { key: "{d.id.0}", id: d.id.clone() }
                        }
                    }
                }
            }
        }
    }
}
