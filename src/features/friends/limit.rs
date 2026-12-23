//! The friend limit: at most [`FRIEND_LIMIT`] friends, server friends and
//! timetable-only friends together. People who already have more keep them
//! all; only adding a new one is blocked. The servers enforce the same number
//! (`friend_limit()` in the `friend_limit` migration, `MAX_FRIENDS` in the dev
//! presence worker).

use super::model::Friend;
use super::remote::RemoteFriend;
use super::state::merge;

/// How many friends one person can have until they help keep opennet going.
pub const FRIEND_LIMIT: usize = 5;

/// The server's `hint` (Supabase) / `code` (dev worker) for a refused add.
pub const LIMIT_HINT: &str = "friend_limit";

/// Shown when an add is refused on the phone or by a server.
pub const LIMIT_MESSAGE: &str = "You're at your 5-friend limit.";

/// People counted against the limit: server friends plus timetable-only
/// friends, once each. A phone friend is the same person as a server friend
/// when the account id or the reg no matches (the rule [`merge`] uses).
pub fn count(remote: &[RemoteFriend], local: &[Friend]) -> usize {
    merge(remote, local).len()
}

/// True when no new friend can be added.
pub fn reached(count: usize) -> bool {
    count >= FRIEND_LIMIT
}

/// The list's section title: "Friends (3/5)". Past the limit (friends added
/// before it existed) it is just "Friends (7)": "7/5" would read as an error.
pub fn section_title(count: usize) -> String {
    if count > FRIEND_LIMIT {
        format!("Friends ({count})")
    } else {
        format!("Friends ({count}/{FRIEND_LIMIT})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::friends::model::FriendTimetable;

    fn remote(id: &str, reg: Option<&str>) -> RemoteFriend {
        RemoteFriend {
            id: id.into(),
            name: id.into(),
            avatar_url: None,
            reg_no: reg.map(Into::into),
            zone_id: None,
            updated_at: None,
            ghost: false,
            i_share_zone: true,
        }
    }

    fn local(reg: &str, account: Option<&str>) -> Friend {
        Friend {
            reg_no: reg.into(),
            nickname: reg.into(),
            dob: "2004-01-01".into(),
            timetable: FriendTimetable::default(),
            account_id: account.map(Into::into),
        }
    }

    #[test]
    fn counts_server_and_timetable_only_friends() {
        let r = [remote("a", None), remote("b", None)];
        let l = [local("1", None), local("2", None), local("3", None)];
        assert_eq!(count(&r, &l), 5);
    }

    #[test]
    fn same_person_on_both_sides_counts_once() {
        let r = [remote("a", Some("10")), remote("b", None)];
        // "10" matches by reg no, "20" by account id.
        let l = [local("10", None), local("20", Some("b")), local("30", None)];
        assert_eq!(count(&r, &l), 3);
    }

    #[test]
    fn limit_is_reached_at_five() {
        assert!(!reached(0));
        assert!(!reached(4));
        assert!(reached(5));
        assert!(reached(7));
    }

    #[test]
    fn title_shows_the_limit_until_it_is_passed() {
        assert_eq!(section_title(0), "Friends (0/5)");
        assert_eq!(section_title(3), "Friends (3/5)");
        assert_eq!(section_title(5), "Friends (5/5)");
        assert_eq!(section_title(7), "Friends (7)");
    }
}
