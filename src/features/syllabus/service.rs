//! IO facade the state layer talks to: the syllabus index and authenticated
//! downloads come from sastrakit; files go through `storage` (to become a
//! sastrakit document store). No policy decisions here — `logic` decides.
//!
//! sastrakit (rev 43cb02a) has neither the portal's syllabus index (S1) nor
//! an authenticated binary download (S2). Until it does, `index` returns no
//! rows and `download` fetches the attachment URL with a plain client, whose
//! HTML login/error pages are rejected by the `%PDF-` check.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sastrakit::Sastrakit;

use super::logic::{matching, policy};
use super::model::{
    Course, Manifest, ManifestEntry, NetworkKind, RemoteRev, RemoteSyllabus, Retention,
    StoragePolicy, StorageUsage, SyllabusKey,
};
use super::storage::blobs::PartialBlob;
use super::storage::{manifest as manifest_io, SyllabusStore};

/// Errors surfaced to the syllabus state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyllabusError {
    /// No network; stored files still open.
    Offline,
    /// Portal session expired and silent re-login failed.
    SessionExpired,
    /// Non-2xx from the portal (status).
    Http(u16),
    /// Body was not a PDF (login/error page), too large, or length mismatch.
    InvalidFile(String),
    /// Course has no syllabus on the portal.
    NotListed,
    /// Local read/write failed (disk full, permissions).
    Storage(String),
}

/// What the viewer needs to show one stored syllabus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenTarget {
    pub key: SyllabusKey,
    pub title: String,
    pub path: PathBuf,
    pub outdated: bool, // newer version exists but could not be fetched now
}

/// Cheap-to-clone handle; the store sits behind a mutex inside.
#[derive(Clone)]
pub struct SyllabusService {
    kit: Option<Sastrakit>,
    store: Arc<Mutex<SyllabusStore>>,
    index: Arc<Mutex<Vec<RemoteSyllabus>>>,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_secs()).ok())
        .unwrap_or_default()
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl SyllabusService {
    /// Opens the store (reconcile + GC). Call [`with_kit`](Self::with_kit) to
    /// attach the sastrakit handle used for the current-course list.
    pub fn new() -> Result<Self, SyllabusError> {
        Ok(Self {
            kit: None,
            store: Arc::new(Mutex::new(SyllabusStore::open()?)),
            index: Arc::new(Mutex::new(Vec::new())),
        })
    }

    /// Attaches the sastrakit handle.
    #[must_use]
    pub fn with_kit(mut self, kit: Sastrakit) -> Self {
        self.kit = Some(kit);
        self
    }

    /// Snapshot of the on-disk manifest.
    pub fn manifest(&self) -> Manifest {
        lock(&self.store).manifest().clone()
    }

    /// The index fetched earlier (empty before the first `index` call).
    pub fn cached_index(&self) -> Vec<RemoteSyllabus> {
        lock(&self.index).clone()
    }

    /// Syllabus index for the current semester (sastrakit; cached index on
    /// failure so the list renders offline). Empty until sastrakit grows the
    /// syllabus index scraper (S1).
    pub async fn index(&self, force: bool) -> Result<Vec<RemoteSyllabus>, SyllabusError> {
        let _ = force;
        Ok(self.cached_index())
    }

    /// Current-semester courses (timetable source, attendance as fallback).
    pub fn current_courses(&self) -> Vec<Course> {
        let Some(kit) = &self.kit else {
            return Vec::new();
        };
        kit.courses(None)
            .unwrap_or_default()
            .into_iter()
            .map(|c| Course {
                name: c.course_title.unwrap_or_else(|| c.course_code.clone()),
                code: c.course_code,
                faculty: c.faculty_name,
                room: None,
            })
            .collect()
    }

    /// Keys of this semester's courses: the matched index key, or the
    /// code-based key when the index has no row for the course.
    fn current_keys(&self) -> Vec<SyllabusKey> {
        let (pairs, _) = matching::match_courses(&self.current_courses(), &self.cached_index());
        pairs
            .into_iter()
            .map(|(c, r)| r.map_or_else(|| matching::key_for(Some(&c.code), &c.name), |r| r.key))
            .collect()
    }

    /// Streams `remote` into the store, verifies it and commits with
    /// `retention`. `on_progress(received, total)` per chunk. The previous
    /// copy stays readable until the new one is committed.
    pub async fn download(
        &self,
        remote: &RemoteSyllabus,
        retention: Retention,
        mut on_progress: impl FnMut(u64, Option<u64>),
    ) -> Result<ManifestEntry, SyllabusError> {
        if remote.url.trim().is_empty() {
            return Err(SyllabusError::NotListed);
        }
        let net = |e: &reqwest::Error| {
            if e.is_connect() || e.is_timeout() {
                SyllabusError::Offline
            } else {
                SyllabusError::Storage(e.to_string())
            }
        };
        let mut response = reqwest::Client::new()
            .get(&remote.url)
            .send()
            .await
            .map_err(|e| net(&e))?;
        let status = response.status();
        if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
            return Err(SyllabusError::SessionExpired);
        }
        if !status.is_success() {
            return Err(SyllabusError::Http(status.as_u16()));
        }
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string)
        };
        let total = response.content_length();
        let etag = header("etag");
        let last_modified = header("last-modified");

        let mut part = PartialBlob::create()?;
        let mut received = 0u64;
        while let Some(chunk) = response.chunk().await.map_err(|e| net(&e))? {
            part.write(&chunk)?;
            received += chunk.len() as u64;
            on_progress(received, total);
        }
        let (hash, size) = part.finish(total)?;

        let mut lock_store = lock(&self.store);
        let previous = lock_store.manifest().entries.get(&remote.key).cloned();
        let retention = match previous.as_ref().map(|p| p.retention) {
            Some(Retention::Pinned) => Retention::Pinned,
            _ => retention,
        };
        let entry = ManifestEntry {
            key: remote.key.clone(),
            title: remote.title.clone(),
            course_code: remote.course_code.clone(),
            rev: RemoteRev {
                attachment_id: remote.rev.attachment_id.clone(),
                etag,
                last_modified,
                size: total.or(Some(size)),
            },
            hash,
            size,
            downloaded_at: now_unix(),
            last_opened_at: previous.and_then(|p| p.last_opened_at),
            retention,
        };
        lock_store.commit(entry.clone())?;
        Ok(entry)
    }

    /// Background pass (to become a sastrakit sync stage): reclassify, plan
    /// and run auto-downloads, then evict. Each key fails independently.
    pub async fn sync_offline(&self, network: NetworkKind) -> Result<(), SyllabusError> {
        let current = self.current_keys();
        let index = self.cached_index();
        let policy_now = self.policy();
        {
            let mut store = lock(&self.store);
            for (key, retention) in policy::reclassify(store.manifest(), &current) {
                store.set_retention(&key, retention)?;
            }
        }
        let plan = {
            let store = lock(&self.store);
            policy::plan_auto_downloads(&current, &index, store.manifest(), &policy_now, network)
        };
        for key in plan {
            let Some(remote) = index.iter().find(|r| r.key == key) else {
                continue;
            };
            if let Err(e) = self.download(remote, Retention::Current, |_, _| {}).await {
                log::warn!("syllabus: auto-download of {} failed: {e:?}", key.0);
            }
        }
        self.evict(&[])
    }

    /// Stored copy if present (touches LRU); otherwise downloads as `Cached`
    /// when online. Prefers the local file over the network, always.
    pub async fn open(&self, key: &SyllabusKey) -> Result<OpenTarget, SyllabusError> {
        if let Some(target) = self.open_local(key)? {
            return Ok(target);
        }
        let remote = self
            .cached_index()
            .into_iter()
            .find(|r| &r.key == key)
            .ok_or(SyllabusError::NotListed)?;
        self.download(&remote, Retention::Cached, |_, _| {}).await?;
        self.evict(std::slice::from_ref(key))?;
        self.open_local(key)?.ok_or(SyllabusError::NotListed)
    }

    fn open_local(&self, key: &SyllabusKey) -> Result<Option<OpenTarget>, SyllabusError> {
        let mut store = lock(&self.store);
        let Some(path) = store.local_path(key, true) else {
            return Ok(None);
        };
        store.touch_opened(key, now_unix())?;
        let title = store
            .manifest()
            .entries
            .get(key)
            .map(|e| e.title.clone())
            .unwrap_or_default();
        Ok(Some(OpenTarget {
            key: key.clone(),
            title,
            path,
            outdated: false,
        }))
    }

    /// "Keep offline" on/off. Unpinning a current course goes back to
    /// `Current`, any other to `Cached`. Pinning a missing file downloads it.
    pub async fn set_pinned(&self, key: &SyllabusKey, pinned: bool) -> Result<(), SyllabusError> {
        let stored = lock(&self.store).manifest().entries.contains_key(key);
        if pinned && !stored {
            let remote = self
                .cached_index()
                .into_iter()
                .find(|r| &r.key == key)
                .ok_or(SyllabusError::NotListed)?;
            self.download(&remote, Retention::Pinned, |_, _| {}).await?;
            return Ok(());
        }
        let retention = if pinned {
            Retention::Pinned
        } else if self.current_keys().contains(key) {
            Retention::Current
        } else {
            Retention::Cached
        };
        lock(&self.store).set_retention(key, retention)?;
        self.evict(&[])
    }

    /// Storage usage for Settings.
    pub fn usage(&self) -> StorageUsage {
        lock(&self.store).usage()
    }

    /// Current policy / save a new one (then runs eviction).
    pub fn policy(&self) -> StoragePolicy {
        manifest_io::load_policy()
    }
    pub fn set_policy(&self, policy: StoragePolicy) -> Result<(), SyllabusError> {
        manifest_io::save_policy(&policy)?;
        self.evict(&[])
    }

    /// Deletes evictable (`Cached`) files only.
    pub fn clear_cached(&self) -> Result<(), SyllabusError> {
        let mut store = lock(&self.store);
        let keys: Vec<SyllabusKey> = store
            .manifest()
            .entries
            .values()
            .filter(|e| e.retention == Retention::Cached)
            .map(|e| e.key.clone())
            .collect();
        store.remove(&keys)
    }

    /// Deletes every stored syllabus (Settings "Remove all", logout).
    pub fn remove_all(&self) -> Result<(), SyllabusError> {
        lock(&self.store).wipe()
    }

    /// Trims `Cached` files to the budget, sparing `protect`.
    fn evict(&self, protect: &[SyllabusKey]) -> Result<(), SyllabusError> {
        let budget = self.policy().cache_budget_bytes;
        let mut store = lock(&self.store);
        let doomed = policy::plan_eviction(store.manifest(), budget, protect);
        store.remove(&doomed)
    }
}
