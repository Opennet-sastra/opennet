//! The friends RPCs on Supabase (migration `friends_v2`). Map presence and
//! invite codes stay in `campus_map::presence`; this adds what the Friends
//! screen needs. Errors are `PresenceError`, shared with the map.
//!
//! Until `friends_v2` is applied, `friends_overview` is missing: the screen
//! falls back to `friends_presence` (see [`overview`]).

use serde::Deserialize;

use crate::features::account::state::AccountState;
use crate::features::campus_map::presence::{self, rpc, unexpected, PresenceError};

/// One friend from the server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RemoteFriend {
    pub id: String,
    pub name: String,
    pub avatar_url: Option<String>,
    pub reg_no: Option<String>,
    pub zone_id: Option<String>,
    /// Unix seconds.
    pub updated_at: Option<i64>,
    /// They hide their spot (ghost mode, or from me only).
    pub ghost: bool,
    /// I show them my spot.
    pub i_share_zone: bool,
}

#[derive(Deserialize)]
struct Row {
    friend_id: String,
    display_name: Option<String>,
    avatar_url: Option<String>,
    #[serde(default)]
    reg_no: Option<String>,
    zone_id: Option<String>,
    updated_at: Option<String>,
    #[serde(default)]
    ghost: bool,
    #[serde(default = "yes")]
    i_share_zone: bool,
}

fn yes() -> bool {
    true
}

fn unix(t: Option<String>) -> Option<i64> {
    t.and_then(|t| chrono::DateTime::parse_from_rfc3339(&t).ok())
        .map(|t| t.timestamp())
}

/// Parses `friends_overview` (or `friends_presence`, which lacks some columns).
pub fn parse(body: &str) -> Result<Vec<RemoteFriend>, String> {
    let rows: Vec<Row> = serde_json::from_str(body).map_err(|e| e.to_string())?;
    Ok(rows
        .into_iter()
        .map(|r| RemoteFriend {
            id: r.friend_id,
            name: r.display_name.unwrap_or_default(),
            avatar_url: r.avatar_url,
            reg_no: r.reg_no.filter(|s| !s.is_empty()),
            zone_id: r.zone_id,
            updated_at: unix(r.updated_at),
            ghost: r.ghost,
            i_share_zone: r.i_share_zone,
        })
        .collect())
}

/// A function the server doesn't have yet (migration not applied).
fn missing(e: &PresenceError) -> bool {
    matches!(e, PresenceError::Server(m) | PresenceError::Refused { message: m, .. }
        if m.contains("Could not find the function") || m.contains("does not exist"))
}

/// All my friends on the server.
pub async fn overview(account: AccountState) -> Result<Vec<RemoteFriend>, PresenceError> {
    if super::cloud::active() {
        return super::cloud::friends(account).await;
    }
    let body = match rpc(account, "friends_overview", serde_json::json!({})).await {
        Err(e) if missing(&e) => rpc(account, "friends_presence", serde_json::json!({})).await?,
        other => other?,
    };
    parse(&body).map_err(unexpected)
}

/// Attaches my reg no to my opennet profile (visible to friends only).
/// Quietly does nothing on a server without `friends_v2`.
pub async fn set_my_reg_no(account: AccountState, reg_no: &str) -> Result<(), PresenceError> {
    match rpc(
        account,
        "set_my_reg_no",
        serde_json::json!({ "p_reg_no": reg_no }),
    )
    .await
    {
        Err(e) if missing(&e) => Ok(()),
        other => other.map(drop),
    }
}

/// Show (`true`) or hide my spot from one friend.
pub async fn set_share_zone(
    account: AccountState,
    friend_id: &str,
    share: bool,
) -> Result<(), PresenceError> {
    if super::cloud::active() {
        return super::cloud::set_share(account, friend_id, share).await;
    }
    rpc(
        account,
        "set_friend_share_zone",
        serde_json::json!({ "p_friend": friend_id, "p_share": share }),
    )
    .await
    .map(drop)
}

/// Who I just became friends with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redeemed {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize)]
struct RedeemRow {
    friend_id: String,
    display_name: Option<String>,
}

/// Redeems a friend's code with my sealed card for them. `Ok(None)` = wrong,
/// used or expired code. Falls back to `redeem_invite` (no reply) on a server
/// without `friends_v2`.
pub async fn redeem(
    account: AccountState,
    code: &str,
    reply: Option<&str>,
) -> Result<Option<Redeemed>, PresenceError> {
    let body = match rpc(
        account,
        "redeem_invite_v2",
        serde_json::json!({ "p_code": code, "p_reply": reply }),
    )
    .await
    {
        Err(e) if missing(&e) => {
            rpc(
                account,
                "redeem_invite",
                serde_json::json!({ "p_code": code }),
            )
            .await?
        }
        other => other?,
    };
    let rows: Vec<RedeemRow> = serde_json::from_str(&body).map_err(unexpected)?;
    Ok(rows.into_iter().next().map(|r| Redeemed {
        id: r.friend_id,
        name: r.display_name.unwrap_or_default(),
    }))
}

/// A sealed card a friend left for one of my QR codes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub code: String,
    pub friend_id: String,
    pub name: String,
    pub sealed: String,
}

#[derive(Deserialize)]
struct ReplyRow {
    code: String,
    friend_id: String,
    display_name: Option<String>,
    reply: String,
}

/// Collects (and clears on the server) the cards friends left for my codes.
/// Empty on a server without `friends_v2`.
pub async fn claim_replies(account: AccountState) -> Result<Vec<Reply>, PresenceError> {
    let body = match rpc(account, "claim_invite_replies", serde_json::json!({})).await {
        Err(e) if missing(&e) => return Ok(Vec::new()),
        other => other?,
    };
    let rows: Vec<ReplyRow> = serde_json::from_str(&body).map_err(unexpected)?;
    Ok(rows
        .into_iter()
        .map(|r| Reply {
            code: r.code,
            friend_id: r.friend_id,
            name: r.display_name.unwrap_or_default(),
            sealed: r.reply,
        })
        .collect())
}

/// Re-exported so screens need one import for friend calls.
pub use presence::{create_invite, Invite};

/// Unfriends `friend_id` in both directions.
pub async fn remove_friend(account: AccountState, friend_id: &str) -> Result<(), PresenceError> {
    if super::cloud::active() {
        return super::cloud::unfriend(account, friend_id).await;
    }
    presence::remove_friend(account, friend_id).await
}

/// Ghost mode off (`true`) or on (`false`).
pub async fn set_sharing(account: AccountState, sharing: bool) -> Result<(), PresenceError> {
    if super::cloud::active() {
        return super::cloud::set_sharing(account, sharing).await;
    }
    presence::set_sharing(account, sharing).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_overview_and_old_presence_rows() {
        let body = r#"[
          {"friend_id":"a","display_name":"Arjun","avatar_url":null,"reg_no":"124003123",
           "zone_id":"g30:1:2","updated_at":"2026-12-20T10:00:00+00:00","ghost":false,"i_share_zone":false,
           "since":"2026-12-01T00:00:00+00:00"},
          {"friend_id":"b","display_name":"Meera","avatar_url":null,"zone_id":null,"updated_at":null}
        ]"#;
        let v = parse(body).unwrap();
        assert_eq!(v[0].reg_no.as_deref(), Some("124003123"));
        assert!(!v[0].i_share_zone);
        assert_eq!(v[0].updated_at, Some(1_797_760_800));
        assert_eq!(v[1].reg_no, None);
        assert!(v[1].i_share_zone, "old rows: sharing as before");
        assert!(!v[1].ghost);
    }

    #[test]
    fn missing_function_is_recognised() {
        assert!(missing(&PresenceError::Server(
            "Could not find the function public.friends_overview without parameters in the schema cache".into()
        )));
        assert!(!missing(&PresenceError::Server("permission denied".into())));
    }
}
