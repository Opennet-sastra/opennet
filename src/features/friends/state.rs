//! The one friends list every screen reads (Friends screen, Timetable's
//! Friends tab, and later more), provided once at the app root.
//!
//! A friend can have two halves:
//! - **account**: their opennet (Google) account on the server: the map spot.
//! - **timetable**: reg no + DOB on this phone: the timetable from the portal.
//!
//! A QR adds both; reg no + DOB adds only the timetable; a typed invite code
//! only the account. [`merge`] joins the halves into one [`Person`].

use dioxus::prelude::*;

use super::me::{self, Me};
use super::model::Friend;
use super::remote::RemoteFriend;
use super::store;

/// One person in the friends list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// Stable key: `u:<account id>` or `r:<reg no>`.
    pub key: String,
    pub name: String,
    pub account: Option<RemoteFriend>,
    pub timetable: Option<Friend>,
}

impl Person {
    pub fn reg_no(&self) -> Option<&str> {
        self.timetable
            .as_ref()
            .map(|f| f.reg_no.as_str())
            .or_else(|| self.account.as_ref()?.reg_no.as_deref())
    }
}

/// Joins server friends and timetable friends: same account id, or the same
/// reg no. Server friends first (in server order), then timetable-only ones.
/// The nickname the user typed wins over the Google name.
pub fn merge(remote: &[RemoteFriend], local: &[Friend]) -> Vec<Person> {
    let mut used = vec![false; local.len()];
    let mut people: Vec<Person> = remote
        .iter()
        .map(|r| {
            let found = local.iter().enumerate().position(|(i, f)| {
                !used[i]
                    && (f.account_id.as_deref() == Some(r.id.as_str())
                        || r.reg_no.as_deref().is_some_and(|reg| reg == f.reg_no))
            });
            let timetable = found.map(|i| {
                used[i] = true;
                local[i].clone()
            });
            let name = timetable
                .as_ref()
                .map(|f| f.nickname.clone())
                .filter(|n| !n.is_empty() && Some(n.as_str()) != r.reg_no.as_deref())
                .unwrap_or_else(|| {
                    if r.name.is_empty() {
                        "Friend".to_owned()
                    } else {
                        r.name.clone()
                    }
                });
            Person {
                key: format!("u:{}", r.id),
                name,
                account: Some(r.clone()),
                timetable,
            }
        })
        .collect();
    people.extend(
        local
            .iter()
            .zip(&used)
            .filter(|(_, u)| !**u)
            .map(|(f, _)| Person {
                key: format!("r:{}", f.reg_no),
                name: f.nickname.clone(),
                account: None,
                timetable: Some(f.clone()),
            }),
    );
    people
}

/// Shared friends state. Cheap to copy (signals).
#[derive(Clone, Copy, PartialEq)]
pub struct FriendsStore {
    /// Timetable friends (this phone).
    pub friends: Signal<Vec<Friend>>,
    /// Save errors for the timetable friends.
    pub error: Signal<Option<String>>,
    /// Server friends, as of the last refresh.
    pub remote: Signal<Vec<RemoteFriend>>,
    pub remote_loaded: Signal<bool>,
    pub remote_error: Signal<Option<String>>,
    /// My QR keys and friends' cards waiting.
    pub me: Signal<Me>,
}

impl FriendsStore {
    pub fn people(&self) -> Vec<Person> {
        merge(&self.remote.read(), &self.friends.read())
    }

    /// Adds or replaces (same reg no) and saves. Keeps a known account link
    /// when the new record has none (re-adding by reg no + DOB).
    pub fn upsert(mut self, mut friend: Friend) {
        {
            let mut list = self.friends.write();
            match list.iter_mut().find(|f| f.reg_no == friend.reg_no) {
                Some(slot) => {
                    if friend.account_id.is_none() {
                        friend.account_id.clone_from(&slot.account_id);
                    }
                    *slot = friend;
                }
                None => list.push(friend),
            }
        }
        self.persist();
    }

    pub fn remove(mut self, reg_no: &str) {
        self.friends.write().retain(|f| f.reg_no != reg_no);
        self.persist();
    }

    fn persist(mut self) {
        let result = store::save(&self.friends.peek());
        self.error.set(result.err());
    }

    /// Changes and saves my side (QR keys, cards waiting). Returns a message on failure.
    pub fn update_me(mut self, change: impl FnOnce(&mut Me)) -> Result<(), String> {
        let mut next = self.me.peek().clone();
        change(&mut next);
        me::save(&next)?;
        self.me.set(next);
        Ok(())
    }
}

/// Creates the store; call once, at the app root.
pub fn use_friends_provider() -> FriendsStore {
    use_context_provider(|| FriendsStore {
        friends: Signal::new(store::load()),
        error: Signal::new(None),
        remote: Signal::new(Vec::new()),
        remote_loaded: Signal::new(false),
        remote_error: Signal::new(None),
        me: Signal::new(migrate_dob(me::load())),
    })
}

/// Older versions kept my DOB in the sealed file, for the account that was
/// active. It moves to the identity file, to be checked with the parent
/// portal before it is used.
fn migrate_dob(me: Me) -> Me {
    let Some(dob) = me.legacy_dob() else {
        return me;
    };
    let registry = crate::features::auth::accounts::load();
    let reg = registry
        .get(&registry.active)
        .map(|a| a.reg_no.clone())
        .filter(|r| !r.is_empty());
    if let Some(reg) = reg {
        if super::identity::IDENTITY.peek().dob_for(&reg).is_none() {
            if let Err(e) = super::identity::update(|i| i.set_dob(&reg, dob, false)) {
                log::warn!("friends: could not move my DOB: {e}");
                return me;
            }
        }
    }
    let mut next = me;
    next.legacy_dob = None;
    if let Err(e) = me::save(&next) {
        log::warn!("friends: could not save: {e}");
    }
    next
}

pub fn use_friends() -> FriendsStore {
    use_context::<FriendsStore>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::friends::model::FriendTimetable;

    fn remote(id: &str, name: &str, reg: Option<&str>) -> RemoteFriend {
        RemoteFriend {
            id: id.into(),
            name: name.into(),
            avatar_url: None,
            reg_no: reg.map(Into::into),
            zone_id: None,
            updated_at: None,
            ghost: false,
            i_share_zone: true,
        }
    }

    fn local(reg: &str, nick: &str, account: Option<&str>) -> Friend {
        Friend {
            reg_no: reg.into(),
            nickname: nick.into(),
            dob: "2004-01-01".into(),
            timetable: FriendTimetable::default(),
            account_id: account.map(Into::into),
        }
    }

    #[test]
    fn joins_by_account_then_by_reg_no() {
        let r = [
            remote("a", "Arjun Kumar", None),
            remote("b", "Meera S", Some("124003200")),
            remote("c", "Kiran", None),
        ];
        let l = [
            local("124003100", "Arjun", Some("a")),
            local("124003200", "124003200", None),
            local("124003300", "Ravi", None),
        ];
        let p = merge(&r, &l);
        assert_eq!(p.len(), 4);
        assert_eq!((p[0].key.as_str(), p[0].name.as_str()), ("u:a", "Arjun"));
        assert!(p[0].timetable.is_some());
        // Nickname was only the reg no: the Google name reads better.
        assert_eq!(p[1].name, "Meera S");
        assert_eq!(p[1].reg_no(), Some("124003200"));
        assert!(p[2].timetable.is_none(), "code-only friend");
        assert_eq!(
            (p[3].key.as_str(), p[3].name.as_str()),
            ("r:124003300", "Ravi")
        );
        assert!(p[3].account.is_none());
    }

    #[test]
    fn one_local_record_joins_one_person_only() {
        let r = [remote("a", "A", Some("1")), remote("b", "B", Some("1"))];
        let l = [local("1", "One", None)];
        let p = merge(&r, &l);
        assert_eq!(p.len(), 2);
        assert!(p[0].timetable.is_some());
        assert!(p[1].timetable.is_none());
    }
}
