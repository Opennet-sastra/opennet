//! The app-wide account context: the Google session and its Supabase profile.

use dioxus::prelude::*;

use super::model::{GoogleUser, Profile, Session};
use super::service::{self, TokenError};
use crate::features::campus_map::presence_server;

/// Provided once by `AppRoot`. `Copy`: a bundle of signals.
#[derive(Clone, Copy)]
pub struct AccountState {
    session: Signal<Option<Session>>,
    profile: Signal<Option<Profile>>,
    /// Why the profile could not be read, when it could not.
    profile_error: Signal<Option<String>>,
    /// "Skip for now" on the Welcome screen (this run only, while in development).
    skipped: Signal<bool>,
}

/// Loads the stored session (synchronously, so the first screen is right) and
/// refreshes it plus the profile in the background. Call in `AppRoot`.
pub fn use_account_provider() -> AccountState {
    let state = use_context_provider(|| AccountState {
        session: Signal::new(service::load_session()),
        profile: Signal::new(None),
        profile_error: Signal::new(None),
        skipped: Signal::new(false),
    });
    use_hook(move || {
        spawn(async move { state.restore().await });
    });
    state
}

/// The account context. Panics outside `AppRoot`.
pub fn use_account() -> AccountState {
    use_context::<AccountState>()
}

impl AccountState {
    pub fn user(&self) -> Option<GoogleUser> {
        self.session.read().as_ref().map(|s| s.user.clone())
    }

    pub fn signed_in(&self) -> bool {
        self.session.read().is_some()
    }

    /// Past the Welcome screen: signed in, or skipped for this run.
    pub fn passed_welcome(&self) -> bool {
        self.signed_in() || *self.skipped.read()
    }

    pub fn profile(&self) -> Option<Profile> {
        self.profile.read().clone()
    }

    pub fn profile_error(&self) -> Option<String> {
        self.profile_error.read().clone()
    }

    pub fn skip(mut self) {
        self.skipped.set(true);
    }

    /// Runs Google sign-in (native sheet or browser), then loads the profile.
    /// With friends on the MongoDB service (dev builds), only SASTRA student
    /// accounts (`<reg no>@sastra.ac.in`) are kept: any other is signed out
    /// again at once.
    pub async fn sign_in(mut self) -> Result<(), String> {
        let session = service::sign_in_with_google().await?;
        if crate::features::friends::cloud::active()
            && crate::features::friends::cloud::student_reg(&session.user.email).is_none()
        {
            service::sign_out(&session).await;
            return Err(crate::features::friends::cloud::STUDENTS_ONLY.to_owned());
        }
        self.session.set(Some(session));
        self.load_profile().await;
        Ok(())
    }

    pub async fn sign_out(mut self) {
        let current = self.session.read().clone();
        if let Some(session) = current {
            presence_server::forget(&session.access_token).await;
            service::sign_out(&session).await;
        }
        self.session.set(None);
        self.profile.set(None);
        self.profile_error.set(None);
    }

    /// Deletes everything our servers keep about me, then signs out here.
    /// The friends service goes first: it needs an account that still exists.
    /// On an error I stay signed in, and trying again finishes the job.
    pub async fn delete_account(mut self) -> Result<(), String> {
        let session = self
            .fresh_session()
            .await
            .ok_or("Sign in with Google again, then delete your account.")?;
        presence_server::delete_account(&session.access_token).await?;
        service::delete_account(&session).await?;
        service::clear_session();
        presence_server::clear_caches();
        self.session.set(None);
        self.profile.set(None);
        self.profile_error.set(None);
        Ok(())
    }

    /// A session whose access token is valid for a while, for API calls.
    /// `None` when signed out; a rejected refresh token signs out.
    pub async fn fresh_session(mut self) -> Option<Session> {
        let mut current = self.session.read().clone()?;
        // The background process (campus presence) refreshes too, which
        // rotates the refresh token: prefer its newer copy on disk.
        if let Some(stored) = service::load_session() {
            if stored.expires_at > current.expires_at {
                self.session.set(Some(stored.clone()));
                current = stored;
            }
        }
        match service::fresh(&current).await {
            Ok(session) => {
                if session != current {
                    self.session.set(Some(session.clone()));
                }
                Some(session)
            }
            Err(TokenError::Rejected(e)) => {
                log::warn!("account: session no longer valid, signing out: {e}");
                service::clear_session();
                self.session.set(None);
                self.profile.set(None);
                None
            }
            // Offline: keep the session; callers fail their own request.
            Err(TokenError::Unreachable(e)) => {
                log::info!("account: could not refresh now: {e}");
                Some(current)
            }
        }
    }

    /// Re-reads the profile (e.g. after changing ghost mode).
    pub async fn reload_profile(self) {
        self.load_profile().await;
    }

    async fn restore(self) {
        if self.signed_in() {
            self.load_profile().await;
        }
    }

    async fn load_profile(mut self) {
        let Some(session) = self.fresh_session().await else {
            return;
        };
        match service::fetch_profile(&session).await {
            Ok(profile) => {
                self.profile_error.set(
                    profile.is_none().then(|| {
                        "No profile row yet (the sign-up trigger did not run).".to_owned()
                    }),
                );
                self.profile.set(profile);
            }
            Err(e) => self.profile_error.set(Some(e)),
        }
    }
}
