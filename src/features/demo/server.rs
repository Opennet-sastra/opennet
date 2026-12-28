//! The friends service's answers in the demo: same shapes as
//! `services/presence-worker`, worked out here. Two made-up friends, both on
//! campus, who can be hidden from and removed like real ones.

use std::sync::Mutex;

use serde_json::{json, Value};

use super::seed::{FRIENDS, ME};
use crate::features::campus_map::grid::Spot;
use crate::features::campus_map::presence::PresenceError;
use crate::features::campus_map::presence_server::pack;

struct State {
    /// Ghost mode off.
    sharing: bool,
    friends: Vec<Link>,
}

struct Link {
    reg: &'static str,
    /// I show them my spot.
    share: bool,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut guard = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    f(guard.get_or_insert_with(|| State {
        sharing: true,
        friends: FRIENDS
            .iter()
            .map(|f| Link {
                reg: f.reg,
                share: true,
            })
            .collect(),
    }))
}

/// Back to the start: both friends, sharing on.
pub fn reset() {
    *STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// For anything only a real server can do.
pub fn refused(message: &str) -> PresenceError {
    PresenceError::Refused {
        hint: "demo".to_owned(),
        message: message.to_owned(),
    }
}

/// Whether I share my spot (not in ghost mode).
pub fn sharing() -> bool {
    with(|s| s.sharing)
}

pub fn set_sharing(on: bool) {
    with(|s| s.sharing = on);
}

/// Answers one call of `friends::cloud`.
pub fn call(
    method: &reqwest::Method,
    path: &str,
    body: Option<&Value>,
) -> Result<String, PresenceError> {
    let on = body.and_then(|b| b["on"].as_bool()).unwrap_or(false);
    let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
    match (method.as_str(), parts.as_slice()) {
        ("POST", ["me"]) => Ok(json!({
            "reg": ME.reg, "name": ME.name, "sharing": sharing(),
        })
        .to_string()),
        ("PUT", ["me", "sharing"]) => {
            set_sharing(on);
            Ok("{}".to_owned())
        }
        ("GET", ["roster"]) => Ok(roster().to_string()),
        ("PUT", ["friends", reg, "share"]) => {
            with(|s| {
                for f in s.friends.iter_mut().filter(|f| f.reg == *reg) {
                    f.share = on;
                }
            });
            Ok("{}".to_owned())
        }
        ("DELETE", ["friends", reg]) => {
            with(|s| s.friends.retain(|f| f.reg != *reg));
            Ok("{}".to_owned())
        }
        ("POST", ["requests"]) => Err(refused(
            "The demo can't add friends: it never contacts anyone.",
        )),
        _ => Err(refused(super::NOT_IN_DEMO)),
    }
}

fn roster() -> Value {
    let friends: Vec<Value> = with(|s| {
        s.friends
            .iter()
            .filter_map(|l| {
                let f = FRIENDS.iter().find(|f| f.reg == l.reg)?;
                Some(json!({
                    "i": f.id, "reg": f.reg, "name": f.name, "share": l.share, "ghost": false,
                }))
            })
            .collect()
    });
    json!({ "friends": friends, "incoming": [], "outgoing": [] })
}

/// Where the friends are now, as `GET /v1/friends` answers: seen a few
/// minutes ago, whenever it is asked.
pub fn places() -> Value {
    let now = chrono::Utc::now().timestamp();
    let left: Vec<&str> = with(|s| s.friends.iter().map(|f| f.reg).collect());
    FRIENDS
        .iter()
        .filter(|f| left.contains(&f.reg))
        .map(|f| {
            json!({
                "i": f.id,
                "s": pack(&Spot::at(f.at.0, f.at.1).code()),
                "p": null,
                "t": now - f.minutes_ago * 60,
            })
        })
        .collect()
}
