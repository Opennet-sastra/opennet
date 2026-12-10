//! Reactive settings state shared by the screen and its section components.

use dioxus::prelude::*;

use super::model::{ActionId, PrefKey, Prefs};
use super::service;
use crate::background::prefs::TestStart;
use crate::features::auth::state::AuthState;
use crate::features::auth::use_auth;
use crate::ui::layout::toast_host::ToastHandle;
use crate::ui::layout::{use_toast, Route};
use crate::ui::theme::Tone;

#[derive(Clone, Copy)]
pub struct SettingsState {
    pub prefs: Signal<Prefs>,
    /// `None` until measured; refreshed after `ClearCache`.
    pub cache_bytes: Signal<Option<u64>>,
    /// Action awaiting confirmation (drives `ConfirmDialog.open`).
    pub pending_confirm: Signal<Option<ActionId>>,
    /// Action currently running (drives `ConfirmDialog.busy`, disables rows).
    pub busy: Signal<Option<ActionId>>,
    auth: AuthState,
    pub(super) toast: ToastHandle,
}

// `AuthState` is not `PartialEq`; the signals identify the state.
impl PartialEq for SettingsState {
    fn eq(&self, other: &Self) -> bool {
        self.prefs == other.prefs
            && self.cache_bytes == other.cache_bytes
            && self.pending_confirm == other.pending_confirm
            && self.busy == other.busy
            && self.toast == other.toast
    }
}

/// Create state: load prefs synchronously, measure cache in the background.
pub fn use_settings_state() -> SettingsState {
    let auth = use_auth();
    let toast = use_toast();
    let state = SettingsState {
        prefs: use_signal(service::load_prefs),
        cache_bytes: use_signal(|| None),
        pending_confirm: use_signal(|| None),
        busy: use_signal(|| None),
        auth,
        toast,
    };
    use_hook(move || {
        let mut cache_bytes = state.cache_bytes;
        spawn(async move {
            // Unsupported sizes just stay unknown.
            cache_bytes.set(service::cache_size().await.ok());
        });
    });
    state
}

/// Flip a toggle optimistically and persist; revert + toast on failure.
pub fn set_toggle(state: SettingsState, key: PrefKey, value: bool) {
    let mut prefs = state.prefs;
    let before = prefs.peek().get(key);
    prefs.write().set(key, value);
    let snapshot = prefs.peek().clone();
    if let Err(e) = service::save_prefs(&snapshot) {
        prefs.write().set(key, before);
        state.toast.show(e, Tone::Danger);
    }
}

/// Row tap: destructive actions open the confirm dialog, others run directly.
pub fn request_action(state: SettingsState, action: ActionId) {
    if state.busy.peek().is_some() {
        return;
    }
    if action.is_destructive() {
        let mut pending = state.pending_confirm;
        pending.set(Some(action));
    } else {
        spawn(run_action(state, action));
    }
}

/// Confirmed: run the action; on Logout reset app state and go to `Route::Login`.
pub async fn run_action(state: SettingsState, action: ActionId) {
    let mut busy = state.busy;
    busy.set(Some(action));
    let result = match action {
        ActionId::Logout => service::logout(state.auth).await,
        ActionId::ClearCache => {
            let cleared = service::clear_cache().await;
            let mut bytes = state.cache_bytes;
            bytes.set(service::cache_size().await.ok());
            cleared
        }
        ActionId::TestRollcall | ActionId::TestDaily => {
            let job = if action == ActionId::TestRollcall {
                "test_rollcall"
            } else {
                "test_daily"
            };
            let (start, message) = crate::background::prefs::run_test(job).await;
            let tone = match start {
                TestStart::Started => Tone::Info,
                TestStart::Warning => Tone::Warning,
                TestStart::Failed => Tone::Danger,
            };
            state.toast.show(message, tone);
            Ok(())
        }
    };
    match result {
        Ok(()) if action == ActionId::Logout => {
            // Another signed-in account may be next; otherwise sign in again.
            if state.auth.logged_in() {
                navigator().replace(Route::Home {});
            } else {
                navigator().replace(Route::Login {});
            }
        }
        Ok(()) if action == ActionId::ClearCache => {
            state.toast.show("Cache cleared.", Tone::Success);
        }
        Ok(()) => {} // tests toast their own message
        Err(e) => state.toast.show(e, Tone::Danger),
    }
    busy.set(None);
    let mut pending = state.pending_confirm;
    pending.set(None);
}
