//! Presence server: friends' places on the map come from the Cloudflare
//! presence Worker (MongoDB behind it) instead of Supabase, in every build
//! with a URL built in (the Release workflow's `OPENNET_PRESENCE_URL`).
//! Dev builds can change it under Settings → Developer tools → Presence
//! server URL (`off`: Supabase). Design and API:
//! `docs/presence-service.md`, `services/presence-worker/README.md`.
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
//! The official app ignores the saved setting and uses the built-in URL.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use super::grid::{Cell, Spot};
use super::presence::{FriendPresence, PresenceError};
use crate::core::supabase::http;
use crate::features::account::state::AccountState;
use crate::features::demo;
use crate::features::friends::cloud;
use crate::features::friends::remote::RemoteFriend;

const FILE: &str = "presence-server-url";
/// Grid version 0 in the packed spot: the `g30` grid.
const GRID_V0: u32 = 0;

/// Built in by the Release workflow (`OPENNET_PRESENCE_URL`): the
/// `PRESENCE_URL` repository variable, else the production Worker.
const BUILT_IN: Option<&str> = option_env!("OPENNET_PRESENCE_URL");

/// The presence server URL without a trailing `/`; `None`: Supabase.
/// The saved setting wins; `off` turns a built-in URL off.
pub fn url() -> Option<String> {
    // Never called: the demo answers itself. Any address keeps friends on
    // this service's path.
    if demo::active() {
        return Some("https://demo.invalid".to_owned());
    }
    if !crate::core::channel::DEVELOPER_TOOLS {
        return built_in();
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
    /// Where they are now.
    s: Option<i32>,
    /// Where they last were, when they aren't there now.
    p: Option<i32>,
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

pub(crate) fn clear_caches() {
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

// ── Quiet hours ──────────────────────────────────────────────────────────────

/// Friends' places are off from 21:00 to 07:00 IST (UTC+5:30): no spot is sent
/// and no friend's place is asked for, to save the service's daily requests.
/// The service refuses both calls then too. Friend requests still work.
pub const QUIET_FROM_IST: i64 = 21;
pub const QUIET_TO_IST: i64 = 7;
const IST_OFFSET_S: i64 = 5 * 3600 + 30 * 60;

/// Whether `unix` seconds fall in the quiet hours.
pub fn quiet_at(unix: i64) -> bool {
    let hour = (unix + IST_OFFSET_S).rem_euclid(86_400) / 3600;
    !(QUIET_TO_IST..QUIET_FROM_IST).contains(&hour)
}

pub(crate) fn quiet_error() -> PresenceError {
    PresenceError::Refused {
        hint: "quiet_hours".to_owned(),
        message: "Friends' places are off from 9 PM to 7 AM.".to_owned(),
    }
}

/// `Err` during the quiet hours.
pub(crate) fn check_quiet() -> Result<(), PresenceError> {
    if quiet_at(unix_now()) {
        Err(quiet_error())
    } else {
        Ok(())
    }
}

// ── Daily limits ─────────────────────────────────────────────────────────────
//
// Two answers pause calls until the next 00:00 UTC (05:30 IST):
// - mine: the service allows each account 100 calls a day, then answers `429`
//   with `x-opennet-limit: daily` and `Retry-After`;
// - everyone's: Cloudflare's free plan allows 100,000 requests a day for the
//   whole service, then answers `429` itself (an HTML page, error 1027).
// A refused call still counts against Cloudflare's daily total, so after one
// such answer this process stops calling until the reset.

/// Unix seconds until which calls wait (0: not paused).
static PAUSED_UNTIL: AtomicI64 = AtomicI64::new(0);
/// Why: `MINE` or `EVERYONE`.
static PAUSED_WHY: AtomicU8 = AtomicU8::new(0);
const MINE: u8 = 1;
const EVERYONE: u8 = 2;

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

fn seconds_to_utc_midnight(unix: i64) -> i64 {
    86_400 - unix.rem_euclid(86_400)
}

fn limit_error(why: u8) -> PresenceError {
    if why == EVERYONE {
        PresenceError::Refused {
            hint: "service_limit".to_owned(),
            message: "Friends' places are paused for everyone until 5:30 AM.".to_owned(),
        }
    } else {
        PresenceError::Refused {
            hint: "daily_limit".to_owned(),
            message: "You've used today's friends updates. They start again at 5:30 AM.".to_owned(),
        }
    }
}

/// `Err` while paused by a daily limit.
pub(crate) fn check_daily() -> Result<(), PresenceError> {
    if unix_now() < PAUSED_UNTIL.load(Ordering::Relaxed) {
        Err(limit_error(PAUSED_WHY.load(Ordering::Relaxed)))
    } else {
        Ok(())
    }
}

/// Which limit an answer is, and the seconds to wait, else `None`.
fn limit_wait(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
    now: i64,
) -> Option<(u8, i64)> {
    if status != reqwest::StatusCode::TOO_MANY_REQUESTS {
        return None;
    }
    let text = |name| {
        headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    };
    if text("x-opennet-limit") == "daily" {
        let wait = text(reqwest::header::RETRY_AFTER.as_str())
            .trim()
            .parse::<i64>()
            .unwrap_or(3600);
        return Some((MINE, wait.clamp(60, 86_400)));
    }
    // The service's own 429s are JSON (burst limits); Cloudflare's is a page.
    if text(reqwest::header::CONTENT_TYPE.as_str()).starts_with("text/html") {
        return Some((EVERYONE, seconds_to_utc_midnight(now).max(60)));
    }
    None
}

/// Pauses calls when `status`/`headers` are a daily-limit answer; returns the
/// error to show.
pub(crate) fn note_limit(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
) -> Option<PresenceError> {
    let now = unix_now();
    let (why, wait) = limit_wait(status, headers, now)?;
    PAUSED_WHY.store(why, Ordering::Relaxed);
    PAUSED_UNTIL.store(now + wait, Ordering::Relaxed);
    log::info!("presence server: daily limit reached ({why}), waiting {wait} s");
    Some(limit_error(why))
}

/// `PUT /v1/me/spot`. A code that can't be packed (an older zone id) is not
/// sent: sending `null` would read as ghost.
pub(crate) async fn put_spot(
    base: &str,
    token: &str,
    code: Option<&str>,
) -> Result<(), PresenceError> {
    super::presence::check_enabled()?;
    if demo::active() {
        return Ok(());
    }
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
    check_quiet()?;
    check_daily()?;
    let r = http()
        .put(format!("{base}/v1/me/spot"))
        .bearer_auth(token)
        .json(&serde_json::json!({ "s": s }))
        .send()
        .await
        .map_err(network)?;
    if r.status().is_success() {
        Ok(())
    } else if let Some(e) = note_limit(r.status(), r.headers()) {
        Err(e)
    } else {
        Err(refused(r.status()))
    }
}

/// `DELETE /v1/me` on sign-out, so friends stop seeing me at once (otherwise
/// they see where I last was for a day). Best effort: a failure is only logged.
pub async fn forget(token: &str) {
    if super::presence::check_enabled().is_ok() {
        delete_spot(token).await;
    } else {
        clear_caches(); // switching it off already deleted the spot
    }
}

/// Deletes my spot when sharing is switched off. The one call made with
/// "Friends and live map" just turned off: it is what makes me disappear.
pub async fn stop_sharing(account: AccountState) {
    if let Some(session) = account.fresh_session().await {
        delete_spot(&session.access_token).await;
    }
}

async fn delete_spot(token: &str) {
    if demo::active() {
        return;
    }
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
        Ok(r) => log::info!("presence server: spot delete answered {}", r.status()),
        Err(e) => log::info!("presence server: spot delete failed: {e}"),
    }
}

/// `DELETE /v1/me/account`: my profile, friendships, requests and spot.
/// Works with "Friends and live map" switched off and past the daily limit.
/// An account that isn't a student's has nothing here.
pub async fn delete_account(token: &str) -> Result<(), String> {
    if demo::active() {
        return Ok(());
    }
    let Some(base) = url() else { return Ok(()) };
    let r = http()
        .delete(format!("{base}/v1/me/account"))
        .bearer_auth(token)
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| {
            log::warn!("presence server: account delete failed: {e}");
            "Couldn't reach the server. Check your internet and try again.".to_owned()
        })?;
    let status = r.status();
    if status.is_success() || nothing_to_delete(status, &r.text().await.unwrap_or_default()) {
        return Ok(());
    }
    log::warn!("presence server: account delete answered {status}");
    Err(if status == reqwest::StatusCode::UNAUTHORIZED {
        "Sign in with Google again, then delete your account.".to_owned()
    } else {
        "Couldn't delete your friends data. Try again in a few minutes.".to_owned()
    })
}

/// The service's `403 students_only`: this account never had a profile on it.
fn nothing_to_delete(status: reqwest::StatusCode, body: &str) -> bool {
    status == reqwest::StatusCode::FORBIDDEN
        && serde_json::from_str::<serde_json::Value>(body)
            .is_ok_and(|v| v["code"] == "students_only")
}

/// My spot, from the map screen.
pub async fn set_my_zone(
    account: AccountState,
    base: &str,
    zone: Option<&str>,
) -> Result<(), PresenceError> {
    super::presence::check_enabled()?;
    if demo::active() {
        return Ok(());
    }
    check_quiet()?;
    check_daily()?;
    let (_, s) = super::presence::session(account).await?;
    put_spot(base, &s.access_token, zone).await
}

/// Friends' places: the service's answer joined with the roster's names.
pub async fn friends(
    account: AccountState,
    base: &str,
) -> Result<Vec<FriendPresence>, PresenceError> {
    super::presence::check_enabled()?;
    if demo::active() {
        // Signed out of the demo's account: no friends, like the real map.
        super::presence::session(account).await?;
        let entries: Vec<Entry> =
            serde_json::from_value(demo::server::places()).map_err(super::presence::unexpected)?;
        return Ok(join(&cloud::friends(account).await?, &entries));
    }
    check_quiet()?;
    check_daily()?;
    let (_, s) = super::presence::session(account).await?;
    let user = s.user.id.clone();
    let roster = cloud::friends(account).await?;

    let etag = with_caches(&user, |c| c.friends.as_ref().map(|(e, _)| e.clone()));
    let mut req = http()
        .get(format!("{base}/v1/friends?last=1"))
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
    } else if let Some(e) = note_limit(r.status(), r.headers()) {
        return Err(e);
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
                zone_id: e.s.or(e.p).and_then(unpack),
                updated_at: Some(e.t),
                here: e.s.is_some(),
                ghost: e.s.or(e.p).is_none(),
            },
            // Not sharing with me, or no spot in the last day.
            None => FriendPresence {
                id: f.id.clone(),
                name: f.name.clone(),
                avatar_url: f.avatar_url.clone(),
                zone_id: None,
                updated_at: None,
                here: false,
                ghost: f.ghost,
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    #[test]
    fn deleting_a_non_student_account_finds_nothing_to_delete() {
        let students_only = r#"{"error":"only students","code":"students_only"}"#;
        let forbidden = reqwest::StatusCode::FORBIDDEN;
        assert!(nothing_to_delete(forbidden, students_only));
        assert!(!nothing_to_delete(forbidden, "<html>"));
        assert!(!nothing_to_delete(
            reqwest::StatusCode::UNAUTHORIZED,
            students_only
        ));
    }

    #[test]
    fn nothing_is_sent_while_friends_and_live_map_are_off() {
        crate::background::prefs::TEST_OVERRIDE.with(|c| c.set(Some(false)));
        // A real spot and a real base: it must stop before any request.
        let spot = block_on(put_spot("http://127.0.0.1:9", "t", Some("B1")));
        assert_eq!(spot, Err(PresenceError::Disabled));
        let stored = block_on(super::super::presence::set_my_zone_stored(None));
        assert_eq!(stored, Err(PresenceError::Disabled));
        assert_eq!(super::super::presence::check_enabled_with(true), Ok(()));
        crate::background::prefs::TEST_OVERRIDE.with(|c| c.set(None));
    }

    #[test]
    fn packs_like_the_service() {
        // The example in services/presence-worker/src/spot.ts.
        assert_eq!(pack("g30:41:17:21"), Some(2_687_255));
        assert_eq!(unpack(2_687_255).as_deref(), Some("g30:41:17:21"));
        for code in ["g30:0:0:00", "g30:4095:4095:22", "g30:90:70:12"] {
            assert_eq!(unpack(pack(code).unwrap()).as_deref(), Some(code));
        }
    }

    #[test]
    fn only_limit_answers_pause() {
        use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE, RETRY_AFTER};
        let tmr = reqwest::StatusCode::TOO_MANY_REQUESTS;
        let now = 1_766_448_000; // 00:00 UTC
        let mut h = HeaderMap::new();
        h.insert("x-opennet-limit", HeaderValue::from_static("daily"));
        h.insert(RETRY_AFTER, HeaderValue::from_static("7200"));
        assert_eq!(limit_wait(tmr, &h, now), Some((MINE, 7200)));
        assert_eq!(limit_wait(reqwest::StatusCode::OK, &h, now), None);
        h.insert(RETRY_AFTER, HeaderValue::from_static("5"));
        assert_eq!(limit_wait(tmr, &h, now), Some((MINE, 60)));
        h.insert(RETRY_AFTER, HeaderValue::from_static("soon"));
        assert_eq!(limit_wait(tmr, &h, now), Some((MINE, 3600)));
        // The service's burst limit (JSON) doesn't pause.
        let mut burst = HeaderMap::new();
        burst.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        assert_eq!(limit_wait(tmr, &burst, now), None);
        // Cloudflare's own page: everyone, until 00:00 UTC.
        let mut cf = HeaderMap::new();
        cf.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("text/html; charset=UTF-8"),
        );
        assert_eq!(limit_wait(tmr, &cf, now + 3600), Some((EVERYONE, 82_800)));
    }

    #[test]
    fn quiet_from_9_pm_to_7_am_ist() {
        let midnight_ist = 1_766_448_000 - (5 * 3600 + 30 * 60); // 00:00 IST
        let at = |h: i64, m: i64| quiet_at(midnight_ist + h * 3600 + m * 60);
        assert!(at(0, 0) && at(6, 59) && at(21, 0) && at(23, 59));
        assert!(!at(7, 0) && !at(12, 0) && !at(20, 59));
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
            friend("d", true, false),
        ];
        let entries = [
            Entry {
                i: "a".into(),
                s: Some(2_687_255),
                p: None,
                t: 100,
            },
            Entry {
                i: "b".into(),
                s: None,
                p: None,
                t: 90,
            },
            Entry {
                i: "stranger".into(),
                s: Some(1),
                p: None,
                t: 1,
            },
            Entry {
                i: "d".into(),
                s: None,
                p: Some(2_687_255),
                t: 50,
            },
        ];
        let out = join(&roster, &entries);
        assert_eq!(out.len(), 4, "only friends in the roster");
        assert_eq!(out[0].name, "A");
        assert_eq!(out[0].zone_id.as_deref(), Some("g30:41:17:21"));
        assert_eq!(out[0].updated_at, Some(100));
        assert!(out[0].here);
        assert!(!out[3].here && !out[3].ghost, "a last place is not here");
        assert_eq!(out[3].zone_id.as_deref(), Some("g30:41:17:21"));
        assert!(out[1].ghost && out[1].zone_id.is_none());
        assert!(out[2].ghost, "hidden from me per Supabase");
        assert!(out[2].updated_at.is_none());
    }
}
