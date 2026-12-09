//! Pure snapshot diffing. No IO, no clock, no UI.
//!
//! Rules (see doc "Change detection"):
//! - `old == None` (first-ever load): returns no changes (baseline only).
//! - Demands are matched by `FeeId`; receipts by `ReceiptId`.
//! - Removals/clears are only reported for sources listed in
//!   `new.fresh_sources`; a failed source never yields "cleared".
//! - Title/whitespace/case differences are not changes.

use std::collections::HashSet;

use super::change::FeeChange;
use super::model::{FeeDemand, FeeSnapshot, FeeSource, Receipt};

/// All changes from `old` to `new`, in stable order: new demands, amount,
/// due-date, status, cleared, receipts.
pub fn diff_snapshots(old: Option<&FeeSnapshot>, new: &FeeSnapshot) -> Vec<FeeChange> {
    let Some(old) = old else {
        return Vec::new();
    };
    let mut changed: Vec<FeeChange> = new
        .demands
        .iter()
        .filter_map(|n| {
            old.demands
                .iter()
                .find(|o| o.id == n.id)
                .map(|o| diff_demand(o, n))
        })
        .flatten()
        .collect();
    // Stable: amount, then due date, then status (demand order kept inside each).
    changed.sort_by_key(|c| match c {
        FeeChange::AmountChanged { .. } => 0,
        FeeChange::DueDateChanged { .. } => 1,
        _ => 2,
    });

    // A source that had never been fetched before (first sync of the hostel
    // page, first receipts fetch) is a baseline for that source, not news.
    let mut out = added_demands(&old.demands, &new.demands);
    out.retain(|c| match c {
        FeeChange::NewDemand { id, .. } => new
            .demands
            .iter()
            .find(|d| d.id == *id)
            .is_some_and(|d| old.fresh_sources.contains(&d.source)),
        _ => true,
    });
    out.extend(changed);
    out.extend(cleared_demands(old, new));
    if old.fresh_sources.contains(&FeeSource::Receipts)
        && new.fresh_sources.contains(&FeeSource::Receipts)
    {
        out.extend(added_receipts(&old.receipts, &new.receipts));
    }
    out
}

/// Changes for demands present in both snapshots (amount, due date, status).
pub fn diff_demand(old: &FeeDemand, new: &FeeDemand) -> Vec<FeeChange> {
    let mut out = Vec::new();
    if old.amount != new.amount {
        out.push(FeeChange::AmountChanged {
            id: new.id.clone(),
            title: new.title.clone(),
            old: old.amount,
            new: new.amount,
        });
    }
    if old.due != new.due {
        out.push(FeeChange::DueDateChanged {
            id: new.id.clone(),
            title: new.title.clone(),
            old: old.due,
            new: new.due,
        });
    }
    if old.status != new.status {
        out.push(FeeChange::StatusChanged {
            id: new.id.clone(),
            title: new.title.clone(),
            old: old.status,
            new: new.status,
        });
    }
    out
}

/// Demands in `new` whose id is absent from `old`.
pub fn added_demands(old: &[FeeDemand], new: &[FeeDemand]) -> Vec<FeeChange> {
    let known: HashSet<_> = old.iter().map(|d| &d.id).collect();
    new.iter()
        .filter(|d| !known.contains(&d.id))
        .map(|d| FeeChange::NewDemand {
            id: d.id.clone(),
            title: d.title.clone(),
            amount: d.amount,
            due: d.due,
        })
        .collect()
}

/// Fresh demand sources that look wiped (>=1 demand before, 0 now, no new receipt).
fn wiped_sources(old: &FeeSnapshot, new: &FeeSnapshot) -> Vec<FeeSource> {
    if !added_receipts(&old.receipts, &new.receipts).is_empty() {
        return Vec::new();
    }
    [FeeSource::Campus, FeeSource::Hostel]
        .into_iter()
        .filter(|s| new.fresh_sources.contains(s))
        .filter(|s| old.demands.iter().any(|d| d.source == *s))
        .filter(|s| !new.demands.iter().any(|d| d.source == *s))
        .collect()
}

/// Demands in `old` missing from `new`, restricted to fresh sources.
/// Sources that look wiped (see [`looks_like_wipe`]) are skipped.
pub fn cleared_demands(old: &FeeSnapshot, new: &FeeSnapshot) -> Vec<FeeChange> {
    let wiped = wiped_sources(old, new);
    let present: HashSet<_> = new.demands.iter().map(|d| &d.id).collect();
    old.demands
        .iter()
        .filter(|d| new.fresh_sources.contains(&d.source) && !wiped.contains(&d.source))
        .filter(|d| !present.contains(&d.id))
        .map(|d| FeeChange::DemandCleared {
            id: d.id.clone(),
            title: d.title.clone(),
            amount: d.amount,
        })
        .collect()
}

/// Receipts in `new` whose id is absent from `old`; empty if receipts weren't fresh.
/// Freshness lives on the snapshot, so `diff_snapshots` applies that check.
pub fn added_receipts(old: &[Receipt], new: &[Receipt]) -> Vec<FeeChange> {
    let known: HashSet<_> = old.iter().map(|r| &r.id).collect();
    new.iter()
        .filter(|r| !known.contains(&r.id))
        .map(|r| FeeChange::ReceiptAdded {
            id: r.id.clone(),
            particulars: r.particulars.clone(),
            amount: r.amount,
            date: r.date,
        })
        .collect()
}

/// Detects a suspicious wipe: a fresh source went from >=1 demand to 0 with
/// no new receipt. Caller suppresses "cleared" toasts for that source.
pub fn looks_like_wipe(old: &FeeSnapshot, new: &FeeSnapshot) -> bool {
    !wiped_sources(old, new).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::fees::model::{
        DemandStatus, FeeCategory, FeeDate, FeeId, Paise, ReceiptId,
    };

    fn demand(id: &str, amount: i64) -> FeeDemand {
        FeeDemand {
            id: FeeId(id.into()),
            source: FeeSource::Campus,
            category: FeeCategory::Tuition,
            title: id.into(),
            amount: Paise(amount),
            due: Some(FeeDate {
                year: 2026,
                month: 12,
                day: 15,
            }),
            status: DemandStatus::Pending,
        }
    }

    fn receipt(id: &str, amount: i64) -> Receipt {
        Receipt {
            id: ReceiptId(id.into()),
            date: None,
            particulars: id.into(),
            category: FeeCategory::Tuition,
            amount: Paise(amount),
        }
    }

    fn snap(demands: Vec<FeeDemand>, receipts: Vec<Receipt>) -> FeeSnapshot {
        FeeSnapshot {
            demands,
            receipts,
            fresh_sources: vec![FeeSource::Campus, FeeSource::Hostel, FeeSource::Receipts],
            fetched_at_unix: 0,
        }
    }

    #[test]
    fn first_load_is_baseline() {
        let new = snap(vec![demand("a", 100)], vec![receipt("r", 5)]);
        assert!(diff_snapshots(None, &new).is_empty());
    }

    #[test]
    fn amount_edit_is_one_change() {
        let old = snap(vec![demand("a", 100)], vec![]);
        let new = snap(vec![demand("a", 150)], vec![]);
        let c = diff_snapshots(Some(&old), &new);
        assert_eq!(
            c,
            vec![FeeChange::AmountChanged {
                id: FeeId("a".into()),
                title: "a".into(),
                old: Paise(100),
                new: Paise(150)
            }]
        );
    }

    #[test]
    fn title_edit_is_silent() {
        let old = snap(vec![demand("a", 100)], vec![]);
        let mut d = demand("a", 100);
        d.title = "  A  ".into();
        assert!(diff_snapshots(Some(&old), &snap(vec![d], vec![])).is_empty());
    }

    #[test]
    fn due_date_and_status_changes() {
        let old = snap(vec![demand("a", 100)], vec![]);
        let mut d = demand("a", 100);
        d.due = None;
        d.status = DemandStatus::Processing;
        let c = diff_snapshots(Some(&old), &snap(vec![d], vec![]));
        assert!(matches!(c[0], FeeChange::DueDateChanged { new: None, .. }));
        assert!(matches!(c[1], FeeChange::StatusChanged { .. }));
    }

    #[test]
    fn failed_source_never_clears() {
        let old = snap(vec![demand("a", 100), demand("b", 5)], vec![]);
        let mut new = snap(vec![demand("b", 5)], vec![]);
        new.fresh_sources = vec![FeeSource::Hostel];
        assert!(diff_snapshots(Some(&old), &new).is_empty());
        new.fresh_sources = vec![FeeSource::Campus];
        let c = diff_snapshots(Some(&old), &new);
        assert!(matches!(&c[..], [FeeChange::DemandCleared { id, .. }] if id.0 == "a"));
    }

    #[test]
    fn wipe_guard_suppresses_clears_unless_a_receipt_arrived() {
        let old = snap(vec![demand("a", 100)], vec![]);
        let wiped = snap(vec![], vec![]);
        assert!(looks_like_wipe(&old, &wiped));
        assert!(diff_snapshots(Some(&old), &wiped).is_empty());

        let paid = snap(vec![], vec![receipt("r", 100)]);
        assert!(!looks_like_wipe(&old, &paid));
        let c = diff_snapshots(Some(&old), &paid);
        assert!(matches!(c[0], FeeChange::DemandCleared { .. }));
        assert!(matches!(c[1], FeeChange::ReceiptAdded { .. }));
    }

    #[test]
    fn first_fetch_of_a_source_is_baseline() {
        let mut old = snap(vec![], vec![]);
        old.fresh_sources = vec![FeeSource::Campus];
        let mut hostel = demand("h", 5);
        hostel.source = FeeSource::Hostel;
        let new = snap(vec![demand("c", 1), hostel], vec![receipt("r", 1)]);
        let c = diff_snapshots(Some(&old), &new);
        assert!(matches!(&c[..], [FeeChange::NewDemand { id, .. }] if id.0 == "c"));
    }

    #[test]
    fn stale_receipts_source_adds_no_receipts() {
        let old = snap(vec![], vec![]);
        let mut new = snap(vec![], vec![receipt("r", 1)]);
        new.fresh_sources = vec![FeeSource::Campus];
        assert!(diff_snapshots(Some(&old), &new).is_empty());
    }

    #[test]
    fn order_is_new_amount_due_status_cleared_receipts() {
        let old = snap(
            vec![demand("a", 1), demand("gone", 9), demand("c", 1)],
            vec![],
        );
        let mut c2 = demand("c", 1);
        c2.status = DemandStatus::Waived;
        let new = snap(
            vec![demand("a", 2), demand("n", 3), c2],
            vec![receipt("r", 9)],
        );
        let kinds: Vec<_> = diff_snapshots(Some(&old), &new)
            .iter()
            .map(|c| match c {
                FeeChange::NewDemand { .. } => "new",
                FeeChange::AmountChanged { .. } => "amt",
                FeeChange::DueDateChanged { .. } => "due",
                FeeChange::StatusChanged { .. } => "sts",
                FeeChange::DemandCleared { .. } => "clr",
                FeeChange::ReceiptAdded { .. } => "rcp",
            })
            .collect();
        assert_eq!(kinds, ["new", "amt", "sts", "clr", "rcp"]);
    }
}
