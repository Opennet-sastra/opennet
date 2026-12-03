//! Account: the app's own identity, a Google account signed in through
//! Supabase Auth. Friends and shared zones belong to it. Separate from the
//! student-portal login (`features::auth`), which stays on the device.
//!
//! - `model`: the stored session, the signed-in user, their Supabase profile.
//! - `logic`: PKCE, the authorize URL, parsing the browser callback.
//! - `service`: the sign-in flow (system browser + loopback callback), token
//!   refresh, the vault-sealed session file, profile fetch, sign-out.
//! - `state`: the `AccountState` context.
//! - `ui`: the Welcome screen and Settings' Google account section.
//!
//! Design: [docs/features/account.md](../../../docs/features/account.md).

pub mod logic;
pub mod model;
pub mod service;
pub mod state;
pub mod ui;

pub use state::{use_account, use_account_provider};
pub use ui::Welcome;
