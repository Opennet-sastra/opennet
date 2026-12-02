//! Reactive home state: one memo over the shared portal/public signals, plus small async bits.

use dioxus::prelude::*;
use sastrakit_legacy::{PortalData, PublicData};

use super::model::{HomePrefs, HomeSummary};

/// Handles the home UI reads; cloned cheaply into widgets.
#[derive(Clone, Copy)]
pub struct HomeState {
    /// Derived dashboard; recomputed only when portal/public/prefs change.
    pub summary: Memo<HomeSummary>,
    pub prefs: Signal<HomePrefs>,
    /// Unread notifications + friend requests; keeps last value on error.
    pub inbox_unread: Signal<u32>,
    /// Total registered users for the footer; `None` until fetched.
    pub user_count: Signal<Option<u32>>,
    pub refreshing: Signal<bool>,
}

/// Create home state from the app-wide data signals (cache-first, no blocking fetch).
pub fn use_home_state(
    _portal: ReadSignal<PortalData>,
    _public: ReadSignal<PublicData>,
) -> HomeState {
    todo!()
}

/// Load persisted home preferences (show GPA) from local storage.
pub fn load_prefs() -> HomePrefs {
    todo!()
}

/// Persist home preferences.
pub fn save_prefs(_prefs: HomePrefs) {
    todo!()
}

/// Pull-to-refresh: one portal sync plus an inbox refresh, run concurrently.
pub async fn refresh(_state: HomeState) {
    todo!()
}

/// Fetch the unread inbox count from the backend.
pub async fn fetch_inbox_unread() -> Result<u32, String> {
    todo!()
}

/// Fetch the footer user count at most once per app run.
pub async fn fetch_user_count_once() -> Option<u32> {
    todo!()
}
