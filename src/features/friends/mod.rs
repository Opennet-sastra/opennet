//! Friends' timetables (docs/friends-timetable.md): each friend's timetable is
//! fetched by this phone from SASTRA's parent portal (reg no + DOB + on-device
//! captcha) and stored only on this phone. No opennet server involved.
//!
//! Shown as the "Friends" tab of the timetable screen (and the Friends route).

pub mod logic; // portal timetable -> app timetable, "now" status, free together
pub mod model; // stored friends
pub mod service; // parent-portal fetch
pub mod store; // friends file in the app data dir
pub mod ui;

pub use ui::FriendsTab;
