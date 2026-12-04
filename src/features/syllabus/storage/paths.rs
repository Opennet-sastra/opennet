//! Where syllabus files live. App-private, persistent, never the OS cache:
//! - Android: `Context.getFilesDir()/syllabus` (not `getCacheDir()`, which
//!   the OS may purge under storage pressure and breaks offline).
//! - Desktop: the app data folder (`ui::theme::prefs::data_dir`) `/syllabus`.

use std::path::PathBuf;

use crate::features::syllabus::logic::integrity::to_hex;
use crate::features::syllabus::model::ContentHash;
use crate::ui::theme::prefs::data_dir;

/// `<app data dir>/syllabus`, created on first use. Only when the device has
/// no app data folder at all does it fall back to a temp folder (files then
/// do not survive, but nothing breaks).
pub fn root() -> PathBuf {
    let root = data_dir().map_or_else(
        || std::env::temp_dir().join("opennet-syllabus"),
        |d| d.join("syllabus"),
    );
    if let Err(e) = std::fs::create_dir_all(&root) {
        log::warn!("syllabus: cannot create {}: {e}", root.display());
    }
    root
}

/// `root/index.json`.
pub fn manifest_file() -> PathBuf {
    root().join("index.json")
}

/// `root/policy.json`.
pub fn policy_file() -> PathBuf {
    root().join("policy.json")
}

/// `root/blobs`, created on first use.
pub fn blobs_dir() -> PathBuf {
    let dir = root().join("blobs");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        log::warn!("syllabus: cannot create {}: {e}", dir.display());
    }
    dir
}

/// `root/blobs/<hex>.pdf`.
pub fn blob(hash: &ContentHash) -> PathBuf {
    blobs_dir().join(format!("{}.pdf", to_hex(hash)))
}

/// `root/tmp` (same filesystem as `blobs`, so rename is atomic), created on
/// first use.
pub fn tmp_dir() -> PathBuf {
    let dir = root().join("tmp");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        log::warn!("syllabus: cannot create {}: {e}", dir.display());
    }
    dir
}
