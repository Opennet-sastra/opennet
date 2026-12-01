//! IO for the mess menu: Supabase reads, the on-disk cache and prefs.
//! No date or meal logic here. Reuses the academic calendar's compiled-in
//! Supabase config (same project, anon key, RLS select-only).
//!
//! Cache: `mess/directory.json`, `mess/<mess_id>.json`
//! (`{ fetched_at, revision, bundle }`), `mess/prefs.json`. Atomic writes.

use crate::features::academic_calendar::service::supabase::SupabaseConfig;
use crate::features::mess::model::{MessId, MessInfo, MessMenu, MessPrefs};

/// Errors surfaced to the mess state. Cached data always stays visible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MessError {
    Offline,
    /// Non-2xx from PostgREST (status, short body).
    Http(u16, String),
    /// Payload failed validation; the cache is left untouched.
    Parse(String),
    NotConfigured,
    Storage(String),
}

/// Facade the state layer talks to. Cheap to clone.
#[derive(Clone)]
pub struct MessService {
    config: SupabaseConfig,
}

impl MessService {
    /// Builds the service from the compiled-in Supabase config.
    pub fn new() -> Result<Self, MessError> {
        todo!()
    }

    /// Cached snapshot for `mess` (sync; first paint, works offline).
    pub fn cached(&self, mess: &MessId) -> Option<MessMenu> {
        todo!()
    }

    /// Cached mess list, else `logic::default_directory()`.
    pub fn cached_directory(&self) -> Vec<MessInfo> {
        todo!()
    }

    /// `GET /rest/v1/messes?select=id,name,match_keywords&active=is.true`.
    pub async fn fetch_directory(&self) -> Result<Vec<MessInfo>, MessError> {
        todo!()
    }

    /// Re-downloads `mess` only when `GET /rest/v1/mess_revisions?mess_id=eq.<id>`
    /// differs from `known` (or `force`). Then `POST /rest/v1/rpc/mess_bundle`
    /// returns both weeks + timings + anchors in one consistent snapshot.
    /// `Ok(None)` = unchanged. Validated, then cached, then returned.
    pub async fn refresh(
        &self,
        mess: &MessId,
        known: Option<&str>,
        force: bool,
    ) -> Result<Option<MessMenu>, MessError> {
        todo!()
    }
}

/// Parse + validate a bundle: 7 days per week, every meal kind present
/// (empty items allowed), windows ordered and non-overlapping, anchors on
/// Mondays. Unknown diet strings -> `Diet::Unknown`, never an error.
pub fn parse_bundle(json: &str) -> Result<MessMenu, MessError> {
    todo!()
}

/// Load persisted prefs (default when missing or unreadable).
pub fn load_prefs() -> MessPrefs {
    todo!()
}

/// Persist prefs atomically.
pub fn save_prefs(prefs: &MessPrefs) -> Result<(), MessError> {
    todo!()
}

/// Current IST date-time (UTC + 5:30, independent of the device timezone).
/// The only clock read in the feature.
pub fn now_ist() -> crate::features::mess::model::LocalDateTime {
    todo!()
}
