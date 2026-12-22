//! Pure parts of Google sign-in through Supabase Auth with PKCE.
//!
//! Flow: the app opens `<project>/auth/v1/authorize?provider=google&…` in the
//! system browser with a `code_challenge`; after Google, Supabase redirects the
//! browser to `redirect_to?code=…` (a loopback address the app listens on); the
//! app exchanges the code plus its secret `code_verifier` for a session.

use std::collections::HashMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};
use url::Url;

use super::model::GoogleUser;

/// Path the browser is sent back to (allow-listed in Supabase as
/// `http://127.0.0.1:*/auth-callback`).
pub const CALLBACK_PATH: &str = "/auth-callback";

/// Refresh the access token when it has less than this many seconds left.
pub const REFRESH_MARGIN_S: i64 = 120;

/// PKCE code verifier: 32 random bytes, base64url (43 characters).
pub fn verifier_from(random: [u8; 32]) -> String {
    URL_SAFE_NO_PAD.encode(random)
}

/// PKCE S256 challenge for a verifier.
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Nonce for Google's native sign-in sheet: Google gets the SHA-256 (hex)
/// of `raw`, Supabase gets `raw` and checks the token's nonce matches.
pub fn hashed_nonce(raw: &str) -> String {
    use std::fmt::Write as _;
    Sha256::digest(raw.as_bytes())
        .iter()
        .fold(String::with_capacity(64), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// What Android's sign-in sheet answered (`window.__opennetGoogle` JSON).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeReply {
    IdToken(String),
    /// The user closed the sheet.
    Cancelled,
    /// No Google account on the phone.
    NoAccount,
    /// Not an Android build with the bridge (desktop, older app shell).
    Unavailable,
    /// Anything else (e.g. the Android OAuth client is not set up).
    Failed(String),
}

/// Parses the bridge's JSON reply.
pub fn parse_native_reply(json: &str) -> NativeReply {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return NativeReply::Failed("Unreadable answer from the sign-in sheet.".into());
    };
    if let Some(token) = value["idToken"].as_str().filter(|t| !t.is_empty()) {
        return NativeReply::IdToken(token.to_owned());
    }
    match value["error"].as_str() {
        Some("cancelled") => NativeReply::Cancelled,
        Some("no_account") => NativeReply::NoAccount,
        Some("unavailable") => NativeReply::Unavailable,
        Some(other) => NativeReply::Failed(other.to_owned()),
        None => NativeReply::Failed("Empty answer from the sign-in sheet.".into()),
    }
}

/// The Supabase authorize URL that starts Google sign-in.
pub fn authorize_url(project_url: &str, redirect_to: &str, challenge: &str) -> String {
    let mut url = Url::parse(&format!("{project_url}/auth/v1/authorize"))
        .expect("SUPABASE_URL is a valid URL");
    url.query_pairs_mut()
        .append_pair("provider", "google")
        .append_pair("redirect_to", redirect_to)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "s256");
    url.into()
}

/// What came back to the loopback server.
#[derive(Debug, PartialEq, Eq)]
pub enum Callback {
    Code(String),
    Error(String),
}

/// Parses an HTTP request target (`/auth-callback?code=…`). `None` when it is
/// not the callback (a favicon request, a stray probe).
pub fn parse_callback(target: &str) -> Option<Callback> {
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != CALLBACK_PATH {
        return None;
    }
    let query: HashMap<_, _> = url.query_pairs().collect();
    if let Some(code) = query.get("code").filter(|c| !c.is_empty()) {
        return Some(Callback::Code(code.to_string()));
    }
    let message = query
        .get("error_description")
        .or_else(|| query.get("error"))
        .map_or_else(|| "Sign-in was cancelled.".to_owned(), ToString::to_string);
    Some(Callback::Error(message))
}

/// Supabase Auth `error_code`s that mean the session itself is gone: the
/// refresh token was revoked, already used, or the user no longer exists.
const SESSION_GONE: &[&str] = &[
    "refresh_token_not_found",
    "refresh_token_already_used",
    "session_not_found",
    "session_expired",
    "user_not_found",
    "user_banned",
];

/// True only when a failed token call proves the session is over, so the app
/// may sign the user out. Everything else (rate limits, server errors, a
/// campus Wi-Fi login page answering 4xx in HTML, an unreadable body) is
/// temporary: keep the session and try again later.
pub fn session_gone(status: u16, body: &serde_json::Value) -> bool {
    if !matches!(status, 400 | 401 | 403) {
        return false;
    }
    let text = |k: &str| body.get(k).and_then(serde_json::Value::as_str);
    if text("error_code").is_some_and(|c| SESSION_GONE.contains(&c)) {
        return true;
    }
    // Older Supabase Auth: `{"error":"invalid_grant","error_description":
    // "Invalid Refresh Token: Already Used"}`.
    text("error") == Some("invalid_grant")
        && text("error_description")
            .or_else(|| text("msg"))
            .is_some_and(|d| d.contains("Refresh Token"))
}

/// True when the access token expires within `REFRESH_MARGIN_S`.
pub fn needs_refresh(expires_at: i64, now: i64) -> bool {
    expires_at - now < REFRESH_MARGIN_S
}

/// The user as Supabase reports it: id, email and Google's `user_metadata`
/// (`full_name` / `name`, `avatar_url` / `picture`).
pub fn user_from(id: &str, email: Option<&str>, meta: &serde_json::Value) -> GoogleUser {
    let text = |k: &str| {
        meta.get(k)
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
    };
    let email = email.unwrap_or_default().to_owned();
    let name = text("full_name")
        .or_else(|| text("name"))
        .unwrap_or_else(|| email.split('@').next().unwrap_or_default().to_owned());
    let avatar_url = text("avatar_url")
        .or_else(|| text("picture"))
        .filter(|u| u.starts_with("https://"));
    GoogleUser {
        id: id.to_owned(),
        email,
        name,
        avatar_url,
    }
}

/// Minimal HTML escaping for the page shown in the browser.
pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {

    #[test]
    fn only_a_dead_refresh_token_means_signed_out() {
        use serde_json::json;
        assert!(session_gone(
            400,
            &json!({"code": 400, "error_code": "refresh_token_not_found", "msg": "Invalid Refresh Token: Refresh Token Not Found"})
        ));
        assert!(session_gone(
            400,
            &json!({"error_code": "refresh_token_already_used"})
        ));
        assert!(session_gone(
            403,
            &json!({"error_code": "session_not_found"})
        ));
        assert!(session_gone(
            400,
            &json!({"error": "invalid_grant", "error_description": "Invalid Refresh Token: Already Used"})
        ));
        // Temporary trouble keeps the session.
        assert!(!session_gone(
            429,
            &json!({"error_code": "over_request_rate_limit"})
        ));
        assert!(!session_gone(
            500,
            &json!({"error_code": "unexpected_failure"})
        ));
        assert!(!session_gone(
            400,
            &json!({"error_code": "validation_failed"})
        ));
        // A captive portal's HTML page: no JSON at all.
        assert!(!session_gone(403, &serde_json::Value::Null));
        assert!(!session_gone(
            404,
            &json!({"error_code": "refresh_token_not_found"})
        ));
    }

    use super::*;

    #[test]
    fn native_nonce_is_sha256_hex() {
        assert_eq!(
            hashed_nonce("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn native_replies() {
        assert_eq!(
            parse_native_reply(r#"{"idToken":"t"}"#),
            NativeReply::IdToken("t".into())
        );
        assert_eq!(
            parse_native_reply(r#"{"error":"cancelled"}"#),
            NativeReply::Cancelled
        );
        assert_eq!(
            parse_native_reply(r#"{"error":"no_account"}"#),
            NativeReply::NoAccount
        );
        assert_eq!(
            parse_native_reply(r#"{"error":"unavailable"}"#),
            NativeReply::Unavailable
        );
        assert_eq!(
            parse_native_reply(r#"{"error":"[28444] Developer console is not set up correctly."}"#),
            NativeReply::Failed("[28444] Developer console is not set up correctly.".into())
        );
        assert!(matches!(parse_native_reply("nope"), NativeReply::Failed(_)));
    }

    #[test]
    fn pkce_matches_rfc7636_example() {
        // RFC 7636 appendix B.
        let v = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(challenge(v), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        assert_eq!(verifier_from([7; 32]).len(), 43);
    }

    #[test]
    fn authorize_url_carries_redirect_and_challenge() {
        let u = authorize_url(
            "https://x.supabase.co",
            "http://127.0.0.1:5000/auth-callback",
            "abc",
        );
        assert!(u.starts_with("https://x.supabase.co/auth/v1/authorize?provider=google&"));
        assert!(u.contains("redirect_to=http%3A%2F%2F127.0.0.1%3A5000%2Fauth-callback"));
        assert!(u.contains("code_challenge=abc&code_challenge_method=s256"));
    }

    #[test]
    fn callback_code_error_and_strays() {
        assert_eq!(
            parse_callback("/auth-callback?code=a1-b2"),
            Some(Callback::Code("a1-b2".into()))
        );
        assert_eq!(
            parse_callback("/auth-callback?error=access_denied&error_description=User+said+no"),
            Some(Callback::Error("User said no".into()))
        );
        assert_eq!(
            parse_callback("/auth-callback"),
            Some(Callback::Error("Sign-in was cancelled.".into()))
        );
        assert_eq!(parse_callback("/favicon.ico"), None);
    }

    #[test]
    fn user_from_google_metadata() {
        let meta = serde_json::json!({"full_name": "Arun Kumar", "picture": "https://lh3/a"});
        let u = user_from("id1", Some("arun@gmail.com"), &meta);
        assert_eq!(u.name, "Arun Kumar");
        assert_eq!(u.avatar_url.as_deref(), Some("https://lh3/a"));
        let u = user_from("id2", Some("divya.s@gmail.com"), &serde_json::json!({}));
        assert_eq!(u.name, "divya.s");
        assert_eq!(u.avatar_url, None);
    }

    #[test]
    fn refresh_window() {
        assert!(needs_refresh(1000, 950));
        assert!(!needs_refresh(1000, 800));
    }
}
