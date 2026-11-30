//! On-device persistence for overrides (single JSON blob, written atomically).

use super::model::OverrideStore;

/// Loads overrides; corrupt/missing file -> empty store (never panics).
pub fn load() -> OverrideStore {
    todo!()
}

/// Saves overrides; returns Err so the UI can roll back the optimistic change.
pub fn save(store: &OverrideStore) -> Result<(), String> {
    todo!()
}

/// Wipes everything (Settings -> clear attendance overrides, and on logout).
pub fn clear() -> Result<(), String> {
    todo!()
}
