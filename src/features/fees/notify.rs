//! Pure toast planning: filter, dedupe, batch and word fee changes.
//! The state layer shows the result; nothing here touches IO or the clock.

use super::change::{ChangeKey, FeeChange, FeeFocus, FeeToast, NotifyLedger};
use super::logic::{format_date, format_inr};
use super::model::{DemandStatus, FeeDate};

/// Keep at most this many toasted keys.
pub const LEDGER_CAP: usize = 200;
/// Forget toasted keys after this many days.
pub const LEDGER_TTL_DAYS: i64 = 120;
/// Updates arriving within this window are merged into one toast.
pub const COALESCE_MS: u64 = 2_000;
/// Show the individual change wording up to this many changes; above it, a summary.
pub const MAX_DETAILED: usize = 1;

fn date_key(d: Option<FeeDate>) -> String {
    d.map_or_else(
        || "none".to_string(),
        |d| format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
    )
}

fn status_word(s: DemandStatus) -> &'static str {
    match s {
        DemandStatus::Pending => "pending",
        DemandStatus::Processing => "processing",
        DemandStatus::Waived => "waived",
    }
}

/// Fingerprint for dedupe: kind + id + new value (amount, date, status, receipt id).
pub fn change_key(change: &FeeChange) -> ChangeKey {
    ChangeKey(match change {
        FeeChange::NewDemand { id, .. } => format!("new:{}", id.0),
        FeeChange::AmountChanged { id, new, .. } => format!("amt:{}:{}", id.0, new.0),
        FeeChange::DueDateChanged { id, new, .. } => format!("due:{}:{}", id.0, date_key(*new)),
        FeeChange::StatusChanged { id, new, .. } => format!("sts:{}:{}", id.0, status_word(*new)),
        FeeChange::DemandCleared { id, .. } => format!("clr:{}", id.0),
        FeeChange::ReceiptAdded { id, .. } => format!("rcpt:{}", id.0),
    })
}

/// Whether a change kind is toast-worthy at all. StatusChanged to Processing
/// is silent (the user just paid); everything else toasts.
pub fn is_toastworthy(change: &FeeChange) -> bool {
    !matches!(
        change,
        FeeChange::StatusChanged {
            new: DemandStatus::Processing,
            ..
        }
    )
}

/// Drop non-toastworthy changes and those whose key is already in the ledger.
pub fn unseen(changes: &[FeeChange], ledger: &NotifyLedger) -> Vec<FeeChange> {
    changes
        .iter()
        .filter(|c| is_toastworthy(c))
        .filter(|c| {
            let key = change_key(c);
            !ledger.seen.iter().any(|(k, _)| *k == key)
        })
        .cloned()
        .collect()
}

/// Merge a receipt with the demand it cleared into one "payment" item
/// (same amount; the change records carry no category) so one payment is not
/// announced twice. The receipt is kept, the cleared demand dropped.
pub fn pair_payments(changes: Vec<FeeChange>) -> Vec<FeeChange> {
    let mut dropped = vec![false; changes.len()];
    for c in &changes {
        let FeeChange::ReceiptAdded { amount, .. } = c else {
            continue;
        };
        let partner = changes.iter().enumerate().position(|(j, o)| {
            !dropped[j] && matches!(o, FeeChange::DemandCleared { amount: a, .. } if a == amount)
        });
        if let Some(j) = partner {
            dropped[j] = true;
        }
    }
    changes
        .into_iter()
        .zip(dropped)
        .filter_map(|(c, gone)| (!gone).then_some(c))
        .collect()
}

/// Build at most one toast for a batch. `None` when the ledger has no
/// baseline yet (first-ever load) or nothing is left after filtering.
pub fn plan_toast(
    changes: &[FeeChange],
    ledger: &NotifyLedger,
    today: FeeDate,
) -> Option<FeeToast> {
    if !ledger.baselined {
        return None;
    }
    let fresh = unseen(changes, ledger);
    if fresh.is_empty() {
        return None;
    }
    let keys: Vec<ChangeKey> = fresh.iter().map(change_key).collect();
    let paired = pair_payments(fresh);
    let (message, focus) = match paired.as_slice() {
        [one] if MAX_DETAILED >= 1 => (single_message(one, today), focus_for(one)),
        many => (summary_message(many), FeeFocus::Screen),
    };
    Some(FeeToast {
        message,
        tone: tone_for(&paired),
        focus,
        keys,
    })
}

/// Where a toast about this change lands.
pub fn focus_for(change: &FeeChange) -> FeeFocus {
    match change {
        FeeChange::NewDemand { id, .. }
        | FeeChange::AmountChanged { id, .. }
        | FeeChange::DueDateChanged { id, .. }
        | FeeChange::StatusChanged { id, .. } => FeeFocus::Demand(id.clone()),
        FeeChange::ReceiptAdded { id, .. } => FeeFocus::Receipt(id.clone()),
        FeeChange::DemandCleared { .. } => FeeFocus::Screen,
    }
}

/// Wording for a single change, e.g. "New fee: Hostel fee ₹45,000, due 15 Dec".
pub fn single_message(change: &FeeChange, today: FeeDate) -> String {
    match change {
        FeeChange::NewDemand {
            title, amount, due, ..
        } => {
            let mut m = format!("New fee: {title} {}", format_inr(*amount));
            if let Some(d) = due {
                m.push_str(&format!(", due {}", format_date(*d, today)));
            }
            m
        }
        FeeChange::AmountChanged {
            title, old, new, ..
        } => format!(
            "{title} changed: {} → {}",
            format_inr(*old),
            format_inr(*new)
        ),
        FeeChange::DueDateChanged { title, new, .. } => match new {
            Some(d) => format!("{title} is now due {}", format_date(*d, today)),
            None => format!("{title} no longer has a due date"),
        },
        FeeChange::StatusChanged { title, new, .. } => {
            format!("{title} is now {}", status_word(*new))
        }
        FeeChange::DemandCleared { title, .. } => format!("{title} cleared"),
        FeeChange::ReceiptAdded { id, amount, .. } => {
            format!(
                "Payment received: {} (receipt {})",
                format_inr(*amount),
                id.0
            )
        }
    }
}

/// Wording for several changes, e.g. "3 fee updates: 1 new fee, 2 payments received".
pub fn summary_message(changes: &[FeeChange]) -> String {
    let count = |f: fn(&FeeChange) -> bool| changes.iter().filter(|c| f(c)).count();
    let plural =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let kinds: [(usize, &str, &str); 6] = [
        (
            count(|c| matches!(c, FeeChange::NewDemand { .. })),
            "new fee",
            "new fees",
        ),
        (
            count(|c| matches!(c, FeeChange::AmountChanged { .. })),
            "amount change",
            "amount changes",
        ),
        (
            count(|c| matches!(c, FeeChange::DueDateChanged { .. })),
            "due date change",
            "due date changes",
        ),
        (
            count(|c| matches!(c, FeeChange::StatusChanged { .. })),
            "status change",
            "status changes",
        ),
        (
            count(|c| matches!(c, FeeChange::ReceiptAdded { .. })),
            "payment received",
            "payments received",
        ),
        (
            count(|c| matches!(c, FeeChange::DemandCleared { .. })),
            "fee cleared",
            "fees cleared",
        ),
    ];
    let parts: Vec<String> = kinds
        .iter()
        .filter(|(n, _, _)| *n > 0)
        .map(|(n, one, many)| plural(*n, one, many))
        .collect();
    format!(
        "{}: {}",
        plural(changes.len(), "fee update", "fee updates"),
        parts.join(", ")
    )
}

/// Warning if any new demand / increase / earlier due date; Success if only
/// payments or clears; Info otherwise.
pub fn tone_for(changes: &[FeeChange]) -> crate::ui::Tone {
    use crate::ui::Tone;
    let worrying = changes.iter().any(|c| match c {
        FeeChange::NewDemand { .. } => true,
        FeeChange::AmountChanged { old, new, .. } => new > old,
        FeeChange::DueDateChanged { old, new, .. } => match (old, new) {
            (Some(o), Some(n)) => n < o,
            (None, Some(_)) => true,
            _ => false,
        },
        _ => false,
    });
    if worrying {
        Tone::Warning
    } else if !changes.is_empty()
        && changes.iter().all(|c| {
            matches!(
                c,
                FeeChange::ReceiptAdded { .. } | FeeChange::DemandCleared { .. }
            )
        })
    {
        Tone::Success
    } else {
        Tone::Info
    }
}

/// Record shown keys at `now_unix`, then prune by TTL and cap.
pub fn record(ledger: &mut NotifyLedger, keys: &[ChangeKey], now_unix: i64) {
    for key in keys {
        match ledger.seen.iter_mut().find(|(k, _)| k == key) {
            Some(entry) => entry.1 = now_unix,
            None => ledger.seen.push((key.clone(), now_unix)),
        }
    }
    let oldest_kept = now_unix.saturating_sub(LEDGER_TTL_DAYS.saturating_mul(86_400));
    ledger.seen.retain(|(_, at)| *at >= oldest_kept);
    ledger.seen.sort_by_key(|(_, at)| *at);
    if ledger.seen.len() > LEDGER_CAP {
        let excess = ledger.seen.len() - LEDGER_CAP;
        ledger.seen.drain(..excess);
    }
}

/// Mark the first snapshot as the baseline: no toast, all current state "seen".
pub fn mark_baseline(ledger: &mut NotifyLedger) {
    ledger.baselined = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::fees::model::{FeeId, Paise, ReceiptId};
    use crate::ui::Tone;

    const TODAY: FeeDate = FeeDate {
        year: 2026,
        month: 12,
        day: 1,
    };

    fn new_demand(id: &str) -> FeeChange {
        FeeChange::NewDemand {
            id: FeeId(id.into()),
            title: "Hostel fee".into(),
            amount: Paise(4_500_000),
            due: Some(FeeDate {
                year: 2026,
                month: 12,
                day: 15,
            }),
        }
    }

    fn receipt(id: &str, amount: i64) -> FeeChange {
        FeeChange::ReceiptAdded {
            id: ReceiptId(id.into()),
            particulars: "Tuition".into(),
            amount: Paise(amount),
            date: None,
        }
    }

    fn cleared(id: &str, amount: i64) -> FeeChange {
        FeeChange::DemandCleared {
            id: FeeId(id.into()),
            title: "Tuition fee".into(),
            amount: Paise(amount),
        }
    }

    fn baselined() -> NotifyLedger {
        NotifyLedger {
            baselined: true,
            ..Default::default()
        }
    }

    #[test]
    fn nothing_toasts_before_baseline() {
        assert!(plan_toast(&[new_demand("a")], &NotifyLedger::default(), TODAY).is_none());
    }

    #[test]
    fn same_key_never_toasts_twice() {
        let mut ledger = baselined();
        let changes = [new_demand("a")];
        let toast = plan_toast(&changes, &ledger, TODAY).expect("first toast");
        record(&mut ledger, &toast.keys, 1_000);
        assert!(plan_toast(&changes, &ledger, TODAY).is_none());
    }

    #[test]
    fn processing_is_silent() {
        let c = FeeChange::StatusChanged {
            id: FeeId("a".into()),
            title: "x".into(),
            old: DemandStatus::Pending,
            new: DemandStatus::Processing,
        };
        assert!(plan_toast(&[c], &baselined(), TODAY).is_none());
    }

    #[test]
    fn batch_is_one_toast_with_summary() {
        let changes = [new_demand("a"), receipt("r1", 5), receipt("r2", 6)];
        let t = plan_toast(&changes, &baselined(), TODAY).expect("toast");
        assert_eq!(t.message, "3 fee updates: 1 new fee, 2 payments received");
        assert_eq!(t.focus, FeeFocus::Screen);
        assert_eq!(t.tone, Tone::Warning);
        assert_eq!(t.keys.len(), 3);
    }

    #[test]
    fn payment_pair_is_one_message() {
        let changes = [cleared("a", 500), receipt("12345", 500)];
        let t = plan_toast(&changes, &baselined(), TODAY).expect("toast");
        assert_eq!(t.message, "Payment received: ₹5 (receipt 12345)");
        assert_eq!(t.focus, FeeFocus::Receipt(ReceiptId("12345".into())));
        assert_eq!(t.tone, Tone::Success);
        assert_eq!(t.keys.len(), 2);
    }

    #[test]
    fn wording() {
        assert_eq!(
            single_message(&new_demand("a"), TODAY),
            "New fee: Hostel fee ₹45,000, due 15 Dec"
        );
        let amt = FeeChange::AmountChanged {
            id: FeeId("a".into()),
            title: "Tuition fee".into(),
            old: Paise(5_200_000),
            new: Paise(5_450_000),
        };
        assert_eq!(
            single_message(&amt, TODAY),
            "Tuition fee changed: ₹52,000 → ₹54,500"
        );
        let none = FeeChange::DueDateChanged {
            id: FeeId("a".into()),
            title: "Mess fee".into(),
            old: None,
            new: None,
        };
        assert_eq!(
            single_message(&none, TODAY),
            "Mess fee no longer has a due date"
        );
        assert_eq!(
            single_message(&cleared("a", 1), TODAY),
            "Tuition fee cleared"
        );
    }

    #[test]
    fn ledger_is_capped_and_expires() {
        let mut ledger = baselined();
        let keys: Vec<_> = (0..250).map(|i| ChangeKey(format!("k{i}"))).collect();
        record(&mut ledger, &keys, 1_000);
        assert_eq!(ledger.seen.len(), LEDGER_CAP);
        let later = 1_000 + (LEDGER_TTL_DAYS + 1) * 86_400;
        record(&mut ledger, &[ChangeKey("fresh".into())], later);
        assert_eq!(ledger.seen.len(), 1);
    }

    #[test]
    fn keys_include_new_value() {
        let a = FeeChange::AmountChanged {
            id: FeeId("a".into()),
            title: "t".into(),
            old: Paise(1),
            new: Paise(2),
        };
        assert_eq!(change_key(&a).0, "amt:a:2");
        assert_eq!(change_key(&receipt("9", 1)).0, "rcpt:9");
    }
}
