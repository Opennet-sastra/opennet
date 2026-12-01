//! Pure toast planning: filter, dedupe, batch and word fee changes.
//! The state layer shows the result; nothing here touches IO or the clock.

use super::change::{ChangeKey, FeeChange, FeeToast, NotifyLedger};
use super::model::FeeDate;

/// Keep at most this many toasted keys.
pub const LEDGER_CAP: usize = 200;
/// Forget toasted keys after this many days.
pub const LEDGER_TTL_DAYS: i64 = 120;
/// Updates arriving within this window are merged into one toast.
pub const COALESCE_MS: u64 = 2_000;
/// Show the individual change wording up to this many changes; above it, a summary.
pub const MAX_DETAILED: usize = 1;

/// Fingerprint for dedupe: kind + id + new value (amount, date, status, receipt id).
pub fn change_key(change: &FeeChange) -> ChangeKey {
    todo!()
}

/// Whether a change kind is toast-worthy at all. StatusChanged to Processing
/// is silent (the user just paid); everything else toasts.
pub fn is_toastworthy(change: &FeeChange) -> bool {
    todo!()
}

/// Drop non-toastworthy changes and those whose key is already in the ledger.
pub fn unseen(changes: &[FeeChange], ledger: &NotifyLedger) -> Vec<FeeChange> {
    todo!()
}

/// Merge a receipt with the demand it cleared into one "payment" item
/// (same amount, same category) so one payment is not announced twice.
pub fn pair_payments(changes: Vec<FeeChange>) -> Vec<FeeChange> {
    todo!()
}

/// Build at most one toast for a batch. `None` when the ledger has no
/// baseline yet (first-ever load) or nothing is left after filtering.
pub fn plan_toast(
    changes: &[FeeChange],
    ledger: &NotifyLedger,
    today: FeeDate,
) -> Option<FeeToast> {
    todo!()
}

/// Wording for a single change, e.g. "New fee: Hostel fee ₹45,000, due 15 Dec".
pub fn single_message(change: &FeeChange, today: FeeDate) -> String {
    todo!()
}

/// Wording for several changes, e.g. "3 fee updates: 1 new fee, 2 payments received".
pub fn summary_message(changes: &[FeeChange]) -> String {
    todo!()
}

/// Warning if any new demand / increase / earlier due date; Success if only
/// payments or clears; Info otherwise.
pub fn tone_for(changes: &[FeeChange]) -> crate::ui::Tone {
    todo!()
}

/// Record shown keys at `now_unix`, then prune by TTL and cap.
pub fn record(ledger: &mut NotifyLedger, keys: &[ChangeKey], now_unix: i64) {
    todo!()
}

/// Mark the first snapshot as the baseline: no toast, all current state "seen".
pub fn mark_baseline(ledger: &mut NotifyLedger) {
    todo!()
}
