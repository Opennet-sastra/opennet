//! Account data types.

use serde::{Deserialize, Serialize};

/// A Supabase Auth session for the signed-in Google user. Stored sealed by
/// the OS vault (`service::save_session`); the tokens are never logged.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Unix seconds when `access_token` expires.
    pub expires_at: i64,
    pub user: GoogleUser,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("expires_at", &self.expires_at)
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

/// Who is signed in, from the Google account.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoogleUser {
    /// Supabase user id (`auth.users.id`).
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar_url: Option<String>,
}

/// The `public.profiles` row (created by a database trigger on first sign-in).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Profile {
    pub display_name: String,
    /// False = ghost mode.
    pub sharing: bool,
}
