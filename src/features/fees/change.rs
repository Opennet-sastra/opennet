//! What changed between two snapshots. Produced by `diff`, consumed by `notify`.

use super::model::{DemandStatus, FeeDate, FeeId, Paise, ReceiptId};

/// One detected change. Carries the display fields so `notify` needs no lookups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeeChange {
    /// Demand id not present in the previous snapshot.
    NewDemand {
        id: FeeId,
        title: String,
        amount: Paise,
        due: Option<FeeDate>,
    },
    /// Same id, different amount in paise.
    AmountChanged {
        id: FeeId,
        title: String,
        old: Paise,
        new: Paise,
    },
    /// Same id, different parsed due date (None <-> Some counts).
    DueDateChanged {
        id: FeeId,
        title: String,
        old: Option<FeeDate>,
        new: Option<FeeDate>,
    },
    /// Same id, status transition (e.g. Pending -> Processing).
    StatusChanged {
        id: FeeId,
        title: String,
        old: DemandStatus,
        new: DemandStatus,
    },
    /// Demand gone from a freshly fetched source (paid or withdrawn).
    DemandCleared {
        id: FeeId,
        title: String,
        amount: Paise,
    },
    /// Receipt number not present before.
    ReceiptAdded {
        id: ReceiptId,
        particulars: String,
        amount: Paise,
        date: Option<FeeDate>,
    },
}

/// Dedupe fingerprint: kind + id + the new value. Same change => same key.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChangeKey(pub String);

/// Where a toast tap should land.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeeFocus {
    /// Open the fees screen at the top.
    Screen,
    Demand(FeeId),
    Receipt(ReceiptId),
}

/// Planned toast: one per batch of changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeeToast {
    pub message: String,
    pub tone: crate::ui::Tone,
    pub focus: FeeFocus,
    /// Keys to record in the ledger once shown.
    pub keys: Vec<ChangeKey>,
}

/// Toasted-change history, persisted through sastrakit's app-state store.
/// Bounded: newest `notify::LEDGER_CAP` keys, entries older than
/// `notify::LEDGER_TTL_DAYS` dropped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NotifyLedger {
    /// (key, unix seconds when toasted)
    pub seen: Vec<(ChangeKey, i64)>,
    /// True once a baseline snapshot has been recorded (first load done).
    pub baselined: bool,
}
