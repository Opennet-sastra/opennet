//! Reactive fee state. Provided by the Fees screen (feature contexts are
//! created lazily, see `ui::layout::root`); the notifier toasts fee changes
//! while that context is alive.

use std::time::Duration;

use dioxus::prelude::*;

use super::change::{FeeFocus, NotifyLedger};
use super::diff::diff_snapshots;
use super::logic::{self, FeeTotals};
use super::model::{FeeCategory, FeeSnapshot};
use super::notify;
use super::service::{self, FeeError, FeeService, FeeUpdate};
use crate::features::auth::use_auth;
use crate::ui::layout::toast_host::ToastHandle;
use crate::ui::layout::{use_toast, Route};

/// Load lifecycle.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum LoadState {
    /// No cached snapshot, waiting for sastrakit's first update.
    #[default]
    Loading,
    /// Snapshot available; `refreshing` = user-requested refresh in flight.
    Ready { refreshing: bool },
    /// Nothing cached and the first fetch failed.
    Failed(FeeError),
}

/// All fee signals; Copy handle shared through context.
#[derive(Clone, Copy, PartialEq)]
pub struct FeeState {
    pub snapshot: Signal<Option<FeeSnapshot>>,
    pub load: Signal<LoadState>,
    /// Last refresh error while a cached snapshot is shown.
    pub stale_error: Signal<Option<FeeError>>,
    pub ledger: Signal<NotifyLedger>,
    /// Items changed since the user last opened the screen ("New"/"Updated" badges).
    pub unseen: Signal<Vec<FeeFocus>>,
    /// Item to scroll to and highlight when the screen opens (set by toast tap).
    pub focus: Signal<Option<FeeFocus>>,
    pub receipt_filter: Signal<Vec<FeeCategory>>,
    /// `None` when sastrakit could not be opened.
    pub service: Signal<Option<FeeService>>,
    pub toast: ToastHandle,
}

/// Derived values (memos over `logic`).
#[derive(Clone, Copy, PartialEq)]
pub struct FeeDerived {
    pub totals: Memo<FeeTotals>,
    /// For home's Fee tile.
    pub home_fee_due_inr: Memo<Option<u64>>,
}

/// Creates state from the cached snapshot, spawns the notifier, provides context.
pub fn use_fees_provider() -> (FeeState, FeeDerived) {
    let auth = use_auth();
    let toast = use_toast();
    let service = use_hook(|| auth.kit().map(FeeService::new));
    let snapshot = use_signal(|| service.as_ref().and_then(FeeService::cached));
    let load = use_signal(|| {
        if snapshot.peek().is_some() {
            LoadState::Ready { refreshing: false }
        } else {
            LoadState::Loading
        }
    });
    let ledger = use_signal(|| {
        let mut ledger = service
            .as_ref()
            .map(FeeService::load_ledger)
            .unwrap_or_default();
        if !ledger.baselined && snapshot.peek().is_some() {
            // Data already on the device at first run is the baseline, not news.
            notify::mark_baseline(&mut ledger);
            if let Some(s) = &service {
                s.save_ledger(&ledger);
            }
        }
        ledger
    });
    let state = FeeState {
        snapshot,
        load,
        stale_error: use_signal(|| None),
        ledger,
        unseen: use_signal(Vec::new),
        focus: use_signal(|| None),
        receipt_filter: use_signal(Vec::new),
        service: use_signal(|| service),
        toast,
    };
    let totals = use_memo(move || {
        state
            .snapshot
            .read()
            .as_ref()
            .map(|s| logic::totals(s, service::today_ist()))
            .unwrap_or_default()
    });
    let home_fee_due_inr =
        use_memo(move || logic::home_fee_due_inr(state.snapshot.read().as_ref()));
    let derived = FeeDerived {
        totals,
        home_fee_due_inr,
    };
    use_context_provider(|| (state, derived));
    use_hook(|| spawn(run_notifier(state)));
    (state, derived)
}

/// Reads provided state.
pub fn use_fees() -> (FeeState, FeeDerived) {
    use_context::<(FeeState, FeeDerived)>()
}

/// Notifier loop: await `next_update` -> diff -> plan_toast -> show toast ->
/// record ledger -> save ledger -> acknowledge. Batches updates within
/// `notify::COALESCE_MS`. Baselines silently when the ledger has no baseline.
pub async fn run_notifier(state: FeeState) {
    let Some(service) = state.service.peek().clone() else {
        return;
    };
    loop {
        let mut update = match service.next_update().await {
            Ok(u) => u,
            Err(FeeError::SessionExpired) => {
                let mut stale = state.stale_error;
                stale.set(Some(FeeError::SessionExpired));
                continue;
            }
            Err(_) => return,
        };
        // Merge updates that land right behind this one into one toast.
        tokio::time::sleep(Duration::from_millis(notify::COALESCE_MS)).await;
        while let Ok(Ok(next)) = tokio::time::timeout(Duration::ZERO, service.next_update()).await {
            update = FeeUpdate {
                seq: next.seq,
                previous: update.previous,
                current: next.current,
            };
        }
        handle_update(state, &service, update);
    }
}

/// Applies one (possibly merged) update to state, toasts, and persists the ledger.
fn handle_update(state: FeeState, service: &FeeService, update: FeeUpdate) {
    let changes = diff_snapshots(update.previous.as_ref(), &update.current);
    let today = service::today_ist();
    let mut snapshot = state.snapshot;
    let mut load = state.load;
    let mut unseen = state.unseen;
    let mut ledger_signal = state.ledger;

    snapshot.set(Some(update.current));
    load.set(LoadState::Ready { refreshing: false });
    unseen.with_mut(|list| {
        for focus in changes.iter().map(notify::focus_for) {
            if focus != FeeFocus::Screen && !list.contains(&focus) {
                list.push(focus);
            }
        }
    });

    let mut ledger = state.ledger.peek().clone();
    if ledger.baselined {
        if let Some(toast) = notify::plan_toast(&changes, &ledger, today) {
            state.toast.show(toast.message, toast.tone);
            notify::record(&mut ledger, &toast.keys, chrono::Utc::now().timestamp());
        }
    } else {
        notify::mark_baseline(&mut ledger);
    }
    service.save_ledger(&ledger);
    ledger_signal.set(ledger);
    service.acknowledge(update.seq);
}

/// Toast tap target: set `focus` and navigate to `Route::Fees`.
pub fn open_focus(state: FeeState, focus: FeeFocus) {
    let mut f = state.focus;
    f.set(Some(focus));
    navigator().push(Route::Fees {});
}

/// Clears `unseen` once the screen has been visible (called on screen leave).
pub fn mark_viewed(state: FeeState) {
    let mut unseen = state.unseen;
    if !unseen.peek().is_empty() {
        unseen.set(Vec::new());
    }
}

/// Re-reads the cache into state after a fetch and records the outcome.
fn settle(state: FeeState, service: &FeeService, result: Result<(), FeeError>) {
    let mut snapshot = state.snapshot;
    let mut load = state.load;
    let mut stale = state.stale_error;
    if let Some(s) = service.cached() {
        snapshot.set(Some(s));
    }
    let has_data = snapshot.peek().is_some();
    match result {
        Ok(()) => {
            stale.set(None);
            load.set(LoadState::Ready { refreshing: false });
        }
        Err(e) if has_data => {
            stale.set(Some(e));
            load.set(LoadState::Ready { refreshing: false });
        }
        Err(e) => load.set(LoadState::Failed(e)),
    }
}

/// Fetches payment receipts once when the Fees screen opens (they are not
/// part of the general sync), then reads everything from the cache.
pub async fn fetch_on_open(state: FeeState) {
    let Some(service) = state.service.peek().clone() else {
        let mut load = state.load;
        load.set(LoadState::Failed(FeeError::NotSupportedYet));
        return;
    };
    let result = service.fetch_receipts().await;
    settle(state, &service, result);
}

/// Pull-to-refresh: request a sastrakit refresh; keeps cached data on error.
pub async fn refresh(state: FeeState) {
    let Some(service) = state.service.peek().clone() else {
        return;
    };
    let mut load = state.load;
    if state.snapshot.peek().is_some() {
        load.set(LoadState::Ready { refreshing: true });
    } else {
        load.set(LoadState::Loading);
    }
    let result = service.request_refresh().await;
    settle(state, &service, result);
}
