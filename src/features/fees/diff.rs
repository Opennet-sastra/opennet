//! Pure snapshot diffing. No IO, no clock, no UI.
//!
//! Rules (see doc "Change detection"):
//! - `old == None` (first-ever load): returns no changes (baseline only).
//! - Demands are matched by `FeeId`; receipts by `ReceiptId`.
//! - Removals/clears are only reported for sources listed in
//!   `new.fresh_sources`; a failed source never yields "cleared".
//! - Title/whitespace/case differences are not changes.

use super::change::FeeChange;
use super::model::{FeeDemand, FeeSnapshot, Receipt};

/// All changes from `old` to `new`, in stable order: new demands, amount,
/// due-date, status, cleared, receipts.
pub fn diff_snapshots(old: Option<&FeeSnapshot>, new: &FeeSnapshot) -> Vec<FeeChange> {
    todo!()
}

/// Changes for demands present in both snapshots (amount, due date, status).
pub fn diff_demand(old: &FeeDemand, new: &FeeDemand) -> Vec<FeeChange> {
    todo!()
}

/// Demands in `new` whose id is absent from `old`.
pub fn added_demands(old: &[FeeDemand], new: &[FeeDemand]) -> Vec<FeeChange> {
    todo!()
}

/// Demands in `old` missing from `new`, restricted to fresh sources.
pub fn cleared_demands(old: &FeeSnapshot, new: &FeeSnapshot) -> Vec<FeeChange> {
    todo!()
}

/// Receipts in `new` whose id is absent from `old`; empty if receipts weren't fresh.
pub fn added_receipts(old: &[Receipt], new: &[Receipt]) -> Vec<FeeChange> {
    todo!()
}

/// Detects a suspicious wipe: a fresh source went from >=1 demand to 0 with
/// no new receipt. Caller suppresses "cleared" toasts for that source.
pub fn looks_like_wipe(old: &FeeSnapshot, new: &FeeSnapshot) -> bool {
    todo!()
}
