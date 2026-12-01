//! Fees screen UI. Built only from `crate::ui` primitives; every component
//! reads `state::use_fees()` instead of prop-drilling snapshots.

pub mod balance_card; // total due, overdue, next due date, Pay now
pub mod banners; // stale / error / processing / not-supported notices
pub mod demand_row; // one demand: title, amount, due label, New/Updated badge
pub mod due_list; // demands grouped by category
pub mod receipt_filter; // category chips for receipts
pub mod receipt_list; // payments newest first
pub mod receipt_row; // one receipt
pub mod screen; // FeesScreen

pub use screen::FeesScreen;
