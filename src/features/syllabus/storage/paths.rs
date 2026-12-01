//! Where syllabus files live. App-private, persistent, never the OS cache:
//! - Android: `Context.getFilesDir()/syllabus` (not `getCacheDir()`, which
//!   the OS may purge under storage pressure and breaks offline).
//! - Desktop: `<data_local_dir>/opennet/syllabus`.

use std::path::PathBuf;

use crate::features::syllabus::model::ContentHash;

/// `<app data dir>/syllabus`, created on first use.
pub fn root() -> PathBuf {
    todo!()
}

/// `root/index.json`.
pub fn manifest_file() -> PathBuf {
    todo!()
}

/// `root/policy.json`.
pub fn policy_file() -> PathBuf {
    todo!()
}

/// `root/blobs/<hex>.pdf`.
pub fn blob(hash: &ContentHash) -> PathBuf {
    todo!()
}

/// `root/tmp` (same filesystem as `blobs`, so rename is atomic).
pub fn tmp_dir() -> PathBuf {
    todo!()
}
