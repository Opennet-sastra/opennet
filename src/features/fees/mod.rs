//! Fees feature: outstanding demands, due dates, payment receipts, and
//! on-screen toasts when fee data changes.
//! Not yet wired into main.rs; `Route::Fees` must be added by the shell.
//!
//! Layering: `model`/`change` (plain data) <- `logic`, `diff`, `notify`
//! (pure, no IO, no UI) <- `service` (sastrakit reads + subscriptions)
//! <- `state` (signals, app-wide notifier) <- `ui`.

pub mod change; // change records produced by diffing two snapshots
pub mod diff; // pure: old snapshot vs new snapshot -> Vec<FeeChange>
pub mod logic; // pure: due states, totals, money/date formatting, home tile
pub mod model; // fee demands, receipts, snapshots, money in paise
pub mod notify; // pure: which changes toast, dedupe ledger, batching, wording
pub mod reminder; // pure: fees due within 2 days or overdue (banner + evening notification)
pub mod service; // thin facade over sastrakit: cached snapshot + update stream
pub mod state; // signals + the app-level change notifier
pub mod ui; // fees screen and sections

pub use ui::FeesScreen;
