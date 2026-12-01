//! Reactive state, provided once app-wide so Settings can show usage and the
//! background pass can update badges without the screen being open.

use dioxus::prelude::*;

use super::logic::status::Transfers;
use super::model::{StoragePolicy, StorageUsage, SyllabusKey, SyllabusRow};
use super::service::{OpenTarget, SyllabusError, SyllabusService};

/// Loading lifecycle of the course list.
#[derive(Clone, Debug, PartialEq)]
pub enum LoadState {
    /// First load, no cached index and no stored files.
    Loading,
    /// Rows to show; `refreshing` = index refresh in flight.
    Ready {
        refreshing: bool,
        last_error: Option<SyllabusError>,
    },
    /// Failed with nothing cached or stored.
    Failed(SyllabusError),
}

/// App-wide syllabus state.
#[derive(Clone, Copy, PartialEq)]
pub struct SyllabusState {
    pub load: Signal<LoadState>,
    pub rows: Signal<Vec<SyllabusRow>>,
    pub transfers: Signal<Transfers>,
    pub usage: Signal<StorageUsage>,
    pub policy: Signal<StoragePolicy>,
}

/// Builds the state, paints from the manifest + cached index immediately,
/// then refreshes and runs `sync_offline` in the background.
pub fn use_syllabus_provider(service: SyllabusService) -> SyllabusState {
    todo!()
}

/// Reads the provided state.
pub fn use_syllabus() -> SyllabusState {
    todo!()
}

impl SyllabusState {
    /// Pull-to-refresh: index refresh, then the offline pass.
    pub fn refresh(&self) {
        todo!()
    }

    /// Resolves a local file for the viewer (downloads if needed and online).
    pub async fn open(&self, key: SyllabusKey) -> Result<OpenTarget, SyllabusError> {
        todo!()
    }

    /// Toggles "Keep offline".
    pub fn set_pinned(&self, key: SyllabusKey, pinned: bool) {
        todo!()
    }

    /// Manual download / retry / update for one row.
    pub fn download(&self, key: SyllabusKey) {
        todo!()
    }

    /// Settings actions.
    pub fn set_policy(&self, policy: StoragePolicy) {
        todo!()
    }
    pub fn clear_cached(&self) {
        todo!()
    }
    pub fn remove_all(&self) {
        todo!()
    }
}
