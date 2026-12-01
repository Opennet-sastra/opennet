//! Streaming download target: bytes go to `tmp/`, hashed and size-checked
//! as they arrive; `finish` verifies, fsyncs and renames into `blobs/`.

use std::fs::File;
use std::path::PathBuf;

use crate::features::syllabus::model::ContentHash;
use crate::features::syllabus::service::SyllabusError;

/// An in-flight download. Dropping it without `finish` deletes the temp file.
pub struct PartialBlob {
    file: File,
    path: PathBuf,
    written: u64,
    // + running SHA-256 state and the first bytes for PDF sniffing
}

impl PartialBlob {
    /// Creates a fresh `tmp/<unique>.part`.
    pub fn create() -> Result<Self, SyllabusError> {
        todo!()
    }

    /// Appends a chunk; fails past `MAX_PDF_BYTES`.
    pub fn write(&mut self, chunk: &[u8]) -> Result<(), SyllabusError> {
        todo!()
    }

    /// Checks PDF magic and (if known) the expected length, fsyncs, renames
    /// to `blobs/<hash>.pdf` (no-op if that blob already exists).
    pub fn finish(self, expected_len: Option<u64>) -> Result<(ContentHash, u64), SyllabusError> {
        todo!()
    }
}

/// Re-hashes a stored blob; `false` on mismatch or read error.
pub fn verify(hash: &ContentHash) -> bool {
    todo!()
}

/// Deletes a blob; missing is fine.
pub fn delete(hash: &ContentHash) -> Result<(), SyllabusError> {
    todo!()
}

/// Removes everything under `tmp/` (leftovers from a crash/kill).
pub fn clear_tmp() -> Result<(), SyllabusError> {
    todo!()
}
