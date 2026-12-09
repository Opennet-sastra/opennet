//! Hostel screen state.

use dioxus::prelude::*;

use super::model::{HostelDetails, HostelLogEntry};
use super::service;
use crate::features::attendance::service::AttendanceError;
use crate::features::attendance::state::LoadState;
use crate::features::auth::use_auth;
use crate::features::student_details::use_details;

/// Signals for the hostel screen. Details and log load independently: one
/// failing must not blank the other.
#[derive(Clone, Copy)]
pub struct HostelState {
    pub details: Signal<Option<HostelDetails>>,
    pub log: Signal<Vec<HostelLogEntry>>,
    pub load: Signal<LoadState>,
    pub log_error: Signal<Option<AttendanceError>>,
    /// The sastrakit handle of the signed-in account (`None` if it did not open).
    pub kit: Signal<Option<sastrakit::Sastrakit>>,
}

/// Creates the state, shows cache immediately, then refreshes.
pub fn use_hostel_state() -> HostelState {
    let kit = use_auth().kit();
    // Cache first; each is a local DB read, so only on the first render.
    let details = use_signal(|| kit.as_ref().and_then(service::details_from_portal));
    let log = use_signal(|| kit.as_ref().map(service::stored_log).unwrap_or_default());
    // Day scholars have no hostel log: skip the slow fetch.
    let day_scholar = details.peek().is_none()
        && use_details()
            .get()
            .and_then(|d| d.residence)
            .is_some_and(|r| r == sastrakit::Residence::DayScholar);
    let load = use_signal(|| {
        if day_scholar {
            LoadState::Idle
        } else if log.peek().is_empty() {
            LoadState::Loading
        } else {
            LoadState::Refreshing
        }
    });
    let state = HostelState {
        details,
        log,
        load,
        log_error: use_signal(|| None),
        kit: use_signal(|| kit),
    };
    use_hook(|| {
        if !day_scholar {
            spawn(refresh(state));
        }
    });
    state
}

/// Refreshes details and log; keeps previous data on failure.
pub async fn refresh(state: HostelState) {
    let mut details = state.details;
    let mut log = state.log;
    let mut load = state.load;
    let mut log_error = state.log_error;
    let Some(kit) = state.kit.peek().clone() else {
        log_error.set(Some(AttendanceError::NoSession));
        load.set(LoadState::Failed(AttendanceError::NoSession));
        return;
    };
    load.set(if log.peek().is_empty() {
        LoadState::Loading
    } else {
        LoadState::Refreshing
    });
    // Details come from the normal sync and are already local.
    details.set(service::details_from_portal(&kit));
    match service::fetch_log(&kit).await {
        Ok(rows) => {
            service::save_cached_log(&rows);
            log.set(rows);
            log_error.set(None);
            load.set(LoadState::Ready);
        }
        Err(e) => {
            log_error.set(Some(e.clone()));
            load.set(if log.peek().is_empty() {
                LoadState::Failed(e)
            } else {
                LoadState::Ready
            });
        }
    }
}
