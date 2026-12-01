//! Minimal read-only PostgREST client (anon key, RLS select-only).
//! Requires an HTTP client crate (see doc: wiring); kept behind this file.

use super::dto::{BundleDto, RevisionDto, TrackDto};
use super::CalendarError;
use crate::features::academic_calendar::model::TrackId;

/// Supabase project URL + anon key, injected at build time
/// (`option_env!("SUPABASE_URL")`, `option_env!("SUPABASE_ANON_KEY")`).
#[derive(Clone, Debug)]
pub struct SupabaseConfig {
    pub url: String,
    pub anon_key: String,
}

impl SupabaseConfig {
    /// Reads the compiled-in config; `None` when either value is missing.
    pub fn from_build_env() -> Option<Self> {
        todo!()
    }
}

/// Thin HTTP wrapper; sends `apikey` + `Authorization: Bearer <anon>`,
/// 10 s timeout, reports reachability via `crate::ui` `report_network`.
#[derive(Clone)]
pub struct SupabaseClient {
    config: SupabaseConfig,
}

impl SupabaseClient {
    /// Wraps a config.
    pub fn new(config: SupabaseConfig) -> Self {
        todo!()
    }

    /// `GET /rest/v1/calendars?select=...&active=is.true&order=sort_order`.
    pub async fn fetch_tracks(&self) -> Result<Vec<TrackDto>, CalendarError> {
        todo!()
    }

    /// `GET /rest/v1/calendar_revisions?calendar_id=eq.<id>` (one tiny row).
    pub async fn fetch_revision(&self, track: &TrackId) -> Result<RevisionDto, CalendarError> {
        todo!()
    }

    /// `POST /rest/v1/rpc/calendar_bundle {"p_calendar_id": id}`: days,
    /// events and semesters read in one transaction (consistent snapshot).
    pub async fn fetch_bundle(&self, track: &TrackId) -> Result<BundleDto, CalendarError> {
        todo!()
    }
}
