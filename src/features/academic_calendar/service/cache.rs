//! On-disk cache in the app data dir:
//! `academic_calendar/tracks.json` and `academic_calendar/<track_id>.json`
//! (`{ fetched_at, track, bundle }`). Atomic writes (temp + rename).

use super::dto::{BundleDto, TrackDto};
use super::CalendarError;
use crate::features::academic_calendar::model::TrackId;

/// Cached bundle for a track plus its fetch time (unix seconds).
#[derive(Clone, Debug)]
pub struct CachedBundle {
    pub fetched_at: i64,
    pub track: TrackDto,
    pub bundle: BundleDto,
}

/// Reads a track's cached bundle; `None` if missing or unreadable.
pub fn load_bundle(track: &TrackId) -> Option<CachedBundle> {
    todo!()
}

/// Writes a track's bundle atomically.
pub fn save_bundle(entry: &CachedBundle) -> Result<(), CalendarError> {
    todo!()
}

/// Cached track list (picker works offline).
pub fn load_tracks() -> Vec<TrackDto> {
    todo!()
}

/// Saves the track list.
pub fn save_tracks(tracks: &[TrackDto]) -> Result<(), CalendarError> {
    todo!()
}

/// Deletes every cached bundle except `keep` (after switching track).
pub fn prune(keep: &TrackId) -> Result<(), CalendarError> {
    todo!()
}
