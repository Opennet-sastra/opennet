//! Presence server (experiment, dev and debug builds only): friends' places
//! on the map come from the MongoDB presence service instead of Supabase.
//! Set under Settings → Developer tools → Presence server URL; empty (the
//! default) means Supabase, exactly as before. Design and API:
//! `docs/presence-service.md`, `services/presence/README.md`.
//!
//! With a URL set:
//! - **My spot** goes to `PUT /v1/me/spot` as one packed integer (see
//!   [`pack`]), from the map screen and from the background job.
//! - **Who may see me** is worked out by the service from friendships on it
//!   (`features::friends::cloud`): the phone never sends a viewer list.
//! - **Friends' places** come from `GET /v1/friends` (an unchanged answer is a
//!   `304` with no body) and are joined on the phone with the names in the
//!   roster (`GET /v1/roster`, checked again after a minute with its `ETag`).
//! - Sign-in stays Supabase's (student Google accounts only): the service
//!   checks the same access token.
//!
//! Never in the official app (`core::channel::DEVELOPER_TOOLS`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;

use super::grid::{Cell, Spot};
use super::presence::{FriendPresence, PresenceError};
use crate::core::supabase::http;
use crate::features::account::state::AccountState;
use crate::features::friends::cloud;
use crate::features::friends::remote::RemoteFriend;

const FILE: &str = "presence-server-url";
/// Grid version 0 in the packed spot: the `g30` grid.
const GRID_V0: u32 = 0;

/// Built into dev builds from the `PRESENCE_URL` repository variable (the
/// Release workflow's `OPENNET_PRESENCE_URL`), so testers need not type it.
const BUILT_IN: Option<&str> = option_env!("OPENNET_PRESENCE_URL");

/// The presence server URL without a trailing `/`; `None`: Supabase.
/// The saved setting wins; `off` turns a built-in URL off.
pub fn url() -> Option<String> {
    if !crate::core::channel::DEVELOPER_TOOLS {
        return None;
    }
    resolve(&saved_text(), BUILT_IN)
}

/// The setting as typed, else the built-in URL.
fn resolve(saved: &str, built_in: Option<&str>) -> Option<String> {
    match saved.trim() {
        "" => built_in.and_then(super::live::normalize),
        s if s.eq_ignore_ascii_case("off") => None,
        s => super::live::normalize(s),
    }
}

/// The built-in URL, for the settings field's hint.
pub fn built_in() -> Option<String> {
    BUILT_IN.and_then(super::live::normalize)
}

/// Saves the URL as typed (empty or invalid: Supabase).
pub fn set_url(text: &str) {
    let Some(dir) = crate::ui::theme::prefs::data_dir() else {
        return;
    };
    let path = dir.join(FILE);
    let result = if text.trim().is_empty() {
        if path.exists() {
            std::fs::remove_file(&path)
        } else {
            Ok(())
        }
    } else {
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, text.trim()))
    };
    if let Err(e) = result {
        log::warn!("presence server: could not save the URL: {e}");
    }
    clear_caches();
}

/// The saved text as typed, for the settings field.
pub fn saved_text() -> String {
    crate::ui::theme::prefs::data_dir()
        .and_then(|d| std::fs::read_to_string(d.join(FILE)).ok())
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// A `g30:<col>:<row>:<dx><dy>` code as the service's packed integer:
/// bits 30–28 grid version, 27–16 col, 15–4 row, 3–0 `dx * 3 + dy`.
/// `None` for a zone id, or a square outside `0..4096`.
pub fn pack(code: &str) -> Option<i32> {
    let spot = Spot::parse(code)?;
    let col = u32::try_from(spot.cell.col).ok().filter(|&c| c <= 0xFFF)?;
    let row = u32::try_from(spot.cell.row).ok().filter(|&r| r <= 0xFFF)?;
    let sub = u32::from(spot.dx) * 3 + u32::from(spot.dy);
    i32::try_from((GRID_V0 << 28) | (col << 16) | (row << 4) | sub).ok()
}

/// The packed integer back to a `g30` code; `None` if it isn't one.
pub fn unpack(s: i32) -> Option<String> {
    let v = u32::try_from(s).ok()?;
    let sub = v & 0xF;
    if v >> 28 != GRID_V0 || sub > 8 {
        return None;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // 12 bits, 0..3
    let spot = Spot {
        cell: Cell {
            col: ((v >> 16) & 0xFFF) as i32,
            row: ((v >> 4) & 0xFFF) as i32,
        },
        dx: (sub / 3) as u8,
        dy: (sub % 3) as u8,
    };
    Some(spot.code())
}

/// One friend in `GET /v1/friends`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Entry {
    i: String,
    s: Option<i32>,
    t: i64,
}

/// What this process remembers, per signed-in user.
#[derive(Default)]
struct Caches {
    user: String,
    /// The last `GET /v1/friends` answer and its `ETag`.
    friends: Option<(String, Vec<Entry>)>,
}

static CACHES: Mutex<Option<Caches>> = Mutex::new(None);

fn with_caches<R>(user: &str, f: impl FnOnce(&mut Caches) -> R) -> R {
    let mut guard = CACHES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let c = guard.get_or_insert_with(Caches::default);
    if c.user != user {
        *c = Caches {
            user: user.to_owned(),
            ..Caches::default()
        };
    }
    f(c)
}

fn clear_caches() {
    *CACHES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    cloud::clear();
}

#[allow(clippy::needless_pass_by_value)] // used as `map_err(network)`
fn network(e: reqwest::Error) -> PresenceError {
    log::warn!("presence server: {e}");
    PresenceError::Network(e.to_string())
}

fn refused(status: reqwest::StatusCode) -> PresenceError {
    PresenceError::Server(format!("presence server answered {status}"))
}

/// `PUT /v1/me/spot`. A code that can't be packed (an older zone id) is not
/// sent: sending `null` would read as ghost.
pub(crate) async fn put_spot(
    base: &str,
    token: &str,
    code: Option<&str>,
) -> Result<(), PresenceError> {
    let s = match code {
        None => None,
        Some(c) => {
            let Some(s) = pack(c) else {
                log::info!("presence server: not a grid spot, not sent");
                return Ok(());
            };
            Some(s)
        }
    };
    let r = http()
        .put(format!("{base}/v1/me/spot"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "s": s }))
        .send()
        .await
        .map_err(network)?;
    if r.status().is_success() {
        Ok(())
    } else {
        Err(refused(r.status()))
    }
}

/// `DELETE /v1/me` on sign-out, so friends stop seeing me at once (otherwise
/// the spot expires after 30 minutes). Best effort: a failure is only logged.
pub async fn forget(token: &str) {
    let Some(base) = url() else { return };
    clear_caches();
    let result = http()
        .delete(format!("{base}/v1/me"))
        .bearer_auth(token)
        .timeout(Duration::from_secs(5))
        .send()
        .await;
    match result {
        Ok(r) if r.status().is_success() => {}
        Ok(r) => log::info!("presence server: sign-out delete answered {}", r.status()),
        Err(e) => log::info!("presence server: sign-out delete failed: {e}"),
    }
}

/// My spot, from the map screen.
pub async fn set_my_zone(
    account: AccountState,
    base: &str,
    zone: Option<&str>,
) -> Result<(), PresenceError> {
    let (_, s) = super::presence::session(account).await?;
    put_spot(base, &s.access_token, zone).await
}

/// Friends' places: the service's answer joined with the roster's names.
pub async fn friends(
    account: AccountState,
    base: &str,
) -> Result<Vec<FriendPresence>, PresenceError> {
    let (_, s) = super::presence::session(account).await?;
    let user = s.user.id.clone();
    let roster = cloud::friends(account).await?;

    let etag = with_caches(&user, |c| c.friends.as_ref().map(|(e, _)| e.clone()));
    let mut req = http()
        .get(format!("{base}/v1/friends"))
        .bearer_auth(&s.access_token);
    if let Some(e) = &etag {
        req = req.header(reqwest::header::IF_NONE_MATCH, e);
    }
    let r = req.send().await.map_err(network)?;
    let entries = if r.status() == reqwest::StatusCode::NOT_MODIFIED {
        with_caches(&user, |c| c.friends.as_ref().map(|(_, v)| v.clone())).unwrap_or_default()
    } else if r.status().is_success() {
        let tag = r
            .headers()
            .get(reqwest::header::ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let entries: Vec<Entry> = r.json().await.map_err(network)?;
        if let Some(tag) = tag {
            with_caches(&user, |c| c.friends = Some((tag, entries.clone())));
        }
        entries
    } else {
        return Err(refused(r.status()));
    };
    Ok(join(&roster, &entries))
}

/// Every friend in the roster, with a place when the service has one.
fn join(roster: &[RemoteFriend], entries: &[Entry]) -> Vec<FriendPresence> {
    let by_id: HashMap<&str, &Entry> = entries.iter().map(|e| (e.i.as_str(), e)).collect();
    roster
        .iter()
        .map(|f| match by_id.get(f.id.as_str()) {
            Some(e) => FriendPresence {
                id: f.id.clone(),
                name: f.name.clone(),
                avatar_url: f.avatar_url.clone(),
                zone_id: e.s.and_then(unpack),
                updated_at: Some(e.t),
                ghost: e.s.is_none(),
            },
            // Not sharing with me, or no spot in the last 30 minutes.
            None => FriendPresence {
                id: f.id.clone(),
                name: f.name.clone(),
                avatar_url: f.avatar_url.clone(),
                zone_id: None,
                updated_at: None,
                ghost: f.ghost,
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_like_the_service() {
        // The example in services/presence/src/spot.rs.
        assert_eq!(pack("g30:41:17:21"), Some(2_687_255));
        assert_eq!(unpack(2_687_255).as_deref(), Some("g30:41:17:21"));
        for code in ["g30:0:0:00", "g30:4095:4095:22", "g30:90:70:12"] {
            assert_eq!(unpack(pack(code).unwrap()).as_deref(), Some(code));
        }
    }

    #[test]
    fn setting_beats_built_in_url() {
        let b = Some("https://built.example/");
        assert_eq!(resolve("", b).as_deref(), Some("https://built.example"));
        assert_eq!(resolve("", None), None);
        assert_eq!(resolve(" OFF ", b), None);
        assert_eq!(
            resolve("https://mine.example", b).as_deref(),
            Some("https://mine.example")
        );
        assert_eq!(resolve("not a url", b), None);
    }

    #[test]
    fn refuses_what_is_not_a_grid_spot() {
        assert_eq!(pack("soc"), None);
        assert_eq!(pack("g30:-1:3:00"), None);
        assert_eq!(pack("g30:4096:3:00"), None);
        assert_eq!(unpack(-1), None);
        assert_eq!(unpack(9), None);
        assert_eq!(unpack(1 << 28), None); // unknown grid version
    }

    fn friend(id: &str, share: bool, ghost: bool) -> RemoteFriend {
        RemoteFriend {
            id: id.into(),
            name: id.to_uppercase(),
            avatar_url: None,
            reg_no: None,
            zone_id: None,
            updated_at: None,
            ghost,
            i_share_zone: share,
        }
    }

    #[test]
    fn joins_places_with_names() {
        let roster = [
            friend("a", true, false),
            friend("b", true, false),
            friend("c", false, true),
        ];
        let entries = [
            Entry {
                i: "a".into(),
                s: Some(2_687_255),
                t: 100,
            },
            Entry {
                i: "b".into(),
                s: None,
                t: 90,
            },
            Entry {
                i: "stranger".into(),
                s: Some(1),
                t: 1,
            },
        ];
        let out = join(&roster, &entries);
        assert_eq!(out.len(), 3, "only friends in the roster");
        assert_eq!(out[0].name, "A");
        assert_eq!(out[0].zone_id.as_deref(), Some("g30:41:17:21"));
        assert_eq!(out[0].updated_at, Some(100));
        assert!(out[1].ghost && out[1].zone_id.is_none());
        assert!(out[2].ghost, "hidden from me per Supabase");
        assert!(out[2].updated_at.is_none());
    }
}
