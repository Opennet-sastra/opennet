//! Fees screen UI. Built only from `crate::ui` primitives; every component
//! reads `state::use_fees()` instead of prop-drilling snapshots.

pub mod balance_card; // total due, overdue, next due date, Go to Webstream
pub mod banners; // stale / error / processing / not-supported notices
pub mod demand_row; // one demand: title, amount, due label, New/Updated badge
pub mod due_list; // demands grouped by category
pub mod receipt_filter; // category chips for receipts
pub mod receipt_list; // payments newest first
pub mod receipt_row; // one receipt
pub mod screen; // FeesScreen

pub use screen::FeesScreen;

/// DOM id of a demand/receipt row, used to scroll a toast-tapped item into view.
/// Non-alphanumerics become `_` so any portal key is a valid id.
pub(crate) fn dom_id(kind: &str, raw: &str) -> String {
    let clean: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    format!("fee-{kind}-{clean}")
}
