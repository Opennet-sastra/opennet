//! The app-wide auth context: one sastrakit handle plus session flags.

use dioxus::prelude::*;
use sastrakit::{Event, Sastrakit, SyncOptions};
use tokio::sync::broadcast::error::RecvError;

use super::logic::LoginFailure;
use super::service::{self, KitHandle};

/// Provided once by `AppRoot`. `Copy`: it is a bundle of signals.
#[derive(Clone, Copy)]
pub struct AuthState {
    /// The open handle; replaced after sign-out (the vault key is deleted).
    handle: Signal<Option<KitHandle>>,
    /// Why opening failed, when it did (shown as a full-screen error).
    open_error: Signal<Option<String>>,
    logged_in: Signal<bool>,
    /// sastrakit reported the stored password was rejected (hard failure).
    credentials_invalid: Signal<bool>,
}

/// Opens sastrakit once and provides the context. Call in `AppRoot`.
pub fn use_auth_provider() -> AuthState {
    let state = use_context_provider(|| {
        let (handle, error) = match service::open_kit() {
            Ok(h) => (Some(h), None),
            Err(e) => (None, Some(e)),
        };
        let logged_in = handle.as_ref().is_some_and(|h| h.kit.is_logged_in());
        AuthState {
            handle: Signal::new(handle),
            open_error: Signal::new(error),
            logged_in: Signal::new(logged_in),
            credentials_invalid: Signal::new(false),
        }
    });
    // Follows the current handle, so it re-subscribes after sign-out.
    use_resource(move || async move {
        let Some(kit) = state.kit() else { return };
        let mut events = kit.subscribe();
        let mut flag = state.credentials_invalid;
        loop {
            match events.recv().await {
                Ok(Event::CredentialsInvalid) => flag.set(true),
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            }
        }
    });
    state
}

/// The auth context. Panics outside `AppRoot`.
pub fn use_auth() -> AuthState {
    use_context::<AuthState>()
}

impl AuthState {
    /// The current sastrakit handle, or `None` if opening failed.
    pub fn kit(&self) -> Option<Sastrakit> {
        self.handle.read().as_ref().map(|h| h.kit.clone())
    }

    pub fn open_error(&self) -> Option<String> {
        self.open_error.read().clone()
    }

    pub fn logged_in(&self) -> bool {
        *self.logged_in.read()
    }

    /// True while the "your password changed" dialog should be shown.
    pub fn credentials_invalid(&self) -> bool {
        *self.credentials_invalid.read() && self.logged_in()
    }

    /// Signs in (captcha solved on-device), remembers the register number and
    /// starts a background sync. Never logs the password.
    pub async fn sign_in(mut self, reg_no: &str, password: &str) -> Result<(), LoginFailure> {
        let Some(kit) = self.kit() else {
            return Err(LoginFailure::Other("the app storage is not open".into()));
        };
        kit.login(reg_no, password)
            .await
            .map_err(|e| LoginFailure::from_error(&e))?;
        service::save_last_reg_no(reg_no);
        self.credentials_invalid.set(false);
        self.logged_in.set(true);
        self.start_sync();
        Ok(())
    }

    /// Syncs in the background without blocking navigation. A hard failure
    /// reaches the UI through the `CredentialsInvalid` event (and is re-checked
    /// here as a backstop); everything else is already stored per resource.
    pub fn start_sync(mut self) {
        let Some(kit) = self.kit() else { return };
        // Not tied to the calling screen: Login unmounts right after sign-in.
        dioxus::core::spawn_forever(async move {
            if let Err(e) = kit.sync(SyncOptions::default()).await {
                log::warn!("auth: background sync failed: {e}");
            }
            if kit.credentials_invalid() {
                self.credentials_invalid.set(true);
            }
        });
    }

    /// Wipes local data, deletes the vault key, then opens a fresh handle so
    /// the next sign-in works. The caller navigates to Login.
    pub async fn sign_out(mut self) -> Result<(), String> {
        let current = self.handle.read().clone();
        if let Some(handle) = current {
            service::wipe(&handle).await?;
        }
        match service::open_kit() {
            Ok(fresh) => {
                self.handle.set(Some(fresh));
                self.open_error.set(None);
            }
            Err(e) => {
                self.handle.set(None);
                self.open_error.set(Some(e));
            }
        }
        self.credentials_invalid.set(false);
        self.logged_in.set(false);
        Ok(())
    }
}
