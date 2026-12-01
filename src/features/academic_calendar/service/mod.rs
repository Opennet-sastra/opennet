//! IO for the academic calendar: Supabase reads, the on-disk cache, the
//! selected track preference and personal date notes. No date logic here.

pub mod cache;
pub mod dto;
pub mod notes;
pub mod prefs;
pub mod supabase;

use super::logic::parse::ParseError;
use super::model::{AcademicCalendar, CalendarTrack, Revision, TrackId};
use supabase::SupabaseClient;

/// Errors surfaced to the calendar state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CalendarError {
    /// Network unreachable / Supabase down; cached data stays visible.
    Offline,
    /// Non-2xx from PostgREST (status, short body).
    Http(u16, String),
    /// Payload failed validation; the cache is left untouched.
    Parse(ParseError),
    /// Supabase URL / anon key missing from the build.
    NotConfigured,
    /// Local read/write failed.
    Storage(String),
}

/// Facade the state layer talks to. Cheap to clone.
#[derive(Clone)]
pub struct CalendarService {
    client: SupabaseClient,
}

impl CalendarService {
    /// Builds the service from the compiled-in Supabase config.
    pub fn new() -> Result<Self, CalendarError> {
        todo!()
    }

    /// Cached calendar for `track`, if any (sync, used for first paint and
    /// by other features' services).
    pub fn cached(&self, track: &TrackId) -> Option<AcademicCalendar> {
        todo!()
    }

    /// Selectable tracks (network, falls back to the cached list).
    pub async fn tracks(&self) -> Result<Vec<CalendarTrack>, CalendarError> {
        todo!()
    }

    /// Re-downloads `track` only when the server revision differs from
    /// `known` (or `force`). `Ok(None)` = unchanged. On success the new
    /// snapshot is written to the cache before being returned.
    pub async fn refresh(
        &self,
        track: &CalendarTrack,
        known: Option<&Revision>,
        force: bool,
    ) -> Result<Option<AcademicCalendar>, CalendarError> {
        todo!()
    }
}
