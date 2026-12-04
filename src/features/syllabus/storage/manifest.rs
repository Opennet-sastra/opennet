//! JSON (de)serialisation of `index.json` / `policy.json`. Writes go to a
//! sibling temp file, fsync, then rename over the old one.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::blobs::io_err;
use super::paths;
use crate::features::syllabus::logic::integrity::{from_hex, to_hex};
use crate::features::syllabus::model::{
    AutoDownload, Manifest, ManifestEntry, RemoteRev, Retention, StoragePolicy, SyllabusKey,
};
use crate::features::syllabus::service::SyllabusError;

/// Current manifest schema version.
pub const SCHEMA: u32 = 1;

/// Default policy: auto-download on any network, 50 MB of evictable cache.
pub const DEFAULT_POLICY: StoragePolicy = StoragePolicy {
    auto_download: AutoDownload::Any,
    cache_budget_bytes: 50 * 1024 * 1024,
};

#[derive(Serialize, Deserialize)]
struct ManifestDto {
    schema: u32,
    entries: Vec<EntryDto>,
}

#[derive(Serialize, Deserialize)]
struct EntryDto {
    key: String,
    title: String,
    course_code: Option<String>,
    attachment_id: String,
    etag: Option<String>,
    last_modified: Option<String>,
    remote_size: Option<u64>,
    hash: String,
    size: u64,
    downloaded_at: i64,
    last_opened_at: Option<i64>,
    retention: String,
}

#[derive(Serialize, Deserialize)]
struct PolicyDto {
    auto_download: String,
    cache_budget_bytes: u64,
}

fn retention_name(r: Retention) -> &'static str {
    match r {
        Retention::Current => "current",
        Retention::Pinned => "pinned",
        Retention::Cached => "cached",
    }
}

fn retention_from(s: &str) -> Option<Retention> {
    match s {
        "current" => Some(Retention::Current),
        "pinned" => Some(Retention::Pinned),
        "cached" => Some(Retention::Cached),
        _ => None,
    }
}

fn to_dto(m: &Manifest) -> ManifestDto {
    ManifestDto {
        schema: SCHEMA,
        entries: m
            .entries
            .values()
            .map(|e| EntryDto {
                key: e.key.0.clone(),
                title: e.title.clone(),
                course_code: e.course_code.clone(),
                attachment_id: e.rev.attachment_id.clone(),
                etag: e.rev.etag.clone(),
                last_modified: e.rev.last_modified.clone(),
                remote_size: e.rev.size,
                hash: to_hex(&e.hash),
                size: e.size,
                downloaded_at: e.downloaded_at,
                last_opened_at: e.last_opened_at,
                retention: retention_name(e.retention).to_string(),
            })
            .collect(),
    }
}

fn from_dto(dto: ManifestDto) -> Manifest {
    let mut manifest = Manifest {
        schema: SCHEMA,
        ..Manifest::default()
    };
    for e in dto.entries {
        // A row that cannot be read is dropped; its blob is GC'd as an orphan.
        let (Some(hash), Some(retention)) = (from_hex(&e.hash), retention_from(&e.retention))
        else {
            continue;
        };
        let key = SyllabusKey(e.key);
        manifest.entries.insert(
            key.clone(),
            ManifestEntry {
                key,
                title: e.title,
                course_code: e.course_code,
                rev: RemoteRev {
                    attachment_id: e.attachment_id,
                    etag: e.etag,
                    last_modified: e.last_modified,
                    size: e.remote_size,
                },
                hash,
                size: e.size,
                downloaded_at: e.downloaded_at,
                last_opened_at: e.last_opened_at,
                retention,
            },
        );
    }
    manifest
}

/// Write to `<path>.tmp`, fsync, rename over `path`.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SyllabusError> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    let mut file = std::fs::File::create(&tmp).map_err(|e| io_err(&e))?;
    file.write_all(bytes).map_err(|e| io_err(&e))?;
    file.sync_all().map_err(|e| io_err(&e))?;
    drop(file);
    std::fs::rename(&tmp, path).map_err(|e| io_err(&e))
}

/// Reads the manifest; missing → empty; unreadable/newer schema → empty
/// (blobs then become orphans and are GC'd; they can be re-downloaded).
pub fn load() -> Manifest {
    let Ok(text) = std::fs::read_to_string(paths::manifest_file()) else {
        return Manifest::default();
    };
    match serde_json::from_str::<ManifestDto>(&text) {
        Ok(dto) if dto.schema <= SCHEMA => from_dto(dto),
        _ => Manifest::default(),
    }
}

/// Atomically replaces `index.json`.
pub fn save(manifest: &Manifest) -> Result<(), SyllabusError> {
    let json =
        serde_json::to_vec(&to_dto(manifest)).map_err(|e| SyllabusError::Storage(e.to_string()))?;
    write_atomic(&paths::manifest_file(), &json)
}

/// Reads the policy, defaulting when missing.
pub fn load_policy() -> StoragePolicy {
    let Ok(text) = std::fs::read_to_string(paths::policy_file()) else {
        return DEFAULT_POLICY;
    };
    let Ok(dto) = serde_json::from_str::<PolicyDto>(&text) else {
        return DEFAULT_POLICY;
    };
    StoragePolicy {
        auto_download: match dto.auto_download.as_str() {
            "off" => AutoDownload::Off,
            "unmetered" => AutoDownload::UnmeteredOnly,
            _ => AutoDownload::Any,
        },
        cache_budget_bytes: dto.cache_budget_bytes,
    }
}

/// Atomically replaces `policy.json`.
pub fn save_policy(policy: &StoragePolicy) -> Result<(), SyllabusError> {
    let dto = PolicyDto {
        auto_download: match policy.auto_download {
            AutoDownload::Off => "off",
            AutoDownload::UnmeteredOnly => "unmetered",
            AutoDownload::Any => "any",
        }
        .to_string(),
        cache_budget_bytes: policy.cache_budget_bytes,
    };
    let json = serde_json::to_vec(&dto).map_err(|e| SyllabusError::Storage(e.to_string()))?;
    write_atomic(&paths::policy_file(), &json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::syllabus::model::ContentHash;

    #[test]
    fn manifest_round_trips_through_dto() {
        let key = SyllabusKey("CS301".into());
        let mut m = Manifest {
            schema: SCHEMA,
            ..Manifest::default()
        };
        m.entries.insert(
            key.clone(),
            ManifestEntry {
                key,
                title: "DBMS".into(),
                course_code: Some("CS301".into()),
                rev: RemoteRev {
                    attachment_id: "12".into(),
                    etag: Some("e".into()),
                    last_modified: None,
                    size: Some(9),
                },
                hash: ContentHash([3; 32]),
                size: 9,
                downloaded_at: 10,
                last_opened_at: Some(11),
                retention: Retention::Pinned,
            },
        );
        let json = serde_json::to_string(&to_dto(&m)).unwrap();
        let back = from_dto(serde_json::from_str(&json).unwrap());
        assert_eq!(back, m);
    }

    #[test]
    fn unreadable_rows_are_dropped() {
        let dto = ManifestDto {
            schema: SCHEMA,
            entries: vec![EntryDto {
                key: "A".into(),
                title: "A".into(),
                course_code: None,
                attachment_id: "1".into(),
                etag: None,
                last_modified: None,
                remote_size: None,
                hash: "nothex".into(),
                size: 1,
                downloaded_at: 0,
                last_opened_at: None,
                retention: "cached".into(),
            }],
        };
        assert!(from_dto(dto).entries.is_empty());
    }
}
