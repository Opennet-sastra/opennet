//! Fees screen root (pushed from Home's Fee tile / quick link / toast tap).

use std::time::Duration;

use dioxus::prelude::*;

use super::balance_card::BalanceCard;
use super::banners::{FeeBanners, FeeReminderBanner};
use super::dom_id;
use super::due_list::DueList;
use super::receipt_filter::ReceiptFilter;
use super::receipt_list::ReceiptList;
use crate::features::fees::change::FeeFocus;
use crate::features::fees::service::FeeError;
use crate::features::fees::state::{fetch_on_open, mark_viewed, refresh, use_fees, LoadState};
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{Card, EmptyState, IconName, Skeleton, Stack};
use crate::ui::theme::{Space, Tone};

/// How long a toast-tapped row stays highlighted.
const HIGHLIGHT_MS: u64 = 3_000;

fn error_copy(e: &FeeError) -> (&'static str, &'static str) {
    match e {
        FeeError::NotSupportedYet => (
            "Fees are coming soon",
            "Fee details aren't available for your account yet.",
        ),
        FeeError::SessionExpired => (
            "Sign in to see fees",
            "Your portal session isn't available.",
        ),
        FeeError::Offline => ("Couldn't load fees", "Check your connection and try again."),
        FeeError::Parse(_) => (
            "Couldn't read fees",
            "The portal changed its fee page. Try again later.",
        ),
    }
}

/// Layout: Screen { TopBar("Fees", back) -> PullRefresh -> FeeBanners ->
/// BalanceCard -> DueList -> ReceiptFilter -> ReceiptList }.
/// On mount: scrolls to `state.focus` if set, then clears it.
/// On leave: `state::mark_viewed`.
/// States: Loading (Skeleton cards), Ready, Ready+refreshing (spinner in
/// PullRefresh), Failed with no cache (EmptyState + Retry), no demands
/// (BalanceCard shows "No dues" + receipts still listed).
#[component]
pub fn FeesScreen() -> Element {
    let (state, _) = use_fees();

    // Dues come from the normal sync; receipts are fetched only now.
    use_hook(|| spawn(fetch_on_open(state)));
    use_drop(move || mark_viewed(state));

    // Toast-tap target: scroll it into view, keep it highlighted a moment.
    use_effect(move || {
        let has_data = state.snapshot.read().is_some();
        let Some(focus) = state.focus.peek().clone() else {
            return;
        };
        if !has_data {
            return;
        }
        let anchor = match &focus {
            FeeFocus::Demand(id) => Some(dom_id("d", &id.0)),
            FeeFocus::Receipt(id) => Some(dom_id("r", &id.0)),
            FeeFocus::Screen => None,
        };
        if let Some(anchor) = anchor {
            document::eval(&format!(
                "document.getElementById('{anchor}')?.scrollIntoView({{block:'center'}})"
            ));
        }
        spawn(async move {
            tokio::time::sleep(Duration::from_millis(HIGHLIGHT_MS)).await;
            let mut focus = state.focus;
            focus.set(None);
        });
    });

    let load = (state.load)();
    let has_data = state.snapshot.read().is_some();
    let refreshing = matches!(load, LoadState::Ready { refreshing: true });

    let body = if has_data {
        rsx! {
            Stack { gap: Space::Md,
                FeeReminderBanner {}
                FeeBanners {}
                BalanceCard {}
                DueList {}
                ReceiptFilter {}
                ReceiptList {}
            }
        }
    } else {
        match load {
            LoadState::Loading => rsx! {
                Stack { gap: Space::Md,
                    Card { Skeleton { height: 96, lines: 2 } }
                    Card { Skeleton { height: 20, lines: 3 } }
                    Card { Skeleton { height: 20, lines: 3 } }
                }
            },
            LoadState::Failed(e) => {
                let (title, message) = error_copy(&e);
                let coming_soon = e == FeeError::NotSupportedYet;
                rsx! {
                    EmptyState {
                        icon: IconName::CreditCard,
                        title,
                        message,
                        tone: if coming_soon { Tone::Neutral } else { Tone::Danger },
                        action_label: if coming_soon { None } else { Some("Retry".to_string()) },
                        on_action: move |()| {
                            spawn(refresh(state));
                        },
                    }
                }
            }
            LoadState::Ready { .. } => rsx! {
                EmptyState {
                    icon: IconName::CreditCard,
                    title: "No fee details yet",
                    pull_hint: true,
                    message: "Nothing has been posted for your account.",
                    action_label: "Refresh",
                    on_action: move |()| {
                        spawn(refresh(state));
                    },
                }
            },
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Fees", back: true } },
            refreshing,
            on_refresh: move |()| {
                if !matches!((state.load)(), LoadState::Ready { refreshing: true }) {
                    spawn(refresh(state));
                }
            },
            {body}
        }
    }
}
