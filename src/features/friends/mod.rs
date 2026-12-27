//! Friends: one list for the whole app (docs/friends.md).
//!
//! A friend is added by scanning their QR (map + timetable, both ways), by
//! their reg no + date of birth (timetable only, no account needed), or by a
//! typed invite code (map only). Timetables are always read from SASTRA's
//! parent portal by this phone and stored only here (sealed); the server only
//! knows who is friends with whom, and carries sealed cards it cannot read.

pub mod card; // sealed reg no + DOB for a friend's one-time key
pub mod cloud; // friends on the MongoDB service (dev builds with a presence server)
pub mod flow; // make my QR, add from a QR, collect friends' cards
pub mod identity; // which portal account is me, and its DOB (plain)
pub mod limit; // the friend limit (5, or 10 for supporters; server + timetable-only friends)
pub mod logic; // portal timetable -> app timetable, "now" status, free together
pub mod me; // my QR keys and friends' cards waiting (sealed)
pub mod model; // stored friends
pub mod qr; // the friend QR payload
pub mod remote; // friends RPCs on Supabase
pub mod scan; // in-app QR scanner bridge
pub mod service; // parent-portal fetch
pub mod state; // the shared friends list (context)
pub mod store; // friends file in the app data dir (sealed)
pub mod support; // what the server says about my friend cap and supporter status
pub mod switch; // the "Friends and live map" switch, as the screens follow it
pub mod ui;

pub use state::use_friends_provider;
pub use ui::{FriendsScreen, FriendsTab};
