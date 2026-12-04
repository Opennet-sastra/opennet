//! Friends tab: who's free now, a friend's timetable, add / refresh / remove.

mod add_sheet;
mod detail;
mod list;

use dioxus::prelude::*;

use super::model::Friend;
use super::store;
pub use list::FriendsTab;

/// Unix seconds now (device clock).
pub(super) fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

/// "today", "yesterday", "3 days ago".
pub(super) fn age(fetched_at: i64) -> String {
    match (now_unix() - fetched_at).max(0) / 86_400 {
        0 => "today".into(),
        1 => "yesterday".into(),
        n => format!("{n} days ago"),
    }
}

/// Suggest a refresh after two weeks (timetables change rarely).
pub(super) const STALE_DAYS: i64 = 14;

/// Saved friends plus a save helper; shared by the list, detail and add sheet.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct FriendsStore {
    pub friends: Signal<Vec<Friend>>,
    pub error: Signal<Option<String>>,
}

impl FriendsStore {
    /// Adds or replaces (same reg no) and saves.
    pub fn upsert(mut self, friend: Friend) {
        {
            let mut list = self.friends.write();
            match list.iter_mut().find(|f| f.reg_no == friend.reg_no) {
                Some(slot) => *slot = friend,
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
}

pub(super) fn use_friends_store() -> FriendsStore {
    use_hook(|| FriendsStore {
        friends: Signal::new(store::load()),
        error: Signal::new(None),
    })
}
