//! Friends UI: the Friends screen (hub, My QR, scan, one person), and the
//! Timetable's Friends tab (who's free now, a friend's timetable).

mod add_sheet;
mod cloud_hub;
mod detail;
mod hub;
pub(crate) mod limit_card;
mod list;
mod my_qr;
pub(crate) mod off;
pub(crate) mod people;
mod person;
mod setup;

pub use hub::FriendsScreen;
pub use list::{FriendsTab, OPEN_FRIEND};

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

pub(super) use crate::features::friends::state::{use_friends as use_friends_store, FriendsStore};
