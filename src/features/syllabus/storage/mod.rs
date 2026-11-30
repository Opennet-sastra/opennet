//! Interim on-disk syllabus store. Owned by the app only until sastrakit
//! ships the document store (docs/features/syllabus.md, "Needs from
//! sastrakit"); the API mirrors what we ask sastrakit for, so `service`
//! swaps the backend without touching state/ui.
//!
//! Layout under `<app data dir>/syllabus/`:
//!   index.json          Manifest (atomic temp + rename)
//!   policy.json         StoragePolicy
//!   blobs/<sha256>.pdf  content-addressed PDFs (immutable once renamed)
//!   tmp/<n>.part        in-flight downloads, wiped on open

pub mod blobs;
pub mod manifest;
pub mod paths;

use std::path::PathBuf;

use super::model::{ContentHash, Manifest, ManifestEntry, Retention, StorageUsage, SyllabusKey};
use super::service::SyllabusError;

/// Handle to the store. Single writer: the service serialises calls.
pub struct SyllabusStore {
    manifest: Manifest,
}

impl SyllabusStore {
    /// Loads the manifest, then reconciles: drops entries whose blob is
    /// missing or has the wrong size, deletes orphan blobs and `tmp/`.
    pub fn open() -> Result<Self, SyllabusError> {
        todo!()
    }

    /// Current manifest snapshot (for logic/status).
    pub fn manifest(&self) -> &Manifest {
        todo!()
    }

    /// Records a verified blob for `entry.key`, writes the manifest, and
    /// only then deletes the previous blob if no other entry uses it.
    pub fn commit(&mut self, entry: ManifestEntry) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Absolute path of the stored PDF, or `None`. Re-hashes the file when
    /// `verify` is set and drops the entry on mismatch.
    pub fn local_path(&mut self, key: &SyllabusKey, verify: bool) -> Option<PathBuf> {
        todo!()
    }

    /// Sets `last_opened_at` (LRU) and persists.
    pub fn touch_opened(&mut self, key: &SyllabusKey, now: i64) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Changes retention (pin / unpin / semester rollover) and persists.
    pub fn set_retention(&mut self, key: &SyllabusKey, r: Retention) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Deletes entries (manifest first, then unreferenced blobs).
    pub fn remove(&mut self, keys: &[SyllabusKey]) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Bytes on disk by class (from the manifest, not a directory walk).
    pub fn usage(&self) -> StorageUsage {
        todo!()
    }

    /// Deletes the whole `syllabus/` directory (logout, "Remove all").
    pub fn wipe(&mut self) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Hashes of blobs present on disk (for orphan GC).
    fn blobs_on_disk(&self) -> Vec<ContentHash> {
        todo!()
    }
}
