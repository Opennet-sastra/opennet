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

use super::logic::{integrity, status};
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
        let mut manifest = manifest::load();
        let before = manifest.entries.len();
        manifest.entries.retain(|_, e| {
            std::fs::metadata(paths::blob(&e.hash)).is_ok_and(|m| m.len() == e.size)
        });
        let mut store = Self { manifest };
        for orphan in integrity::orphans(&store.manifest, &store.blobs_on_disk()) {
            let _ = blobs::delete(&orphan);
        }
        let _ = blobs::clear_tmp();
        if store.manifest.entries.len() != before {
            manifest::save(&store.manifest)?;
        }
        Ok(store)
    }

    /// Current manifest snapshot (for logic/status).
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    /// Records a verified blob for `entry.key`, writes the manifest, and
    /// only then deletes the previous blob if no other entry uses it.
    pub fn commit(&mut self, entry: ManifestEntry) -> Result<(), SyllabusError> {
        let key = entry.key.clone();
        let previous = self.manifest.entries.insert(key.clone(), entry);
        if let Err(e) = manifest::save(&self.manifest) {
            match previous {
                Some(p) => self.manifest.entries.insert(key, p),
                None => self.manifest.entries.remove(&key),
            };
            return Err(e);
        }
        if let Some(old) = previous {
            self.delete_if_unused(old.hash);
        }
        Ok(())
    }

    /// Absolute path of the stored PDF, or `None`. Re-hashes the file when
    /// `verify` is set and drops the entry on mismatch.
    pub fn local_path(&mut self, key: &SyllabusKey, verify: bool) -> Option<PathBuf> {
        let hash = self.manifest.entries.get(key)?.hash;
        let path = paths::blob(&hash);
        if path.exists() && (!verify || blobs::verify(&hash)) {
            return Some(path);
        }
        // Missing or corrupt: forget it so the service downloads it again.
        let _ = self.remove(std::slice::from_ref(key));
        None
    }

    /// Sets `last_opened_at` (LRU) and persists.
    pub fn touch_opened(&mut self, key: &SyllabusKey, now: i64) -> Result<(), SyllabusError> {
        if let Some(e) = self.manifest.entries.get_mut(key) {
            e.last_opened_at = Some(now);
            manifest::save(&self.manifest)?;
        }
        Ok(())
    }

    /// Changes retention (pin / unpin / semester rollover) and persists.
    pub fn set_retention(&mut self, key: &SyllabusKey, r: Retention) -> Result<(), SyllabusError> {
        if let Some(e) = self.manifest.entries.get_mut(key) {
            if e.retention != r {
                e.retention = r;
                manifest::save(&self.manifest)?;
            }
        }
        Ok(())
    }

    /// Deletes entries (manifest first, then unreferenced blobs).
    pub fn remove(&mut self, keys: &[SyllabusKey]) -> Result<(), SyllabusError> {
        let removed: Vec<ContentHash> = keys
            .iter()
            .filter_map(|k| self.manifest.entries.remove(k))
            .map(|e| e.hash)
            .collect();
        if removed.is_empty() {
            return Ok(());
        }
        manifest::save(&self.manifest)?;
        for hash in removed {
            self.delete_if_unused(hash);
        }
        Ok(())
    }

    /// Bytes on disk by class (from the manifest, not a directory walk).
    pub fn usage(&self) -> StorageUsage {
        status::usage(&self.manifest)
    }

    /// Deletes the whole `syllabus/` directory (logout, "Remove all").
    pub fn wipe(&mut self) -> Result<(), SyllabusError> {
        self.manifest = Manifest::default();
        match std::fs::remove_dir_all(paths::root()) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(blobs::io_err(&e)),
        }
    }

    /// Hashes of blobs present on disk (for orphan GC).
    fn blobs_on_disk(&self) -> Vec<ContentHash> {
        blobs::list()
    }

    /// Deletes a blob unless some entry still points at it.
    fn delete_if_unused(&self, hash: ContentHash) {
        if !self.manifest.entries.values().any(|e| e.hash == hash) {
            let _ = blobs::delete(&hash);
        }
    }
}
