//! Hostel screen state.

use dioxus::prelude::*;

use super::model::{HostelDetails, HostelLogEntry};
use crate::features::attendance::service::AttendanceError;
use crate::features::attendance::state::LoadState;

/// Signals for the hostel screen. Details and log load independently: one
/// failing must not blank the other.
#[derive(Clone, Copy)]
pub struct HostelState {
    pub details: Signal<Option<HostelDetails>>,
    pub log: Signal<Vec<HostelLogEntry>>,
    pub load: Signal<LoadState>,
    pub log_error: Signal<Option<AttendanceError>>,
}

/// Creates the state, shows cache immediately, then refreshes.
pub fn use_hostel_state() -> HostelState {
    todo!()
}

/// Refreshes details and log in parallel; keeps previous data on failure.
pub async fn refresh(state: HostelState) {
    todo!()
}
