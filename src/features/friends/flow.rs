//! The steps behind the Friends screen's buttons: make my QR, add a friend
//! from a scanned QR, and collect the cards friends left for my QR codes.
//! Each step works on its own: a QR without an invite code still adds the
//! timetable, and a failed timetable fetch still keeps the map friendship.

use chrono::NaiveDate;
use dioxus::prelude::*;

use super::card::{self, Card};
use super::limit;
use super::model::Friend;
use super::qr::FriendQr;
use super::remote::{self, Redeemed};
use super::service::{fetch_timetable, FetchError};
use super::state::FriendsStore;
use crate::features::account::state::AccountState;
use crate::features::campus_map::presence::PresenceError;

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// My QR. With an opennet account it carries an invite code and a one-time
/// key (kept on this phone until the friend's reply arrives); without one,
/// only reg no + DOB (timetable-only friends). `fresh` forces a new code.
pub async fn make_qr(
    account: AccountState,
    store: FriendsStore,
    reg_no: &str,
    dob: NaiveDate,
    fresh: bool,
) -> Result<(FriendQr, Option<remote::Invite>), String> {
    let mut qr = FriendQr {
        code: None,
        reg_no: reg_no.to_owned(),
        dob,
        key: None,
    };
    if !account.signed_in() {
        return Ok((qr, None));
    }
    // Reuse the last code while it has an hour left: invite codes are
    // limited to 5 open at a time, and opening My QR shouldn't use one up.
    let reuse = if fresh {
        None
    } else {
        store.me.peek().current_qr(now())
    };
    let (invite, public) = if let Some(reused) = reuse {
        reused
    } else {
        let invite = remote::create_invite(account)
            .await
            .map_err(|e| e.message())?;
        let (secret, public) = card::new_keys();
        let shown = invite.clone();
        store.update_me(|me| me.add_key(&shown.code, &secret, now(), shown.expires_at))?;
        (invite, public)
    };
    qr.code = Some(invite.code.clone());
    qr.key = Some(public);
    Ok((qr, Some(invite)))
}

/// True when adding the person with `reg_no` would pass the friend limit:
/// I'm at the limit and they aren't a friend yet (re-adding keeps working).
pub fn blocked(store: FriendsStore, reg_no: &str) -> bool {
    let count = limit::count(&store.remote.read(), &store.friends.read());
    limit::reached(count, limit::cap())
        && !store.people().iter().any(|p| p.reg_no() == Some(reg_no))
}

/// What adding from a QR did, for the result message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    pub name: String,
    /// `None` = the QR had no invite code (or we have no account).
    pub map: Option<Result<(), String>>,
    pub timetable: Result<(), String>,
    /// They will get my timetable too (my card went with the redeem).
    pub sent_mine: bool,
}

/// Adds the friend in `qr`: redeems its code (map, both ways, with my sealed
/// card so they get my timetable), then reads their timetable.
pub async fn add_from_qr(
    account: AccountState,
    store: FriendsStore,
    qr: FriendQr,
    mine: Option<Card>,
) -> Added {
    let FriendQr {
        code,
        reg_no,
        dob,
        key,
    } = qr;
    if blocked(store, &reg_no) {
        return Added {
            name: reg_no,
            map: None,
            timetable: Err(limit::limit_message(limit::cap())),
            sent_mine: false,
        };
    }
    let mut redeemed: Option<Redeemed> = None;
    let mut sent_mine = false;
    let map = match (code, account.signed_in()) {
        (Some(code), true) => {
            let reply = match (key, mine) {
                (Some(key), Some(mine)) => card::seal(&key, &mine),
                _ => None,
            };
            Some(
                match remote::redeem(account, &code, reply.as_deref()).await {
                    Ok(Some(r)) => {
                        sent_mine = reply.is_some();
                        redeemed = Some(r);
                        Ok(())
                    }
                    Ok(None) => Err(
                        "This QR was already used or has expired. Ask them to show a new one."
                            .to_owned(),
                    ),
                    Err(PresenceError::Refused { hint, .. }) if hint == "already_friends" => Ok(()),
                    Err(e) => Err(e.message()),
                },
            )
        }
        _ => None,
    };
    let name = redeemed
        .as_ref()
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| reg_no.clone());
    let account_id = redeemed.map(|r| r.id);
    let timetable = match fetch_timetable(&reg_no, dob, now()).await {
        Ok(timetable) => {
            store.upsert(Friend {
                reg_no,
                nickname: name.clone(),
                dob: dob.format("%Y-%m-%d").to_string(),
                timetable,
                account_id: account_id.clone(),
            });
            Ok(())
        }
        // Portal down or a misread captcha: with the map friendship made,
        // keep their card (sealed) and try again next time Friends opens.
        // (Not when the portal has no timetable for them: that lasts weeks.)
        Err(e)
            if !matches!(e, FetchError::NoTimetable | FetchError::Format)
                && account_id.is_some() =>
        {
            let card = Card {
                reg_no: reg_no.clone(),
                dob,
                name: name.clone(),
            };
            let id = account_id.clone().unwrap_or_default();
            match store.update_me(|me| me.queue(id, name.clone(), card)) {
                Ok(()) => Err(format!(
                    "{} Will try again when you next open Friends.",
                    timetable_message(&e)
                )),
                Err(_) => Err(timetable_message(&e)),
            }
        }
        Err(e) => Err(timetable_message(&e)),
    };
    Added {
        name,
        map,
        timetable,
        sent_mine,
    }
}

/// True when `qr` is one of my own (any signed-in portal account): scanning
/// it would add myself.
pub fn is_mine(qr: &FriendQr, my_regs: &[String]) -> bool {
    my_regs
        .iter()
        .any(|r| r.trim().eq_ignore_ascii_case(qr.reg_no.trim()))
}

fn timetable_message(e: &FetchError) -> String {
    match e {
        FetchError::Rejected => {
            "The portal didn't accept their details (or misread the captcha). Try again.".to_owned()
        }
        other => other.message(),
    }
}

/// Collects friends' cards for my QR codes and reads their timetables.
/// Returns the names added. A card whose timetable can't be read yet stays
/// on this phone (sealed) and is tried again next time.
pub async fn collect_replies(account: AccountState, store: FriendsStore) -> Vec<String> {
    if !account.signed_in() {
        return Vec::new();
    }
    let replies = match remote::claim_replies(account).await {
        Ok(r) => r,
        Err(e) => {
            log::warn!("friends: claim replies: {}", e.message());
            Vec::new()
        }
    };
    // Open new cards and queue them with the ones waiting from before.
    let mut opened = Vec::new();
    for r in &replies {
        let Some(secret) = store.me.peek().key_for(&r.code) else {
            log::warn!("friends: a reply for a QR this phone didn't make");
            continue;
        };
        match card::open(&secret, &r.sealed) {
            Some(c) => opened.push((r.friend_id.clone(), r.name.clone(), c)),
            None => log::warn!("friends: a reply that doesn't open"),
        }
    }
    let codes: Vec<String> = replies.iter().map(|r| r.code.clone()).collect();
    let queued = opened.clone();
    if let Err(e) = store.update_me(|me| {
        for code in &codes {
            me.forget_key(code);
        }
        for (id, name, c) in queued {
            me.queue(id, name, c);
        }
        me.prune(now());
    }) {
        log::warn!("friends: could not save: {e}");
    }

    let mut added = Vec::new();
    let waiting = store.me.peek().waiting.clone();
    for w in waiting {
        let Some(dob) = w.dob() else { continue };
        match fetch_timetable(&w.reg_no, dob, now()).await {
            Ok(timetable) => {
                let name = if w.name.is_empty() {
                    w.reg_no.clone()
                } else {
                    w.name.clone()
                };
                store.upsert(Friend {
                    reg_no: w.reg_no.clone(),
                    nickname: name.clone(),
                    dob: w.dob.clone(),
                    timetable,
                    account_id: Some(w.account_id.clone()),
                });
                let _ = store.update_me(|me| me.unqueue(&w.reg_no));
                added.push(name);
            }
            // Wrong details won't fix themselves, but a misread captcha
            // looks the same: give up after a few tries.
            Err(FetchError::Rejected | FetchError::NoTimetable | FetchError::Format) => {
                log::warn!("friends: a friend's card was refused by the portal");
                let _ = store.update_me(|me| me.refused(&w.reg_no));
            }
            Err(e) => log::warn!("friends: timetable for a new friend: {}", e.message()),
        }
    }
    added
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_my_own_qr() {
        let qr = FriendQr {
            code: None,
            reg_no: "124003100".into(),
            dob: NaiveDate::from_ymd_opt(2004, 2, 1).unwrap(),
            key: None,
        };
        assert!(is_mine(&qr, &["124003200".into(), " 124003100".into()]));
        assert!(!is_mine(&qr, &["124003200".into()]));
        assert!(!is_mine(&qr, &[]));
    }
}
