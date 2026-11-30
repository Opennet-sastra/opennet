//! Plain syllabus data. No IO, no Dioxus, no clock access.

use std::collections::BTreeMap;

pub use crate::features::internal_marks::model::CourseKind;
pub use crate::features::timetable::model::Course;

/// Stable identity of one syllabus: upper-cased course code when known,
/// otherwise `"title:<normalised title>"`. Manifest and UI key on this.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SyllabusKey(pub String);

/// SHA-256 of a stored PDF; also its file name (`<hex>.pdf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentHash(pub [u8; 32]);

/// What the server says about the current file. Any field differing from the
/// stored copy means "maybe updated"; the content hash decides for sure.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RemoteRev {
    pub attachment_id: String,
    pub etag: Option<String>,
    pub last_modified: Option<String>,
    pub size: Option<u64>,
}

/// One row of the portal's syllabus index (one per registered course).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteSyllabus {
    pub key: SyllabusKey,
    pub course_code: Option<String>,
    pub title: String, // entity-decoded, trimmed
    pub url: String,   // absolute attachment URL
    pub rev: RemoteRev,
}

/// Why a stored file is kept. Only `Cached` is ever evicted by the budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Retention {
    Current, // a course this semester: auto-downloaded, kept while current
    Pinned,  // user chose "Keep offline": never evicted
    Cached,  // opened on demand / past course: LRU within the budget
}

/// One stored syllabus (persisted in `index.json`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManifestEntry {
    pub key: SyllabusKey,
    pub title: String,
    pub course_code: Option<String>,
    pub rev: RemoteRev,
    pub hash: ContentHash,
    pub size: u64,
    pub downloaded_at: i64,          // unix seconds
    pub last_opened_at: Option<i64>, // unix seconds; LRU order
    pub retention: Retention,
}

/// The whole on-disk index. `schema` guards future migrations.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Manifest {
    pub schema: u32,
    pub entries: BTreeMap<SyllabusKey, ManifestEntry>,
}

/// Offline state of one course's syllabus, as the UI shows it.
#[derive(Clone, Debug, PartialEq)]
pub enum OfflineStatus {
    Unavailable,                                   // portal lists no file
    NotDownloaded,                                 // listed, not on device
    Downloading { received: u64, total: Option<u64> },
    Ready,                                         // on device, current
    UpdateAvailable,                               // on device, server differs
    Failed { message: String },                    // last download failed
}

/// When to fetch without the user asking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutoDownload {
    Off,
    UnmeteredOnly,
    #[default]
    Any, // PDFs are small; offline availability matters more
}

/// User-tunable storage policy (Settings → Data & storage).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StoragePolicy {
    pub auto_download: AutoDownload,
    pub cache_budget_bytes: u64, // applies to `Retention::Cached` only
}

/// Current connectivity, as far as auto-download cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetworkKind {
    Offline,
    Metered,
    Unmetered,
}

/// Bytes on disk, split by whether they can be cleared.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StorageUsage {
    pub kept_bytes: u64,   // Current + Pinned
    pub cached_bytes: u64, // evictable
    pub files: u32,
}

/// One list row: a course, its index entry and its offline status.
#[derive(Clone, Debug, PartialEq)]
pub struct SyllabusRow {
    pub key: SyllabusKey,
    pub course: Course,
    pub kind: Option<CourseKind>,
    pub remote: Option<RemoteSyllabus>,
    pub status: OfflineStatus,
    pub retention: Option<Retention>,
}
