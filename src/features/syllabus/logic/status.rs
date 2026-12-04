//! UI-facing derivations: per-row status and storage usage.

use std::collections::BTreeMap;

use super::policy::rev_differs;
use crate::features::syllabus::model::{
    Manifest, ManifestEntry, OfflineStatus, RemoteSyllabus, Retention, StorageUsage, SyllabusKey,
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
    if let Some(&(received, total)) = transfers.progress.get(key) {
        return OfflineStatus::Downloading { received, total };
    }
    if let Some(entry) = stored {
        return match remote {
            Some(r) if rev_differs(&entry.rev, &r.rev) => OfflineStatus::UpdateAvailable,
            _ => OfflineStatus::Ready,
        };
    }
    if let Some(message) = transfers.failed.get(key) {
        return OfflineStatus::Failed {
            message: message.clone(),
        };
    }
    match remote {
        Some(r) if !r.url.trim().is_empty() => OfflineStatus::NotDownloaded,
        _ => OfflineStatus::Unavailable,
    }
}

/// Sums sizes by retention class.
pub fn usage(manifest: &Manifest) -> StorageUsage {
    let mut u = StorageUsage::default();
    for e in manifest.entries.values() {
        match e.retention {
            Retention::Current | Retention::Pinned => u.kept_bytes += e.size,
            Retention::Cached => u.cached_bytes += e.size,
        }
        u.files += 1;
    }
    u
}

/// "1.4 MB" style label for Settings.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    #[allow(clippy::cast_precision_loss)]
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::syllabus::model::{ContentHash, RemoteRev};

    fn key() -> SyllabusKey {
        SyllabusKey("A".into())
    }

    fn entry(id: &str, retention: Retention, size: u64) -> ManifestEntry {
        ManifestEntry {
            key: key(),
            title: "A".into(),
            course_code: None,
            rev: RemoteRev {
                attachment_id: id.into(),
                ..RemoteRev::default()
            },
            hash: ContentHash([0; 32]),
            size,
            downloaded_at: 0,
            last_opened_at: None,
            retention,
        }
    }

    fn remote(id: &str, url: &str) -> RemoteSyllabus {
        RemoteSyllabus {
            key: key(),
            course_code: None,
            title: "A".into(),
            url: url.into(),
            rev: RemoteRev {
                attachment_id: id.into(),
                ..RemoteRev::default()
            },
        }
    }

    #[test]
    fn stored_copy_beats_failure() {
        let mut t = Transfers::default();
        t.failed.insert(key(), "boom".into());
        let e = entry("1", Retention::Current, 1);
        assert_eq!(
            status_of(&key(), Some(&e), Some(&remote("1", "u")), &t),
            OfflineStatus::Ready
        );
        assert_eq!(status_of(&key(), Some(&e), None, &t), OfflineStatus::Ready);
        assert_eq!(
            status_of(&key(), Some(&e), Some(&remote("2", "u")), &t),
            OfflineStatus::UpdateAvailable
        );
    }

    #[test]
    fn not_stored_states() {
        let mut t = Transfers::default();
        assert_eq!(
            status_of(&key(), None, Some(&remote("1", "u")), &t),
            OfflineStatus::NotDownloaded
        );
        assert_eq!(
            status_of(&key(), None, Some(&remote("1", "")), &t),
            OfflineStatus::Unavailable
        );
        assert_eq!(
            status_of(&key(), None, None, &t),
            OfflineStatus::Unavailable
        );
        t.failed.insert(key(), "boom".into());
        assert!(matches!(
            status_of(&key(), None, Some(&remote("1", "u")), &t),
            OfflineStatus::Failed { .. }
        ));
        t.progress.insert(key(), (5, Some(10)));
        assert_eq!(
            status_of(&key(), None, Some(&remote("1", "u")), &t),
            OfflineStatus::Downloading {
                received: 5,
                total: Some(10)
            }
        );
    }

    #[test]
    fn usage_splits_by_class() {
        let mut m = Manifest::default();
        for (k, r, s) in [
            ("a", Retention::Current, 10),
            ("b", Retention::Pinned, 20),
            ("c", Retention::Cached, 5),
        ] {
            let mut e = entry("1", r, s);
            e.key = SyllabusKey(k.into());
            m.entries.insert(e.key.clone(), e);
        }
        let u = usage(&m);
        assert_eq!((u.kept_bytes, u.cached_bytes, u.files), (30, 5, 3));
    }

    #[test]
    fn bytes_labels() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(1_468_006), "1.4 MB");
        assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.0 GB");
    }
}
