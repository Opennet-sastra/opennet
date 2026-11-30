//! Persists the theme mode to a small file in the app data dir.
//! Missing from sastrakit: its `Storage` is in-memory only, so UI preferences
//! are stored here with a plain file read/write.

use super::provider::ThemeMode;

/// Reads the saved mode; returns `ThemeMode::Auto` when absent/corrupt.
pub fn load_mode() -> ThemeMode {
    todo!()
}

/// Writes the mode. Errors are logged, never surfaced to the UI.
pub fn save_mode(mode: ThemeMode) {
    todo!()
}
