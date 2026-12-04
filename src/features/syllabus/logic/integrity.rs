//! Integrity checks on downloaded bytes and the blob directory.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use crate::features::syllabus::model::{ContentHash, Manifest};

/// Hard cap for one syllabus PDF; anything larger is rejected mid-stream.
pub const MAX_PDF_BYTES: u64 = 25 * 1024 * 1024;

/// True when the first bytes are a PDF header (`%PDF-`, allowing leading
/// whitespace/BOM). Rejects the portal's HTML login/error pages served
/// with 200, which must never be stored as a syllabus.
pub fn looks_like_pdf(head: &[u8]) -> bool {
    let head = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
    let start = head
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(head.len());
    head[start..].starts_with(b"%PDF-")
}

/// Lower-case hex of a hash (blob file stem).
pub fn to_hex(hash: &ContentHash) -> String {
    hash.0.iter().fold(String::with_capacity(64), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

/// Parses a blob file stem back into a hash; `None` for foreign files.
pub fn from_hex(stem: &str) -> Option<ContentHash> {
    if stem.len() != 64 || !stem.is_ascii() {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&stem[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(ContentHash(out))
}

/// Blobs on disk that no manifest entry references (safe to delete).
pub fn orphans(manifest: &Manifest, on_disk: &[ContentHash]) -> Vec<ContentHash> {
    let used: BTreeSet<ContentHash> = manifest.entries.values().map(|e| e.hash).collect();
    on_disk
        .iter()
        .filter(|h| !used.contains(h))
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::syllabus::model::{ManifestEntry, RemoteRev, Retention, SyllabusKey};

    #[test]
    fn pdf_sniffing() {
        assert!(looks_like_pdf(b"%PDF-1.7\n..."));
        assert!(looks_like_pdf(b"\xEF\xBB\xBF  \n%PDF-1.4"));
        assert!(!looks_like_pdf(b"<!DOCTYPE html>"));
        assert!(!looks_like_pdf(b""));
        assert!(!looks_like_pdf(b"   "));
    }

    #[test]
    fn hex_round_trip() {
        let h = ContentHash([7; 32]);
        let s = to_hex(&h);
        assert_eq!(s.len(), 64);
        assert_eq!(from_hex(&s), Some(h));
        assert_eq!(from_hex("zz"), None);
        assert_eq!(from_hex(&"g".repeat(64)), None);
    }

    #[test]
    fn orphans_are_unreferenced_blobs() {
        let used = ContentHash([1; 32]);
        let stray = ContentHash([2; 32]);
        let mut manifest = Manifest::default();
        let key = SyllabusKey("A".into());
        manifest.entries.insert(
            key.clone(),
            ManifestEntry {
                key,
                title: "A".into(),
                course_code: None,
                rev: RemoteRev::default(),
                hash: used,
                size: 1,
                downloaded_at: 0,
                last_opened_at: None,
                retention: Retention::Cached,
            },
        );
        assert_eq!(orphans(&manifest, &[used, stray]), vec![stray]);
    }
}
