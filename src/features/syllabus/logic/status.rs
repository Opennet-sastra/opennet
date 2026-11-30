//! UI-facing derivations: per-row status and storage usage.

use std::collections::BTreeMap;

use crate::features::syllabus::model::{
    Manifest, ManifestEntry, OfflineStatus, RemoteSyllabus, StorageUsage, SyllabusKey,
};

/// Live download progress / last failure per key, held by the state layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Transfers {
    pub progress: BTreeMap<SyllabusKey, (u64, Option<u64>)>,
    pub failed: BTreeMap<SyllabusKey, String>,
}

/// Status for one key. A stored copy always wins over a failure: if the
/// file is on device it is `Ready`/`UpdateAvailable`, never an error. With
/// no index (offline, never fetched) a stored copy is `Ready`.
pub fn status_of(
    key: &SyllabusKey,
    stored: Option<&ManifestEntry>,
    remote: Option<&RemoteSyllabus>,
    transfers: &Transfers,
) -> OfflineStatus {
    todo!()
}

/// Sums sizes by retention class.
pub fn usage(manifest: &Manifest) -> StorageUsage {
    todo!()
}

/// "1.4 MB" style label for Settings.
pub fn format_bytes(bytes: u64) -> String {
    todo!()
}
