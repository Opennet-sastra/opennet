//! Friends on the opennet MongoDB service (dev builds with a presence server
//! URL, Settings → Developer tools). Supabase stays for sign-in only; friends,
//! requests, spot sharing and ghost mode live on the service.
//!
//! - **Who I am** is the register number in my Google email
//!   (`128156078@sastra.ac.in`). The service reads it from the token and
//!   refuses anyone else (faculty, personal Gmail). Portal accounts on this
//!   phone are not part of Friends.
//! - **Adding** is a request by reg no (typed, or from a QR that carries only
//!   the reg no); the friend accepts.
//! - **Timetables** still come from SASTRA's parent portal with the friend's
//!   reg no + DOB. Once friends, each phone seals its own reg no + DOB to the
//!   other's long-term key (`card.rs`) and leaves it on the service, which
//!   can't open it. A new key (reinstall) makes friends seal a new card.
//!
//! API: services/presence-worker/src/index.ts.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use dioxus::prelude::*;
use serde::Deserialize;

use super::card::{self, Card};
use super::identity::IDENTITY;
use super::model::Friend;
use super::remote::RemoteFriend;
use super::service::{fetch_timetable, FetchError};
use super::state::FriendsStore;
use super::support::{self, Limits, Supporter};
use crate::core::supabase::http;
use crate::features::account::state::AccountState;
use crate::features::campus_map::presence::{self, PresenceError};
use crate::features::campus_map::presence_server;
use crate::features::demo;

/// The map asks for the roster again after this long. The ask carries the
/// last `ETag`, so an unchanged roster is a `304` with no body: cheap enough
/// that a friend adding, accepting or removing me shows within a minute.
const ROSTER_TTL: Duration = Duration::from_secs(60);

/// The service URL when friends live on MongoDB (a dev build with a presence
/// server URL); `None`: Supabase, as in the official app.
pub fn base() -> Option<String> {
    presence_server::url()
}

pub fn active() -> bool {
    base().is_some()
}

/// The register number in a SASTRA student email (`128156078@sastra.ac.in`),
/// else `None` (faculty, other domains). Same rule as the service.
pub fn student_reg(email: &str) -> Option<String> {
    let (local, domain) = email.trim().rsplit_once('@')?;
    let ok = domain.eq_ignore_ascii_case("sastra.ac.in")
        && (6..=12).contains(&local.len())
        && local.bytes().all(|b| b.is_ascii_digit());
    ok.then(|| local.to_owned())
}

/// Shown when a non-student account signs in while friends are on MongoDB.
pub const STUDENTS_ONLY: &str =
    "Sign in with your SASTRA student Google account (your reg no @sastra.ac.in). Faculty and personal accounts can't use Friends.";

// ── State ────────────────────────────────────────────────────────────────────

/// Me on the service.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CloudMe {
    pub reg: String,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    /// False = ghost mode.
    pub sharing: bool,
    /// Missing on older servers: 5 friends.
    #[serde(default)]
    pub limits: Option<Limits>,
    #[serde(default)]
    pub supporter: Option<Supporter>,
}

/// Someone in a request.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Requester {
    pub i: String,
    pub reg: String,
    pub name: String,
    #[serde(default)]
    pub avatar: Option<String>,
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
struct RosterFriend {
    i: String,
    reg: String,
    name: String,
    #[serde(default)]
    avatar: Option<String>,
    share: bool,
    ghost: bool,
    #[serde(default)]
    card: Option<String>,
    #[serde(default)]
    needs_card: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
struct Roster {
    friends: Vec<RosterFriend>,
    incoming: Vec<Requester>,
    outgoing: Vec<Requester>,
    #[serde(default)]
    limits: Option<Limits>,
    #[serde(default)]
    supporter: Option<Supporter>,
}

/// What the Friends screen shows from the service.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CloudState {
    pub me: Option<CloudMe>,
    pub incoming: Vec<Requester>,
    pub outgoing: Vec<Requester>,
    /// Friends still waiting for my card because my DOB isn't known yet.
    pub owe_cards: usize,
    pub loaded: bool,
}

pub static CLOUD: GlobalSignal<CloudState> = Signal::global(CloudState::default);

/// Process memory: the last roster (for the map and id → reg lookups) and the
/// reg nos whose timetable already failed this run (not retried until restart).
#[derive(Default)]
struct Cache {
    user: String,
    roster: Option<(Instant, String, Roster)>,
    failed: HashSet<String>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

fn with_cache<R>(user: &str, f: impl FnOnce(&mut Cache) -> R) -> R {
    let mut guard = CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let c = guard.get_or_insert_with(Cache::default);
    if c.user != user {
        *c = Cache {
            user: user.to_owned(),
            ..Cache::default()
        };
    }
    f(c)
}

/// Forget everything (sign-out, URL change).
pub fn clear() {
    *CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
    *CLOUD.write() = CloudState::default();
    support::reset();
}

/// The next roster read goes to the service.
pub fn invalidate() {
    if let Some(c) = CACHE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_mut()
    {
        c.roster = None;
    }
}

// ── HTTP ─────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct ErrorBody {
    #[serde(default)]
    code: String,
    #[serde(default)]
    error: String,
    /// `friend_limit`: the caller's cap.
    #[serde(default)]
    limit: Option<usize>,
    /// `friend_limit`: whose list is full, `me` or `them`.
    #[serde(default)]
    by: Option<String>,
}

/// The words for a refused add: mine is full (with my cap), or theirs is.
fn friend_limit_message(by: Option<&str>, limit: Option<usize>) -> String {
    if by == Some("them") {
        super::limit::THEIR_LIMIT_MESSAGE.to_owned()
    } else {
        super::limit::limit_message(limit.unwrap_or(super::limit::FREE_LIMIT))
    }
}

/// The service's refusal, worded for the student.
fn refusal(status: reqwest::StatusCode, body: &str) -> PresenceError {
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return PresenceError::SignedOut;
    }
    let e: ErrorBody = serde_json::from_str(body).unwrap_or(ErrorBody {
        code: String::new(),
        error: format!("status {status}"),
        limit: None,
        by: None,
    });
    let message = match e.code.as_str() {
        "students_only" => STUDENTS_ONLY.to_owned(),
        "not_on_opennet" => {
            "They aren't on opennet yet. Ask them to sign in with their student account first."
                .to_owned()
        }
        "own" => "That's your own reg no.".to_owned(),
        "no_profile" => "Open Friends once more, then try again.".to_owned(),
        "too_many_requests" => {
            "You have 50 open requests. Wait for some to be accepted.".to_owned()
        }
        "friend_limit" => friend_limit_message(e.by.as_deref(), e.limit),
        "no_request" => "That request was cancelled.".to_owned(),
        "not_friends" => "You aren't friends any more.".to_owned(),
        "slow_down" => "Too many changes at once. Try again in a few minutes.".to_owned(),
        "unavailable" => "The friends server is busy. Try again soon.".to_owned(),
        "update_app" => "Update opennet to use friends.".to_owned(),
        _ if e.error.is_empty() => format!("status {status}"),
        _ => e.error,
    };
    if e.code.is_empty() {
        PresenceError::Server(message)
    } else {
        PresenceError::Refused {
            hint: e.code,
            message,
        }
    }
}

#[allow(clippy::needless_pass_by_value)] // used as `map_err(network)`
fn network(e: reqwest::Error) -> PresenceError {
    log::warn!("friends service: {e}");
    PresenceError::Network(e.to_string())
}

/// Sends one call; `Ok(None)` for `304 Not Modified`, else the body.
async fn call(
    account: AccountState,
    method: reqwest::Method,
    path: &str,
    body: Option<serde_json::Value>,
    etag: Option<&str>,
) -> Result<(Option<String>, Option<String>), PresenceError> {
    presence::check_enabled()?;
    if demo::active() {
        presence::session(account).await?;
        return demo::server::call(&method, path, body.as_ref()).map(|b| (Some(b), None));
    }
    let base = base().ok_or(PresenceError::NotConfigured)?;
    // Sign-out and account deletion go through even past the daily limit.
    let always = method == reqwest::Method::DELETE && path.starts_with("/me");
    if !always {
        presence_server::check_daily()?;
    }
    let (_, s) = presence::session(account).await?;
    let mut req = http()
        .request(method, format!("{base}/v1{path}"))
        .bearer_auth(&s.access_token)
        .timeout(Duration::from_secs(15));
    if let Some(b) = body {
        req = req.json(&b);
    }
    if let Some(e) = etag {
        req = req.header(reqwest::header::IF_NONE_MATCH, e);
    }
    let r = req.send().await.map_err(network)?;
    let status = r.status();
    if status == reqwest::StatusCode::NOT_MODIFIED {
        return Ok((None, None));
    }
    if let Some(e) = presence_server::note_limit(status, r.headers()) {
        return Err(e);
    }
    let tag = r
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let text = r.text().await.map_err(network)?;
    if status.is_success() {
        Ok((Some(text), tag))
    } else {
        Err(refusal(status, &text))
    }
}

fn parse<T: serde::de::DeserializeOwned>(body: Option<&str>) -> Result<T, PresenceError> {
    serde_json::from_str(body.unwrap_or("null")).map_err(presence::unexpected)
}

fn user_id(account: AccountState) -> String {
    account.user().map_or_default(|u| u.id)
}

// ── Calls ────────────────────────────────────────────────────────────────────

/// My long-term card key: made once, kept sealed on this phone.
fn my_secret(store: FriendsStore) -> Option<[u8; 32]> {
    if let Some(s) = store.me.peek().card_secret() {
        return Some(s);
    }
    let (secret, _) = card::new_keys();
    match store.update_me(|me| me.set_card_secret(&secret)) {
        Ok(()) => Some(secret),
        Err(e) => {
            log::warn!("friends: could not keep my card key: {e}");
            None
        }
    }
}

/// Creates or refreshes my profile (name, picture and reg no come from the
/// Google token) with my card key.
pub async fn register(
    account: AccountState,
    store: FriendsStore,
) -> Result<CloudMe, PresenceError> {
    let key = my_secret(store).map(|s| URL_SAFE_NO_PAD.encode(card::public_of(&s)));
    let body = match key {
        Some(k) => serde_json::json!({ "key": k }),
        None => serde_json::json!({}),
    };
    let (text, _) = call(account, reqwest::Method::POST, "/me", Some(body), None).await?;
    let me: CloudMe = parse(text.as_deref())?;
    support::apply(me.limits, me.supporter.clone());
    CLOUD.write().me = Some(me.clone());
    Ok(me)
}

/// The roster: cached for the map, or fresh (`fresh`) for the Friends screen.
async fn roster(account: AccountState, fresh: bool) -> Result<Roster, PresenceError> {
    let user = user_id(account);
    let cached = with_cache(&user, |c| c.roster.clone());
    if let Some((at, _, r)) = &cached {
        if !fresh && at.elapsed() < ROSTER_TTL {
            return Ok(r.clone());
        }
    }
    let etag = cached.as_ref().map(|(_, e, _)| e.clone());
    let (text, tag) = call(
        account,
        reqwest::Method::GET,
        "/roster",
        None,
        etag.as_deref(),
    )
    .await?;
    let r = match (text, cached) {
        (None, Some((_, _, r))) => r,
        (text, _) => parse(text.as_deref())?,
    };
    let tag = tag.or(etag).unwrap_or_default();
    support::apply(r.limits, r.supporter.clone());
    with_cache(&user, |c| c.roster = Some((Instant::now(), tag, r.clone())));
    Ok(r)
}

fn to_remote(f: &RosterFriend) -> RemoteFriend {
    RemoteFriend {
        id: f.i.clone(),
        name: f.name.clone(),
        avatar_url: f.avatar.clone(),
        reg_no: Some(f.reg.clone()),
        zone_id: None,
        updated_at: None,
        ghost: f.ghost,
        i_share_zone: f.share,
    }
}

/// Friends for the map (names, who I share with), from the cached roster.
pub async fn friends(account: AccountState) -> Result<Vec<RemoteFriend>, PresenceError> {
    Ok(roster(account, false)
        .await?
        .friends
        .iter()
        .map(to_remote)
        .collect())
}

/// A friend's reg no from their user id (the map and person sheet use ids).
fn reg_of(account: AccountState, id: &str) -> Option<String> {
    with_cache(&user_id(account), |c| {
        c.roster
            .as_ref()?
            .2
            .friends
            .iter()
            .find(|f| f.i == id)
            .map(|f| f.reg.clone())
    })
}

/// What sending a request did.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Sent {
    /// `requested`, or `friends` (they had asked me already).
    pub status: String,
    pub reg: String,
    pub name: String,
}

pub async fn send_request(account: AccountState, reg: &str) -> Result<Sent, PresenceError> {
    let reg = super::logic::normalize_reg(reg);
    let (text, _) = call(
        account,
        reqwest::Method::POST,
        "/requests",
        Some(serde_json::json!({ "reg": reg })),
        None,
    )
    .await?;
    invalidate();
    parse(text.as_deref())
}

pub async fn accept(account: AccountState, reg: &str) -> Result<(), PresenceError> {
    call(
        account,
        reqwest::Method::POST,
        &format!("/requests/{reg}/accept"),
        None,
        None,
    )
    .await?;
    invalidate();
    Ok(())
}

/// Declines their request, or cancels mine.
pub async fn drop_request(account: AccountState, reg: &str) -> Result<(), PresenceError> {
    call(
        account,
        reqwest::Method::DELETE,
        &format!("/requests/{reg}"),
        None,
        None,
    )
    .await?;
    invalidate();
    Ok(())
}

pub async fn unfriend(account: AccountState, friend_id: &str) -> Result<(), PresenceError> {
    let reg = reg_of(account, friend_id).ok_or_else(|| presence::unexpected("unknown friend"))?;
    call(
        account,
        reqwest::Method::DELETE,
        &format!("/friends/{reg}"),
        None,
        None,
    )
    .await?;
    invalidate();
    Ok(())
}

pub async fn set_share(
    account: AccountState,
    friend_id: &str,
    on: bool,
) -> Result<(), PresenceError> {
    let reg = reg_of(account, friend_id).ok_or_else(|| presence::unexpected("unknown friend"))?;
    call(
        account,
        reqwest::Method::PUT,
        &format!("/friends/{reg}/share"),
        Some(serde_json::json!({ "on": on })),
        None,
    )
    .await?;
    invalidate();
    Ok(())
}

/// Ghost mode off (`true`) or on (`false`).
pub async fn set_sharing(account: AccountState, on: bool) -> Result<(), PresenceError> {
    call(
        account,
        reqwest::Method::PUT,
        "/me/sharing",
        Some(serde_json::json!({ "on": on })),
        None,
    )
    .await?;
    if let Some(me) = CLOUD.write().me.as_mut() {
        me.sharing = on;
    }
    Ok(())
}

async fn put_card(account: AccountState, reg: &str, sealed: &str) -> Result<(), PresenceError> {
    call(
        account,
        reqwest::Method::PUT,
        &format!("/friends/{reg}/card"),
        Some(serde_json::json!({ "card": sealed })),
        None,
    )
    .await
    .map(drop)
}

// ── Sync ─────────────────────────────────────────────────────────────────────

/// My card: reg no from my email, the DOB the parent portal accepted.
pub fn my_card(account: AccountState) -> Option<Card> {
    let user = account.user()?;
    let reg_no = student_reg(&user.email)?;
    let (dob, checked) = IDENTITY.peek().dob_for(&reg_no)?;
    checked.then_some(Card {
        reg_no,
        dob,
        name: user.name,
    })
}

/// Everything the Friends screen needs, in order: my profile, the roster,
/// my cards for friends who need one, and timetables from friends' cards.
/// Returns the names of friends whose timetable was just added.
pub async fn sync(
    account: AccountState,
    store: FriendsStore,
) -> Result<Vec<String>, PresenceError> {
    let mut remote_loaded = store.remote_loaded;
    let me = register(account, store).await?;
    let r = roster(account, true).await?;
    {
        let mut cloud = CLOUD.write();
        cloud.me = Some(me);
        cloud.incoming.clone_from(&r.incoming);
        cloud.outgoing.clone_from(&r.outgoing);
        cloud.loaded = true;
    }
    let mut remote = store.remote;
    remote.set(r.friends.iter().map(to_remote).collect());
    remote_loaded.set(true);

    // My card for friends who don't have one (new friends, or they reinstalled).
    let mine = my_card(account);
    let mut owe = 0;
    let mut sent_any = false;
    for f in r.friends.iter().filter(|f| f.needs_card.is_some()) {
        let Some(card) = &mine else {
            owe += 1;
            continue;
        };
        let key = f
            .needs_card
            .as_deref()
            .and_then(|k| URL_SAFE_NO_PAD.decode(k).ok())
            .and_then(|b| <[u8; 32]>::try_from(b).ok());
        let Some(sealed) = key.and_then(|k| card::seal(&k, card)) else {
            log::warn!("friends: a friend's card key is broken");
            continue;
        };
        match put_card(account, &f.reg, &sealed).await {
            Ok(()) => sent_any = true,
            Err(e) => log::warn!("friends: card for a friend: {}", e.message()),
        }
    }
    CLOUD.write().owe_cards = owe;
    if sent_any {
        invalidate();
    }

    // Friends' cards: their timetable from the parent portal.
    let Some(secret) = store.me.peek().card_secret() else {
        return Ok(Vec::new());
    };
    let user = user_id(account);
    let mut added = Vec::new();
    for f in &r.friends {
        let Some(card) = f.card.as_deref().and_then(|c| card::open(&secret, c)) else {
            continue;
        };
        // A card only counts for the reg no the service vouches for.
        if !card.reg_no.eq_ignore_ascii_case(&f.reg) {
            log::warn!("friends: a card for another reg no, ignored");
            continue;
        }
        let dob = card.dob.format("%Y-%m-%d").to_string();
        let have = store.friends.peek().iter().any(|l| {
            l.reg_no.eq_ignore_ascii_case(&f.reg) && l.dob == dob && !l.timetable.slots.is_empty()
        });
        if have || with_cache(&user, |c| c.failed.contains(&f.reg)) {
            continue;
        }
        match fetch_timetable(&f.reg, card.dob, chrono::Utc::now().timestamp()).await {
            Ok(timetable) => {
                store.upsert(Friend {
                    reg_no: f.reg.clone(),
                    nickname: f.name.clone(),
                    dob,
                    timetable,
                    account_id: Some(f.i.clone()),
                });
                added.push(f.name.clone());
            }
            Err(e) => {
                if matches!(e, FetchError::NoTimetable) {
                    // Between semesters: keep the DOB so a refresh works later.
                    store.upsert(Friend {
                        reg_no: f.reg.clone(),
                        nickname: f.name.clone(),
                        dob,
                        timetable: super::model::FriendTimetable::default(),
                        account_id: Some(f.i.clone()),
                    });
                }
                log::warn!("friends: timetable for a friend: {}", e.message());
                with_cache(&user, |c| c.failed.insert(f.reg.clone()));
            }
        }
    }
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_student_emails_have_a_reg_no() {
        assert_eq!(
            student_reg("128156078@sastra.ac.in").as_deref(),
            Some("128156078")
        );
        assert_eq!(
            student_reg(" 128156078@SASTRA.AC.IN ").as_deref(),
            Some("128156078")
        );
        for email in [
            "arjun.k@sastra.ac.in",
            "128156078@gmail.com",
            "12345@sastra.ac.in",
            "1234567890123@sastra.ac.in",
            "12815607x@sastra.ac.in",
            "128156078@mail.sastra.ac.in",
            "",
        ] {
            assert_eq!(student_reg(email), None, "{email}");
        }
    }

    #[test]
    fn refusals_read_well() {
        let e = refusal(
            reqwest::StatusCode::NOT_FOUND,
            r#"{"error":"not on opennet yet","code":"not_on_opennet"}"#,
        );
        assert!(matches!(&e, PresenceError::Refused { hint, .. } if hint == "not_on_opennet"));
        assert!(e.message().contains("aren't on opennet"));
        assert_eq!(
            refusal(reqwest::StatusCode::UNAUTHORIZED, ""),
            PresenceError::SignedOut
        );
        assert!(matches!(
            refusal(reqwest::StatusCode::BAD_GATEWAY, "<html>"),
            PresenceError::Server(_)
        ));
    }

    #[test]
    fn full_lists_are_worded_for_whose_it_is() {
        let e = refusal(
            reqwest::StatusCode::CONFLICT,
            r#"{"error":"at most 10 friends","code":"friend_limit","limit":10,"by":"me"}"#,
        );
        assert_eq!(e.message(), "You're at your 10-friend limit.");
        let e = refusal(
            reqwest::StatusCode::CONFLICT,
            r#"{"error":"at most 5 friends","code":"friend_limit","limit":5,"by":"them"}"#,
        );
        assert_eq!(e.message(), "Their friend list is full.");
        let e = refusal(
            reqwest::StatusCode::CONFLICT,
            r#"{"error":"at most 5 friends","code":"friend_limit"}"#,
        );
        assert_eq!(e.message(), "You're at your 5-friend limit.");
    }

    #[test]
    fn roster_parses() {
        let r: Roster = serde_json::from_str(
            r#"{"friends":[{"i":"a","reg":"128156078","name":"Arjun","share":true,"ghost":false,
                 "card":"xyz","needs_card":"k","at":1}],
                "incoming":[{"i":"b","reg":"128156079","name":"Bala","at":2}],"outgoing":[]}"#,
        )
        .unwrap();
        assert_eq!(r.friends[0].card.as_deref(), Some("xyz"));
        let f = to_remote(&r.friends[0]);
        assert_eq!(f.reg_no.as_deref(), Some("128156078"));
        assert!(f.i_share_zone && !f.ghost);
        assert_eq!(r.incoming[0].name, "Bala");
    }
}
