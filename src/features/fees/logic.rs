//! Pure fee math: due states, totals, grouping, formatting, home tile value.
//! `today` is always passed in (IST local date) so everything is testable.

use super::model::{FeeCategory, FeeDate, FeeDemand, FeeSnapshot, Paise, Receipt};

/// A demand is "due soon" when due within this many days (inclusive).
pub const DUE_SOON_DAYS: i32 = 7;

/// Derived urgency of one demand on `today`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DueState {
    /// Processing or waived: never overdue, excluded from "due".
    NotPayable,
    NoDate,
    Upcoming {
        days_left: i32,
    },
    DueSoon {
        days_left: i32,
    },
    DueToday,
    Overdue {
        days_late: i32,
    },
}

/// Headline numbers for the balance card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FeeTotals {
    /// Sum of Pending demands.
    pub due: Paise,
    /// Part of `due` that is past its due date.
    pub overdue: Paise,
    /// Sum of Processing demands (paid, awaiting verification).
    pub processing: Paise,
    /// Sum of all receipts in the snapshot.
    pub paid: Paise,
    /// Earliest due date among Pending demands with a date (past or future).
    pub next_due: Option<FeeDate>,
}

/// Days from `a` to `b` (negative if `b` is earlier).
pub fn days_between(a: FeeDate, b: FeeDate) -> i32 {
    todo!()
}

/// Urgency of one demand on `today`.
pub fn due_state(demand: &FeeDemand, today: FeeDate) -> DueState {
    todo!()
}

/// Totals over the snapshot on `today`. Integer sums only; saturating.
pub fn totals(snapshot: &FeeSnapshot, today: FeeDate) -> FeeTotals {
    todo!()
}

/// Demands grouped by category, each group sorted overdue-first then by due date
/// (undated last). Groups ordered by highest urgency. Every demand is listed;
/// a Processing item never hides its siblings.
pub fn group_demands(demands: &[FeeDemand], today: FeeDate) -> Vec<(FeeCategory, Vec<FeeDemand>)> {
    todo!()
}

/// Receipts newest first; undated receipts last, ties by receipt id.
pub fn sort_receipts(receipts: &[Receipt]) -> Vec<Receipt> {
    todo!()
}

/// Receipts filtered to the selected categories (empty selection = all).
pub fn filter_receipts(receipts: &[Receipt], selected: &[FeeCategory]) -> Vec<Receipt> {
    todo!()
}

/// "₹1,23,456" (Indian grouping); shows paise only when non-zero ("₹1,234.50").
pub fn format_inr(amount: Paise) -> String {
    todo!()
}

/// "15 Dec 2026" (year omitted when equal to `today`'s year).
pub fn format_date(date: FeeDate, today: FeeDate) -> String {
    todo!()
}

/// Short relative label: "Due today", "Due in 3 days", "Overdue by 2 days".
pub fn due_label(state: DueState) -> Option<String> {
    todo!()
}

/// Value for home's `StatTiles::fee_due_inr`: whole rupees, rounded UP so a
/// due amount is never shown as 0. `None` when no snapshot exists yet.
pub fn home_fee_due_inr(snapshot: Option<&FeeSnapshot>) -> Option<u64> {
    todo!()
}
