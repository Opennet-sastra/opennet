//! Reactive fee state. Provided once at app root (not by the screen) so the
//! change notifier runs and toasts on any screen.

use dioxus::prelude::*;

use super::change::{FeeFocus, NotifyLedger};
use super::logic::FeeTotals;
use super::model::{FeeCategory, FeeSnapshot};
use super::service::FeeError;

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
}

/// Derived values (memos over `logic`).
#[derive(Clone, Copy, PartialEq)]
pub struct FeeDerived {
    pub totals: Memo<FeeTotals>,
    /// For home's Fee tile.
    pub home_fee_due_inr: Memo<Option<u64>>,
}

/// Creates state from the cached snapshot, spawns the notifier, provides context.
/// Call once in the app root provider stack.
pub fn use_fees_provider() -> (FeeState, FeeDerived) {
    todo!()
}

/// Reads provided state.
pub fn use_fees() -> (FeeState, FeeDerived) {
    todo!()
}

/// Notifier loop: await `next_update` -> diff -> plan_toast -> show toast ->
/// record ledger -> save ledger -> acknowledge. Batches updates within
/// `notify::COALESCE_MS`. Baselines silently when the ledger has no baseline.
pub async fn run_notifier(state: FeeState) {
    todo!()
}

/// Toast tap target: set `focus` and navigate to `Route::Fees`.
pub fn open_focus(state: FeeState, focus: FeeFocus) {
    todo!()
}

/// Clears `unseen` once the screen has been visible (called on screen leave).
pub fn mark_viewed(state: FeeState) {
    todo!()
}

/// Pull-to-refresh: request a sastrakit refresh; keeps cached data on error.
pub async fn refresh(state: FeeState) {
    todo!()
}
