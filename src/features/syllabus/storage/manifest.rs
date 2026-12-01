//! JSON (de)serialisation of `index.json` / `policy.json`. Writes go to a
//! sibling temp file, fsync, then rename over the old one.

use crate::features::syllabus::model::{Manifest, StoragePolicy};
use crate::features::syllabus::service::SyllabusError;

/// Current manifest schema version.
pub const SCHEMA: u32 = 1;

/// Reads the manifest; missing → empty; unreadable/newer schema → empty
/// (blobs then become orphans and are GC'd; they can be re-downloaded).
pub fn load() -> Manifest {
    todo!()
}

/// Atomically replaces `index.json`.
pub fn save(manifest: &Manifest) -> Result<(), SyllabusError> {
    todo!()
}

/// Reads the policy, defaulting when missing.
pub fn load_policy() -> StoragePolicy {
    todo!()
}

/// Atomically replaces `policy.json`.
pub fn save_policy(policy: &StoragePolicy) -> Result<(), SyllabusError> {
    todo!()
}
