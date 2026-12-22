//! App-wide details context, so other features (mess, friends, …) can read
//! the answers without touching storage.

use dioxus::prelude::*;

use super::model::{DetailsInput, StudentDetails};
use super::service;
use crate::features::auth::state::AuthState;
use crate::features::auth::use_auth;

/// Provided once by `AppRoot`, after the auth context. `Copy`.
#[derive(Clone, Copy)]
pub struct DetailsState {
    auth: AuthState,
    /// `None` while signed out or not loaded yet.
    details: Signal<Option<StudentDetails>>,
    /// The edit sheet is open (from the prompt or from Settings).
    editing: Signal<bool>,
}

/// Loads the details whenever the signed-in account changes.
pub fn use_details_provider() -> DetailsState {
    let auth = use_auth();
    let state = use_context_provider(|| DetailsState {
        auth,
        details: Signal::new(None),
        editing: Signal::new(false),
    });
    use_effect(move || {
        let logged_in = auth.logged_in();
        let mut details = state.details;
        if !logged_in {
            details.set(None);
            return;
        }
        let Some(kit) = auth.kit() else { return };
        match service::load(&kit) {
            Ok(d) => details.set(Some(d)),
            Err(e) => log::warn!("details: {e}"),
        }
    });
    state
}

/// The details context. Panics outside `AppRoot`.
pub fn use_details() -> DetailsState {
    use_context::<DetailsState>()
}

impl DetailsState {
    fn kit(&self) -> Result<sastrakit::Sastrakit, String> {
        self.auth
            .kit()
            .ok_or_else(|| "The app storage is not open.".into())
    }

    pub fn get(&self) -> Option<StudentDetails> {
        self.details.read().clone()
    }

    /// True only when the student said (or the portal says) they are a day
    /// scholar; unknown counts as a hosteller so nothing is hidden by mistake.
    pub fn is_day_scholar(&self) -> bool {
        self.details
            .read()
            .as_ref()
            .is_some_and(|d| d.residence == Some(sastrakit::Residence::DayScholar))
    }

    /// The stated gender (`None` until answered).
    pub fn gender(&self) -> Option<super::model::Gender> {
        self.details.read().as_ref().and_then(|d| d.gender)
    }

    pub fn editing(&self) -> bool {
        *self.editing.read()
    }

    pub fn open_editor(mut self) {
        self.editing.set(true);
    }

    pub fn close_editor(mut self) {
        self.editing.set(false);
    }

    /// Saves only the DOB and refreshes the cached copy.
    pub fn save_dob(mut self, dob: sastrakit::NaiveDate) -> Result<(), String> {
        let kit = self.kit()?;
        service::save_dob(&kit, dob)?;
        self.details.set(Some(service::load(&kit)?));
        Ok(())
    }

    /// Saves and refreshes the cached copy.
    pub fn save(mut self, input: &DetailsInput) -> Result<(), String> {
        let kit = self.kit()?;
        service::save(&kit, input)?;
        self.details.set(Some(service::load(&kit)?));
        Ok(())
    }
}
