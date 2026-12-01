//! Download / retention / eviction decisions. No IO.

use crate::features::syllabus::model::{
    Manifest, NetworkKind, RemoteSyllabus, Retention, StoragePolicy, SyllabusKey,
};

/// Keys to fetch in the background: current courses that are missing or
/// whose remote rev differs from the stored one. Empty when offline, when
/// auto-download is off, or when metered and policy is `UnmeteredOnly`.
pub fn plan_auto_downloads(
    current: &[SyllabusKey],
    index: &[RemoteSyllabus],
    manifest: &Manifest,
    policy: &StoragePolicy,
    network: NetworkKind,
) -> Vec<SyllabusKey> {
    todo!()
}

/// True when the stored copy's rev differs from the server's (attachment id,
/// then etag / last-modified / size when the server provides them).
pub fn needs_update(manifest: &Manifest, remote: &RemoteSyllabus) -> bool {
    todo!()
}

/// New retention for every entry after the current-course set changes:
/// non-current `Current` entries become `Cached`; stored entries for
/// current courses become `Current` unless `Pinned`.
pub fn reclassify(manifest: &Manifest, current: &[SyllabusKey]) -> Vec<(SyllabusKey, Retention)> {
    todo!()
}

/// Keys to delete so `Cached` bytes fit the budget, least recently opened
/// (falling back to `downloaded_at`) first. Never returns `Current`/`Pinned`
/// or anything in `protect` (e.g. the file being viewed).
pub fn plan_eviction(
    manifest: &Manifest,
    budget_bytes: u64,
    protect: &[SyllabusKey],
) -> Vec<SyllabusKey> {
    todo!()
}
