//! Reactive settings state shared by the screen and its section components.

use dioxus::prelude::*;

use super::model::{ActionId, PrefKey, Prefs};

#[derive(Clone, Copy, PartialEq)]
pub struct SettingsState {
    pub prefs: Signal<Prefs>,
    /// `None` until measured; refreshed after `ClearCache`.
    pub cache_bytes: Signal<Option<u64>>,
    /// Action awaiting confirmation (drives `ConfirmDialog.open`).
    pub pending_confirm: Signal<Option<ActionId>>,
    /// Action currently running (drives `ConfirmDialog.busy`, disables rows).
    pub busy: Signal<Option<ActionId>>,
}

/// Create state: load prefs synchronously, measure cache in the background.
pub fn use_settings_state() -> SettingsState {
    todo!()
}

/// Flip a toggle optimistically and persist; revert + toast on failure.
pub fn set_toggle(_state: SettingsState, _key: PrefKey, _value: bool) {
    todo!()
}

/// Row tap: destructive actions open the confirm dialog, others run directly.
pub fn request_action(_state: SettingsState, _action: ActionId) {
    todo!()
}

/// Confirmed: run the action; on Logout reset app state and go to `Route::Login`.
pub async fn run_action(_state: SettingsState, _action: ActionId) {
    todo!()
}
