//! Settings I/O: device prefs in local storage, cache stats, logout.
//! Theme mode is persisted by `crate::ui::use_theme()`, not here.

use super::model::Prefs;

/// Load device-level prefs; missing/corrupt storage yields defaults.
pub fn load_prefs() -> Prefs {
    todo!()
}

/// Persist device-level prefs. Not namespaced per user: logout keeps them.
pub fn save_prefs(_prefs: &Prefs) -> Result<(), String> {
    todo!()
}

/// Bytes used by cached portal/public data (shown in Data & storage).
pub async fn cache_size() -> Result<u64, String> {
    todo!()
}

/// Drop cached portal/public data but keep the session; next open refetches.
pub async fn clear_cache() -> Result<(), String> {
    todo!()
}

/// One sastrakit call that wipes credentials, session and cached data
/// (sastrakit requirement #5). Device prefs and theme stay.
pub async fn logout() -> Result<(), String> {
    todo!()
}

/// App version string for About.
pub fn app_version() -> &'static str {
    todo!()
}

/// Human-readable size, e.g. "4.2 MB".
pub fn format_bytes(_bytes: u64) -> String {
    todo!()
}
