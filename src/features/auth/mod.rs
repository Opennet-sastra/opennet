//! Auth: sign in to the student portal through sastrakit, keep the one
//! app-wide sastrakit handle, redirect by session, sign out.
//!
//! - `logic`: pure rules (error → message, form validation, session redirect).
//! - `service`: opening the vault + sastrakit, the on-device captcha solver,
//!   sign-out, the remembered register number.
//! - `state`: the `AuthState` context (handle, signed-in flag, hard-failure flag).
//! - `ui`: Login, the hard-failure dialog, Settings' sign-out row, and the
//!   sync-status debug screen.
//!
//! Design: [docs/features/auth.md](../../../docs/features/auth.md).

pub mod accounts;
pub mod logic;
pub mod service;
pub mod state;
pub mod timing;
pub mod ui;

pub use state::{use_auth, use_auth_provider};
pub use ui::{Login, SyncStatus};
