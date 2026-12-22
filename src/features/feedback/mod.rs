//! More → Report a problem: a short form that reaches the opennet team.
//!
//! The report goes to Supabase (`submit_feedback`, no Google sign-in needed);
//! a GitHub Actions job turns new reports into GitHub issues
//! (`.github/workflows/feedback.yml`). The app never holds a GitHub token.
//!
//! - `logic`: the form's rules and what is attached (version, platform).
//! - `service`: the random install id and the RPC.
//! - `ui`: the screen.

pub mod logic;
pub mod service;
pub mod ui;

pub use ui::FeedbackScreen;
