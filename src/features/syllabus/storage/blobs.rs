//! Streaming download target: bytes go to `tmp/`, hashed and size-checked
//! as they arrive; `finish` verifies, fsyncs and renames into `blobs/`.

use std::fs::File;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use sha2::{Digest, Sha256};

use super::paths;
use crate::features::syllabus::logic::integrity::{from_hex, looks_like_pdf, MAX_PDF_BYTES};
use crate::features::syllabus::model::ContentHash;
use crate::features::syllabus::service::SyllabusError;

/// How many leading bytes are kept for the `%PDF-` sniff.
const HEAD_LEN: usize = 16;

static NEXT_PART: AtomicU64 = AtomicU64::new(0);

pub(super) fn io_err(e: &std::io::Error) -> SyllabusError {
    SyllabusError::Storage(e.to_string())
}

/// An in-flight download. Dropping it without `finish` deletes the temp file.
pub struct PartialBlob {
    file: File,
    path: PathBuf,
    written: u64,
    hasher: Sha256,
    head: Vec<u8>,
    keep: bool,
}

impl PartialBlob {
    /// Creates a fresh `tmp/<unique>.part`.
    pub fn create() -> Result<Self, SyllabusError> {
        let n = NEXT_PART.fetch_add(1, Ordering::Relaxed);
        let path = paths::tmp_dir().join(format!("{}-{n}.part", std::process::id()));
        let file = File::create(&path).map_err(|e| io_err(&e))?;
        Ok(Self {
            file,
            path,
            written: 0,
            hasher: Sha256::new(),
            head: Vec::with_capacity(HEAD_LEN),
            keep: false,
        })
    }

    /// Appends a chunk; fails past `MAX_PDF_BYTES`.
    pub fn write(&mut self, chunk: &[u8]) -> Result<(), SyllabusError> {
        let next = self.written + chunk.len() as u64;
        if next > MAX_PDF_BYTES {
            return Err(SyllabusError::InvalidFile("file is too large".into()));
        }
        if self.head.len() < HEAD_LEN {
            let take = (HEAD_LEN - self.head.len()).min(chunk.len());
            self.head.extend_from_slice(&chunk[..take]);
        }
        self.file.write_all(chunk).map_err(|e| io_err(&e))?;
        self.hasher.update(chunk);
        self.written = next;
        Ok(())
    }

    /// Checks PDF magic and (if known) the expected length, fsyncs, renames
    /// to `blobs/<hash>.pdf` (no-op if that blob already exists).
    pub fn finish(
        mut self,
        expected_len: Option<u64>,
    ) -> Result<(ContentHash, u64), SyllabusError> {
        if !looks_like_pdf(&self.head) {
            return Err(SyllabusError::InvalidFile("not a PDF".into()));
        }
        if expected_len.is_some_and(|n| n != self.written) {
            return Err(SyllabusError::InvalidFile("incomplete download".into()));
        }
        self.file.sync_all().map_err(|e| io_err(&e))?;
        let digest: [u8; 32] = self.hasher.clone().finalize().into();
        let hash = ContentHash(digest);
        let target = paths::blob(&hash);
        if !target.exists() {
            std::fs::rename(&self.path, &target).map_err(|e| io_err(&e))?;
            self.keep = true; // the temp path no longer exists
        }
        Ok((hash, self.written))
    }
}

impl Drop for PartialBlob {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// Re-hashes a stored blob; `false` on mismatch or read error.
pub fn verify(hash: &ContentHash) -> bool {
    let Ok(mut file) = File::open(paths::blob(hash)) else {
        return false;
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buf[..n]),
            Err(_) => return false,
        }
    }
    let digest: [u8; 32] = hasher.finalize().into();
    digest == hash.0
}

/// Deletes a blob; missing is fine.
pub fn delete(hash: &ContentHash) -> Result<(), SyllabusError> {
    match std::fs::remove_file(paths::blob(hash)) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_err(&e)),
    }
}

/// Hashes of every `<hex>.pdf` in `blobs/` (foreign files are ignored).
pub fn list() -> Vec<ContentHash> {
    let Ok(dir) = std::fs::read_dir(paths::blobs_dir()) else {
        return Vec::new();
    };
    dir.filter_map(Result::ok)
        .filter_map(|e| {
            let path = e.path();
            if path.extension()? != "pdf" {
                return None;
            }
            from_hex(path.file_stem()?.to_str()?)
        })
        .collect()
}

/// Removes everything under `tmp/` (leftovers from a crash/kill).
pub fn clear_tmp() -> Result<(), SyllabusError> {
    let dir = paths::tmp_dir();
    for entry in std::fs::read_dir(&dir).map_err(|e| io_err(&e))?.flatten() {
        let _ = std::fs::remove_file(entry.path());
    }
    Ok(())
}
