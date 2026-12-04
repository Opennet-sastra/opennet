//! Download / retention / eviction decisions. No IO.

use crate::features::syllabus::model::{
    AutoDownload, Manifest, NetworkKind, RemoteRev, RemoteSyllabus, Retention, StoragePolicy,
    SyllabusKey,
};

/// True when the server's rev says the file changed: a different attachment
/// id, or an etag / last-modified / size that both sides know and that differ.
pub fn rev_differs(stored: &RemoteRev, remote: &RemoteRev) -> bool {
    fn differs<T: PartialEq>(a: Option<&T>, b: Option<&T>) -> bool {
        matches!((a, b), (Some(a), Some(b)) if a != b)
    }
    stored.attachment_id != remote.attachment_id
        || differs(stored.etag.as_ref(), remote.etag.as_ref())
        || differs(stored.last_modified.as_ref(), remote.last_modified.as_ref())
        || differs(stored.size.as_ref(), remote.size.as_ref())
}

/// Keys to fetch in the background: current courses that are missing or
/// whose remote rev differs from the stored one. Empty when offline, when
/// auto-download is off, or when metered and policy is `UnmeteredOnly`.
pub fn plan_auto_downloads(
    current: &[SyllabusKey],
    index: &[RemoteSyllabus],
    manifest: &Manifest,
    policy: &StoragePolicy,
    network: NetworkKind,
) -> Vec<SyllabusKey> {
    let allowed = match (policy.auto_download, network) {
        (_, NetworkKind::Offline) | (AutoDownload::Off, _) => false,
        (AutoDownload::UnmeteredOnly, NetworkKind::Metered) => false,
        _ => true,
    };
    if !allowed {
        return Vec::new();
    }
    let mut out: Vec<SyllabusKey> = Vec::new();
    for key in current {
        let Some(remote) = index
            .iter()
            .find(|r| &r.key == key && !r.url.trim().is_empty())
        else {
            continue;
        };
        let wanted = !manifest.entries.contains_key(key) || needs_update(manifest, remote);
        if wanted && !out.contains(key) {
            out.push(key.clone());
        }
    }
    out
}

/// True when a stored copy exists and its rev differs from the server's
/// (see [`rev_differs`]). A missing file is not an update: the auto-download
/// planner handles it separately.
pub fn needs_update(manifest: &Manifest, remote: &RemoteSyllabus) -> bool {
    manifest
        .entries
        .get(&remote.key)
        .is_some_and(|e| rev_differs(&e.rev, &remote.rev))
}

/// New retention for every entry after the current-course set changes:
/// non-current `Current` entries become `Cached`; stored entries for
/// current courses become `Current` unless `Pinned`.
pub fn reclassify(manifest: &Manifest, current: &[SyllabusKey]) -> Vec<(SyllabusKey, Retention)> {
    manifest
        .entries
        .values()
        .filter(|e| e.retention != Retention::Pinned)
        .filter_map(|e| {
            let target = if current.contains(&e.key) {
                Retention::Current
            } else {
                Retention::Cached
            };
            (target != e.retention).then(|| (e.key.clone(), target))
        })
        .collect()
}

/// Keys to delete so `Cached` bytes fit the budget, least recently opened
/// (falling back to `downloaded_at`) first. Never returns `Current`/`Pinned`
/// or anything in `protect` (e.g. the file being viewed).
pub fn plan_eviction(
    manifest: &Manifest,
    budget_bytes: u64,
    protect: &[SyllabusKey],
) -> Vec<SyllabusKey> {
    let mut cached: Vec<_> = manifest
        .entries
        .values()
        .filter(|e| e.retention == Retention::Cached)
        .collect();
    let mut total: u64 = cached.iter().map(|e| e.size).sum();
    cached.sort_by_key(|e| (e.last_opened_at.unwrap_or(e.downloaded_at), e.downloaded_at));
    let mut out = Vec::new();
    for e in cached {
        if total <= budget_bytes {
            break;
        }
        if protect.contains(&e.key) {
            continue;
        }
        total -= e.size;
        out.push(e.key.clone());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::syllabus::model::{ContentHash, ManifestEntry};

    fn k(s: &str) -> SyllabusKey {
        SyllabusKey(s.into())
    }

    fn rev(id: &str) -> RemoteRev {
        RemoteRev {
            attachment_id: id.into(),
            ..RemoteRev::default()
        }
    }

    fn entry(key: &str, id: &str, r: Retention, size: u64, opened: Option<i64>) -> ManifestEntry {
        ManifestEntry {
            key: k(key),
            title: key.into(),
            course_code: None,
            rev: rev(id),
            hash: ContentHash([0; 32]),
            size,
            downloaded_at: 100,
            last_opened_at: opened,
            retention: r,
        }
    }

    fn manifest(entries: Vec<ManifestEntry>) -> Manifest {
        Manifest {
            schema: 1,
            entries: entries.into_iter().map(|e| (e.key.clone(), e)).collect(),
        }
    }

    fn remote(key: &str, id: &str) -> RemoteSyllabus {
        RemoteSyllabus {
            key: k(key),
            course_code: None,
            title: key.into(),
            url: format!("https://x/attachment/{id}"),
            rev: rev(id),
        }
    }

    fn policy(a: AutoDownload) -> StoragePolicy {
        StoragePolicy {
            auto_download: a,
            cache_budget_bytes: 50,
        }
    }

    #[test]
    fn auto_download_gates() {
        let cur = [k("A")];
        let idx = [remote("A", "1")];
        let m = Manifest::default();
        let any = policy(AutoDownload::Any);
        assert_eq!(
            plan_auto_downloads(&cur, &idx, &m, &any, NetworkKind::Metered),
            vec![k("A")]
        );
        assert!(plan_auto_downloads(&cur, &idx, &m, &any, NetworkKind::Offline).is_empty());
        let off = policy(AutoDownload::Off);
        assert!(plan_auto_downloads(&cur, &idx, &m, &off, NetworkKind::Unmetered).is_empty());
        let wifi = policy(AutoDownload::UnmeteredOnly);
        assert!(plan_auto_downloads(&cur, &idx, &m, &wifi, NetworkKind::Metered).is_empty());
        assert_eq!(
            plan_auto_downloads(&cur, &idx, &m, &wifi, NetworkKind::Unmetered).len(),
            1
        );
    }

    #[test]
    fn auto_download_picks_missing_and_outdated_only() {
        let cur = [k("A"), k("B"), k("C")];
        let idx = [remote("A", "1"), remote("B", "2"), remote("C", "3")];
        let m = manifest(vec![
            entry("A", "1", Retention::Current, 1, None),
            entry("B", "old", Retention::Current, 1, None),
        ]);
        let any = policy(AutoDownload::Any);
        let got = plan_auto_downloads(&cur, &idx, &m, &any, NetworkKind::Unmetered);
        assert_eq!(got, vec![k("B"), k("C")]);
    }

    #[test]
    fn rev_detection() {
        let mut a = rev("1");
        let mut b = rev("1");
        assert!(!rev_differs(&a, &b));
        a.etag = Some("x".into());
        assert!(!rev_differs(&a, &b), "unknown on one side is not a change");
        b.etag = Some("y".into());
        assert!(rev_differs(&a, &b));
    }

    #[test]
    fn reclassify_rollover() {
        let m = manifest(vec![
            entry("OLD", "1", Retention::Current, 1, None),
            entry("NEW", "1", Retention::Cached, 1, None),
            entry("PIN", "1", Retention::Pinned, 1, None),
            entry("SAME", "1", Retention::Current, 1, None),
        ]);
        let mut got = reclassify(&m, &[k("NEW"), k("SAME"), k("PIN")]);
        got.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            got,
            vec![
                (k("NEW"), Retention::Current),
                (k("OLD"), Retention::Cached)
            ]
        );
    }

    #[test]
    fn eviction_is_lru_and_skips_kept_and_protected() {
        let m = manifest(vec![
            entry("KEEP", "1", Retention::Current, 100, None),
            entry("PIN", "1", Retention::Pinned, 100, None),
            entry("OLD", "1", Retention::Cached, 30, Some(1)),
            entry("MID", "1", Retention::Cached, 30, Some(5)),
            entry("NEW", "1", Retention::Cached, 30, Some(9)),
        ]);
        assert!(plan_eviction(&m, 90, &[]).is_empty());
        assert_eq!(plan_eviction(&m, 60, &[]), vec![k("OLD")]);
        assert_eq!(plan_eviction(&m, 30, &[]), vec![k("OLD"), k("MID")]);
        assert_eq!(plan_eviction(&m, 60, &[k("OLD")]), vec![k("MID")]);
        assert_eq!(plan_eviction(&m, 0, &[k("NEW")]), vec![k("OLD"), k("MID")]);
    }
}
