//! Friends presence: who is in which zone, through the Supabase RPCs
//! `friends_presence` and `set_my_zone` (see docs/features/map-friends.md).
//!
//! Network calls reuse the saved account session (refreshed when needed).
//! Tokens are never logged.

use std::cmp::Reverse;

use serde::Deserialize;

use crate::core::supabase::{http, SupabaseConfig};
use crate::features::account::model::Session;
use crate::features::account::service::{self, TokenError};

/// How often the map polls `friends_presence` while open.
pub const POLL_SECS: u64 = 30;
/// Re-send the current zone at least this often (the server expires it at 30 min).
pub const HEARTBEAT_SECS: u64 = 600;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FriendPresence {
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub zone_id: Option<String>,
    /// Unix seconds.
    pub updated_at: Option<i64>,
}

#[derive(Debug)]
pub enum PresenceError {
    NotConfigured,
    SignedOut,
    Network(String),
    Server(String),
}

impl PresenceError {
    pub fn message(&self) -> String {
        match self {
            Self::NotConfigured => "This build has no Supabase project.".to_owned(),
            Self::SignedOut => "Sign in to see your friends.".to_owned(),
            Self::Network(m) => format!("Could not reach the server ({m}). Check your connection."),
            Self::Server(m) => format!("Server error: {m}"),
        }
    }
}

#[derive(Deserialize)]
struct Row {
    friend_id: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
    zone_id: Option<String>,
    updated_at: Option<String>,
}

/// Parses the `friends_presence` response body.
pub fn parse(body: &str) -> Result<Vec<FriendPresence>, String> {
    let rows: Vec<Row> = serde_json::from_str(body).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|r| FriendPresence {
            id: r.friend_id,
            name: r.display_name.unwrap_or_default(),
            avatar_url: r.avatar_url,
            zone_id: r.zone_id,
            updated_at: r
                .updated_at
                .and_then(|t| chrono::DateTime::parse_from_rfc3339(&t).ok())
                .map(|t| t.timestamp()),
        })
        .collect())
}

/// Friends with a known zone first, then most recently updated, then by name.
pub fn sorted(mut v: Vec<FriendPresence>) -> Vec<FriendPresence> {
    v.sort_by(|a, b| {
        (
            a.zone_id.is_none(),
            Reverse(a.updated_at),
            a.name.to_lowercase(),
        )
            .cmp(&(
                b.zone_id.is_none(),
                Reverse(b.updated_at),
                b.name.to_lowercase(),
            ))
    });
    v
}

/// "just now", "5 min ago", "1 h ago".
pub fn ago(updated_at: i64, now: i64) -> String {
    let secs = (now - updated_at).max(0);
    if secs < 60 {
        "just now".to_owned()
    } else if secs < 3600 {
        format!("{} min ago", secs / 60)
    } else {
        format!("{} h ago", secs / 3600)
    }
}

/// First letter of the name, uppercased (`?` when empty).
pub fn initial(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .map_or_else(|| "?".to_owned(), |c| c.to_uppercase().collect())
}

/// Loads and, when needed, refreshes the saved session.
async fn session() -> Result<(SupabaseConfig, Session), PresenceError> {
    let cfg = SupabaseConfig::from_build_env().ok_or(PresenceError::NotConfigured)?;
    let saved = service::load_session().ok_or(PresenceError::SignedOut)?;
    match service::fresh(&saved).await {
        Ok(s) => Ok((cfg, s)),
        Err(TokenError::Rejected(_)) => {
            service::clear_session();
            Err(PresenceError::SignedOut)
        }
        Err(TokenError::Unreachable(m)) => Err(PresenceError::Network(m)),
    }
}

/// Calls an RPC and returns the response body.
async fn rpc(name: &str, args: &serde_json::Value) -> Result<String, PresenceError> {
    let (cfg, s) = session().await?;
    let response = http()
        .post(format!("{}/rest/v1/rpc/{name}", cfg.url))
        .header("apikey", &cfg.anon_key)
        .bearer_auth(&s.access_token)
        .json(args)
        .send()
        .await
        .map_err(|e| PresenceError::Network(e.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| PresenceError::Network(e.to_string()))?;
    if status.is_success() {
        return Ok(body);
    }
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(PresenceError::SignedOut);
    }
    let message = serde_json::from_str::<serde_json::Value>(&body)
        .ok()
        .and_then(|v| v.get("message")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| format!("status {status}"));
    Err(PresenceError::Server(message))
}

pub async fn friends() -> Result<Vec<FriendPresence>, PresenceError> {
    let body = rpc("friends_presence", &serde_json::json!({})).await?;
    parse(&body).map_err(|e| PresenceError::Server(format!("unexpected answer: {e}")))
}

pub async fn set_my_zone(zone: Option<&str>) -> Result<(), PresenceError> {
    rpc("set_my_zone", &serde_json::json!({ "p_zone": zone }))
        .await
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fp(name: &str, zone: Option<&str>, at: Option<i64>) -> FriendPresence {
        FriendPresence {
            id: name.to_owned(),
            name: name.to_owned(),
            avatar_url: None,
            zone_id: zone.map(str::to_owned),
            updated_at: at,
        }
    }

    #[test]
    fn parses_body_with_null_zone() {
        let body = r#"[
          {"friend_id":"a","display_name":"Asha","avatar_url":null,
           "zone_id":"w674921391","updated_at":"2026-12-03T10:00:00.123+00:00"},
          {"friend_id":"b","display_name":"Ben","avatar_url":"https://x/y.png",
           "zone_id":null,"updated_at":null}]"#;
        let v = parse(body).unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].zone_id.as_deref(), Some("w674921391"));
        assert_eq!(v[0].updated_at, Some(1_796_292_000));
        assert_eq!(v[1].zone_id, None);
        assert_eq!(v[1].avatar_url.as_deref(), Some("https://x/y.png"));
        assert!(parse("not json").is_err());
        assert_eq!(parse("[]").unwrap(), Vec::new());
    }

    #[test]
    fn ago_text() {
        assert_eq!(ago(100, 130), "just now");
        assert_eq!(ago(100, 100 + 300), "5 min ago");
        assert_eq!(ago(0, 3600), "1 h ago");
        assert_eq!(ago(0, 3 * 3600 + 5), "3 h ago");
        assert_eq!(ago(500, 100), "just now");
    }

    #[test]
    fn initials() {
        assert_eq!(initial("  asha k"), "A");
        assert_eq!(initial(""), "?");
    }

    #[test]
    fn sort_order() {
        let v = sorted(vec![
            fp("Zed", None, Some(900)),
            fp("Cy", Some("z"), Some(100)),
            fp("Bo", Some("z"), Some(200)),
            fp("Al", Some("z"), Some(200)),
        ]);
        let names: Vec<_> = v.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Al", "Bo", "Cy", "Zed"]);
    }
}
