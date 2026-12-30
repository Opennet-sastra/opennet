//! One fee demand row.

use dioxus::prelude::*;

use super::dom_id;
use crate::features::fees::change::FeeFocus;
use crate::features::fees::logic::{self, DueState};
use crate::features::fees::model::{DemandStatus, FeeId};
use crate::features::fees::service::today_ist;
use crate::features::fees::state::use_fees;
use crate::ui::primitives::{Badge, BadgeFill, ListRow};
use crate::ui::theme::Tone;

/// ListRow: title, subtitle = formatted due date + `logic::due_label`,
/// trailing = amount; badges on the line below: Overdue (Danger), Due soon (Warning),
/// Processing (Info), "New"/"Updated" (Primary) when in `state.unseen`.
/// Highlighted when it is the current `state.focus`.
#[component]
pub fn DemandRow(id: FeeId) -> Element {
    let (state, _) = use_fees();
    let today = today_ist();
    let demand = state
        .snapshot
        .read()
        .as_ref()
        .and_then(|s| s.demands.iter().find(|d| d.id == id).cloned());
    let Some(d) = demand else {
        return rsx! {};
    };
    let due_state = logic::due_state(&d, today);
    let focus = FeeFocus::Demand(id.clone());
    let unseen = state.unseen.read().contains(&focus);
    let focused = state.focus.read().as_ref() == Some(&focus);

    let mut parts: Vec<String> = Vec::new();
    if let Some(date) = d.due {
        parts.push(logic::format_date(date, today));
    }
    if let Some(label) = logic::due_label(due_state) {
        parts.push(label);
    }
    let subtitle = if parts.is_empty() {
        "No due date".to_string()
    } else {
        parts.join(" · ")
    };

    let status_badge: Option<(&str, Tone)> = match (d.status, due_state) {
        (DemandStatus::Processing, _) => Some(("Processing", Tone::Info)),
        (DemandStatus::Waived, _) => Some(("Waived", Tone::Neutral)),
        (_, DueState::Overdue { .. }) => Some(("Overdue", Tone::Danger)),
        (_, DueState::DueToday | DueState::DueSoon { .. }) => Some(("Due soon", Tone::Warning)),
        _ => None,
    };
    let amount = logic::format_inr(d.amount);
    let anchor = dom_id("d", &id.0);
    let trailing = rsx! {
        span { id: "{anchor}" }
        span { class: "ui-text", style: "font:var(--type-body);font-weight:600", "{amount}" }
    };
    let badges = status_badge.is_some() || unseen || focused;
    let below = badges.then(|| {
        rsx! {
            if let Some((label, tone)) = status_badge {
                Badge { label, tone, fill: BadgeFill::Outline }
            }
            if unseen || focused {
                Badge { label: "Updated", tone: Tone::Primary, solid: focused, fill: BadgeFill::Outline }
            }
        }
    });
    rsx! {
        ListRow { title: d.title, subtitle, trailing, below }
    }
}
