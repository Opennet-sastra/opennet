//! IO facade the state layer talks to: the syllabus index and authenticated
//! downloads come from sastrakit; files go through `storage` (to become a
//! sastrakit document store). No policy decisions here — `logic` decides.

use std::path::PathBuf;

use super::model::{
    Course, ManifestEntry, NetworkKind, RemoteSyllabus, Retention, StoragePolicy, StorageUsage,
    SyllabusKey,
};

/// Errors surfaced to the syllabus state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyllabusError {
    /// No network; stored files still open.
    Offline,
    /// Portal session expired and silent re-login failed.
    SessionExpired,
    /// Non-2xx from the portal (status).
    Http(u16),
    /// Body was not a PDF (login/error page), too large, or length mismatch.
    InvalidFile(String),
    /// Course has no syllabus on the portal.
    NotListed,
    /// Local read/write failed (disk full, permissions).
    Storage(String),
}

/// What the viewer needs to show one stored syllabus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTarget {
    pub key: SyllabusKey,
    pub title: String,
    pub path: PathBuf,
    pub outdated: bool, // newer version exists but could not be fetched now
}

/// Cheap-to-clone handle; the store sits behind a mutex inside.
#[derive(Clone)]
pub struct SyllabusService {/* sastrakit handle + Arc<Mutex<SyllabusStore>> */}

impl SyllabusService {
    /// Opens the store (reconcile + GC) and grabs the sastrakit handle.
    pub fn new() -> Result<Self, SyllabusError> {
        todo!()
    }

    /// Syllabus index for the current semester (sastrakit; cached index on
    /// failure so the list renders offline).
    pub async fn index(&self, force: bool) -> Result<Vec<RemoteSyllabus>, SyllabusError> {
        todo!()
    }

    /// Current-semester courses (timetable source, attendance as fallback).
    pub fn current_courses(&self) -> Vec<Course> {
        todo!()
    }

    /// Streams `remote` into the store, verifies it and commits with
    /// `retention`. `on_progress(received, total)` per chunk. The previous
    /// copy stays readable until the new one is committed.
    pub async fn download(
        &self,
        remote: &RemoteSyllabus,
        retention: Retention,
        on_progress: impl FnMut(u64, Option<u64>),
    ) -> Result<ManifestEntry, SyllabusError> {
        todo!()
    }

    /// Background pass (to become a sastrakit sync stage): reclassify, plan
    /// and run auto-downloads, then evict. Each key fails independently.
    pub async fn sync_offline(&self, network: NetworkKind) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Stored copy if present (touches LRU); otherwise downloads as `Cached`
    /// when online. Prefers the local file over the network, always.
    pub async fn open(&self, key: &SyllabusKey) -> Result<OpenTarget, SyllabusError> {
        todo!()
    }

    /// "Keep offline" on/off. Unpinning a current course goes back to
    /// `Current`, any other to `Cached`. Pinning a missing file downloads it.
    pub async fn set_pinned(&self, key: &SyllabusKey, pinned: bool) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Storage usage for Settings.
    pub fn usage(&self) -> StorageUsage {
        todo!()
    }

    /// Current policy / save a new one (then runs eviction).
    pub fn policy(&self) -> StoragePolicy {
        todo!()
    }
    pub fn set_policy(&self, policy: StoragePolicy) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Deletes evictable (`Cached`) files only.
    pub fn clear_cached(&self) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Deletes every stored syllabus (Settings "Remove all", logout).
    pub fn remove_all(&self) -> Result<(), SyllabusError> {
        todo!()
    }
}
