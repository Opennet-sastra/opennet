//! Thin read-only facade over sastrakit for fees. Per user spec, sastrakit
//! owns background fetching, persistence, priority and change events; this
//! service only reads the cached snapshot, subscribes to updates, and asks
//! for an on-demand refresh. No parsing, no diffing, no UI here.
//!
//! Until sastrakit grows fee data (requirements #9, #17) every method maps
//! to `FeeError::NotSupportedYet` / `None`.

use sastrakit_legacy::SyncService;

use super::change::NotifyLedger;
use super::model::{FeeSnapshot, FeeSource};

/// Official payment portal; opened in the system browser, never a webview.
pub const PAYMENT_PORTAL_URL: &str = "https://webstream.sastra.edu/sastrapwi/";

/// Errors shown to the user (banner copy lives in `ui::banners`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FeeError {
    NotSupportedYet,
    SessionExpired,
    /// Network/portal down; cached snapshot stays visible.
    Offline,
    /// Portal markup changed for one source.
    Parse(FeeSource),
}

/// One update pushed by sastrakit after it stores a new fee snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct FeeUpdate {
    /// Monotonic per-user sequence; acknowledged once handled.
    pub seq: u64,
    /// Snapshot before this update (`None` on first-ever fetch).
    pub previous: Option<FeeSnapshot>,
    pub current: FeeSnapshot,
}

/// App-facing fee reader.
#[derive(Clone)]
pub struct FeeService {
    sync: SyncService,
}

impl FeeService {
    /// Wraps the app-wide `SyncService` from context.
    pub fn new(sync: SyncService) -> Self {
        todo!()
    }

    /// Last persisted snapshot, shown instantly on launch/offline.
    pub fn cached(&self) -> Option<FeeSnapshot> {
        todo!()
    }

    /// Next update sastrakit has not seen acknowledged (replays unacked
    /// updates after a restart, so changes made while closed still toast).
    pub async fn next_update(&self) -> Result<FeeUpdate, FeeError> {
        todo!()
    }

    /// Tell sastrakit update `seq` was handled; it will not be replayed.
    pub fn acknowledge(&self, seq: u64) {
        todo!()
    }

    /// Ask sastrakit to refresh fees now (pull-to-refresh); it schedules
    /// and persists, and the result arrives via `next_update`.
    pub async fn request_refresh(&self) -> Result<(), FeeError> {
        todo!()
    }

    /// Latest per-source error, if the last attempt failed.
    pub fn last_error(&self) -> Option<FeeError> {
        todo!()
    }

    /// Toast ledger, stored in sastrakit's app-state store.
    pub fn load_ledger(&self) -> NotifyLedger {
        todo!()
    }

    /// Persist the toast ledger.
    pub fn save_ledger(&self, ledger: &NotifyLedger) {
        todo!()
    }
}

/// Open the payment portal in the system browser.
pub fn open_payment_portal() -> Result<(), String> {
    todo!()
}

/// Today's IST date (the only clock read in the feature).
pub fn today_ist() -> super::model::FeeDate {
    todo!()
}
