//! Portal login: captcha fetch + on-device OCR, sign in, sign out.
//!
//! - `state`: the login form's signals (`AuthState`), shared via context.
//! - `service`: the async actions (fetch captcha, log in, log out).
//! - `ui`: the login panel.
//!
//! Design and planned changes (silent background re-login, "Log out" dialog on
//! hard failure): [docs/features/auth.md](../../../docs/features/auth.md).

pub mod service;
pub mod state;
pub mod ui;

pub use state::{use_auth_provider, AuthState};
pub use ui::LoginPanel;
