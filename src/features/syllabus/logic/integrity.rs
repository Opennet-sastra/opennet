//! Integrity checks on downloaded bytes and the blob directory.

use crate::features::syllabus::model::{ContentHash, Manifest};

/// Hard cap for one syllabus PDF; anything larger is rejected mid-stream.
pub const MAX_PDF_BYTES: u64 = 25 * 1024 * 1024;

/// True when the first bytes are a PDF header (`%PDF-`, allowing leading
/// whitespace/BOM). Rejects the portal's HTML login/error pages served
/// with 200, which must never be stored as a syllabus.
pub fn looks_like_pdf(head: &[u8]) -> bool {
    todo!()
}

/// Lower-case hex of a hash (blob file stem).
pub fn to_hex(hash: &ContentHash) -> String {
    todo!()
}

/// Parses a blob file stem back into a hash; `None` for foreign files.
pub fn from_hex(stem: &str) -> Option<ContentHash> {
    todo!()
}

/// Blobs on disk that no manifest entry references (safe to delete).
pub fn orphans(manifest: &Manifest, on_disk: &[ContentHash]) -> Vec<ContentHash> {
    todo!()
}
