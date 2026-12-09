//! Plain fee data. Shapes mirror what the app needs from sastrakit
//! (see doc "Needs from sastrakit"); sastrakit parses, the app never does.

/// Money in integer paise (1 rupee = 100 paise). Never use floats for money.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Paise(pub i64);

/// Calendar date (IST), already parsed by sastrakit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FeeDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

/// Which portal fee page a demand came from. Each source succeeds/fails alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FeeSource {
    Campus,
    Hostel,
    Receipts,
}

/// Display grouping for a demand (mess is split from hostel by sastrakit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FeeCategory {
    Tuition,
    Hostel,
    Mess,
    Exam,
    Other,
}

/// Stable identity of one demand across refreshes. Built by sastrakit from
/// the portal's demand id when present, else source + normalised title +
/// term + occurrence ordinal. Never includes amount or due date.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FeeId(pub String);

/// Stable identity of a receipt: the portal receipt number.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReceiptId(pub String);

/// Lifecycle reported by the portal. "Overdue" is derived, never stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DemandStatus {
    Pending,
    /// Paid on the payment portal, awaiting bank verification.
    Processing,
    Waived,
}

/// One outstanding fee demand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeeDemand {
    pub id: FeeId,
    pub source: FeeSource,
    pub category: FeeCategory,
    pub title: String,
    pub amount: Paise,
    pub due: Option<FeeDate>,
    pub status: DemandStatus,
}

/// One posted payment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub id: ReceiptId,
    pub date: Option<FeeDate>,
    pub particulars: String,
    pub category: FeeCategory,
    pub amount: Paise,
}

/// Everything the fees feature knows at one point in time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FeeSnapshot {
    pub demands: Vec<FeeDemand>,
    pub receipts: Vec<Receipt>,
    /// Sources whose latest fetch succeeded; others carry previous data.
    pub fresh_sources: Vec<FeeSource>,
    pub fetched_at_unix: i64,
}
