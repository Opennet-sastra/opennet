//! Google sign-in through Supabase Auth, the stored session and the profile.
//!
//! On Android, sign-in shows Google's own account sheet over the app
//! (Credential Manager via the `OpennetAndroid` `WebView` bridge in
//! `android/MainActivity.kt`) and trades the ID token for a session.
//! Elsewhere (desktop) it opens the system browser and catches the
//! redirect on a one-shot HTTP listener at `127.0.0.1:<random port>`
//! (RFC 8252 loopback redirect).

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sastrakit::storage::Sealed;
use sastrakit::{OsVault, Vault, VaultConfig};
use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

use super::logic::{self, Callback, CALLBACK_PATH};
use super::model::{Profile, Session};
use crate::core::reach::Reach;
use crate::core::supabase::{http, SupabaseConfig};
use crate::features::demo;
use crate::ui::theme::prefs::data_dir;

/// How long the loopback listener waits for the browser to come back.
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(300);
const SESSION_FILE: &str = "google-session.json";
const VAULT_SERVICE: &str = "opennet";
const VAULT_ACCOUNT: &str = "google";

pub fn config() -> Result<SupabaseConfig, String> {
    SupabaseConfig::from_build_env().ok_or_else(|| {
        "This build has no Supabase project (SUPABASE_URL / SUPABASE_ANON_KEY were not set \
         when it was compiled)."
            .to_owned()
    })
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

// ── Sign-in ──────────────────────────────────────────────────────────────────

/// Google's "Web" OAuth client (the one Supabase's Google provider uses),
/// compiled in from `.cargo/config.toml`. `None` disables the native sheet.
fn web_client_id() -> Option<&'static str> {
    option_env!("GOOGLE_WEB_CLIENT_ID")
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Asks the Android bridge (`android/MainActivity.kt`) for a Google ID token.
/// Off Android the bridge is missing and this answers `Unavailable` at once.
async fn native_id_token(client_id: &str, hashed_nonce: &str) -> logic::NativeReply {
    let args = serde_json::json!([client_id, hashed_nonce]).to_string();
    let mut eval = dioxus::prelude::document::eval(&format!(
        "const [cid, nonce] = {args};
         const bridge = window.OpennetAndroid;
         if (!bridge || !bridge.googleSignIn) {{
           dioxus.send(JSON.stringify({{ error: 'unavailable' }}));
         }} else {{
           const reply = await new Promise((resolve) => {{
             window.__opennetGoogle = resolve;
             try {{ bridge.googleSignIn(cid, nonce); }}
             catch (e) {{ resolve(JSON.stringify({{ error: String(e) }})); }}
           }});
           window.__opennetGoogle = null;
           dioxus.send(reply);
         }}"
    ));
    match tokio::time::timeout(SIGN_IN_TIMEOUT, eval.recv::<String>()).await {
        Ok(Ok(json)) => logic::parse_native_reply(&json),
        Ok(Err(e)) => logic::NativeReply::Failed(format!("{e:?}")),
        Err(_) => logic::NativeReply::Failed("Timed out waiting for Google.".into()),
    }
}

/// Trades a Google ID token for a Supabase session (`grant_type=id_token`).
async fn session_from_id_token(
    cfg: &SupabaseConfig,
    id_token: &str,
    raw_nonce: &str,
) -> Result<Session, String> {
    let response = http()
        .post(format!("{}/auth/v1/token?grant_type=id_token", cfg.url))
        .header("apikey", &cfg.anon_key)
        .json(&serde_json::json!({
            "provider": "google",
            "id_token": id_token,
            "nonce": raw_nonce,
        }))
        .reach()
        .await
        .map_err(|e| unreachable(&e))?;
    session_from(response).await.map_err(|e| e.message())
}

/// Google sign-in. On Android this first shows Google's own account sheet
/// over the app (Credential Manager through the `OpennetAndroid` bridge) and
/// reports its errors; only where there is no bridge (desktop) does it use
/// the browser flow.
pub async fn sign_in_with_google() -> Result<Session, String> {
    if demo::active() {
        let session = demo::session();
        save_session(&session);
        return Ok(session);
    }
    let cfg = config()?;
    if let Some(client_id) = web_client_id() {
        let mut random = [0u8; 32];
        getrandom::getrandom(&mut random).map_err(|e| format!("No secure random source: {e}"))?;
        let raw_nonce = logic::verifier_from(random);
        match native_id_token(client_id, &logic::hashed_nonce(&raw_nonce)).await {
            logic::NativeReply::IdToken(token) => {
                let session = session_from_id_token(&cfg, &token, &raw_nonce).await?;
                save_session(&session);
                return Ok(session);
            }
            logic::NativeReply::Cancelled => return Err("Sign-in cancelled.".to_owned()),
            // No bridge: desktop, so the browser is the sign-in.
            logic::NativeReply::Unavailable => {}
            // On the phone the sheet is the sign-in: say what went wrong
            // instead of quietly switching to the browser.
            logic::NativeReply::NoAccount => {
                return Err("No Google account found on this phone. Add one in Settings → Accounts, then try again.".to_owned());
            }
            logic::NativeReply::Failed(why) => {
                log::warn!("account: native Google sign-in failed: {why}");
                return Err(format!("Google sign-in failed: {why}"));
            }
        }
    }
    sign_in_with_browser(&cfg).await
}

/// Opens Google sign-in in the browser and waits (up to 5 minutes) for it to
/// come back, then exchanges the code for a session.
async fn sign_in_with_browser(cfg: &SupabaseConfig) -> Result<Session, String> {
    let mut random = [0u8; 32];
    getrandom::getrandom(&mut random).map_err(|e| format!("No secure random source: {e}"))?;
    let verifier = logic::verifier_from(random);

    let (port, reply) = listen_for_callback()?;
    let redirect_to = format!("http://127.0.0.1:{port}{CALLBACK_PATH}");
    let url = logic::authorize_url(&cfg.url, &redirect_to, &logic::challenge(&verifier));
    webbrowser::open(&url).map_err(|e| format!("Could not open the browser: {e}"))?;

    let code = match reply.await {
        Ok(Callback::Code(code)) => code,
        Ok(Callback::Error(message)) => return Err(message),
        Err(_) => return Err("Timed out waiting for Google. Try again.".to_owned()),
    };
    let response = http()
        .post(format!("{}/auth/v1/token?grant_type=pkce", cfg.url))
        .header("apikey", &cfg.anon_key)
        .json(&serde_json::json!({ "auth_code": code, "code_verifier": verifier }))
        .reach()
        .await
        .map_err(|e| unreachable(&e))?;
    let session = session_from(response).await.map_err(|e| e.message())?;
    save_session(&session);
    Ok(session)
}

/// Binds the loopback listener and serves it on a thread until the callback
/// arrives or the timeout passes. Returns the port and the reply channel.
fn listen_for_callback() -> Result<(u16, oneshot::Receiver<Callback>), String> {
    let fail = |e: std::io::Error| format!("Could not start the sign-in listener: {e}");
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(fail)?;
    listener.set_nonblocking(true).map_err(fail)?;
    let port = listener.local_addr().map_err(fail)?.port();
    let (tx, rx) = oneshot::channel();
    std::thread::spawn(move || {
        let deadline = Instant::now() + SIGN_IN_TIMEOUT;
        while Instant::now() < deadline && !tx.is_closed() {
            match listener.accept() {
                Ok((stream, _)) => {
                    if let Some(callback) = answer(stream) {
                        let _ = tx.send(callback);
                        return;
                    }
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(100));
                }
                Err(e) => {
                    log::warn!("account: loopback accept failed: {e}");
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
        }
    });
    Ok((port, rx))
}

/// Reads one request, answers it with a small page, and returns the callback
/// when it was one.
fn answer(mut stream: TcpStream) -> Option<Callback> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    // Read up to the end of the headers: a request can arrive in several
    // pieces, and closing with part of it unread makes the OS reset the
    // connection, so the browser would never get the page.
    let mut buf = [0u8; 8192];
    let mut n = 0;
    while n < buf.len() && !buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(read) => n += read,
            Err(_) if n > 0 => break,
            Err(_) => return None,
        }
    }
    let request = String::from_utf8_lossy(&buf[..n]);
    let target = request
        .lines()
        .next()?
        .split_whitespace()
        .nth(1)?
        .to_owned();
    let callback = logic::parse_callback(&target);
    let (status, title, body) = match &callback {
        Some(Callback::Code(_)) => (
            "200 OK",
            "Signed in",
            "You're signed in to opennet. You can close this tab and go back to the app."
                .to_owned(),
        ),
        Some(Callback::Error(m)) => ("200 OK", "Sign-in failed", logic::escape_html(m)),
        None => ("404 Not Found", "Not found", String::new()),
    };
    let html = format!(
        "<!doctype html><meta charset=utf-8><meta name=viewport content='width=device-width'>\
         <title>{title}</title><body style='font:16px system-ui;margin:3em auto;max-width:28em;\
         padding:0 1em'><h2>{title}</h2><p>{body}</p>"
    );
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{html}",
        html.len()
    );
    callback
}

// ── Token responses ──────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct TokenDto {
    access_token: String,
    refresh_token: String,
    expires_in: i64,
    expires_at: Option<i64>,
    user: UserDto,
}

#[derive(Deserialize)]
struct UserDto {
    id: String,
    email: Option<String>,
    #[serde(default)]
    user_metadata: serde_json::Value,
}

/// Why a token call failed. `Rejected` means Supabase said the refresh token
/// is dead (revoked, already used, user gone): the stored session must go.
/// Anything else, including other 4xx answers, is `Unreachable`: the session
/// is kept and the call tried again later (see `logic::session_gone`).
#[derive(Debug)]
pub enum TokenError {
    Rejected(String),
    Unreachable(String),
}

impl TokenError {
    pub fn message(&self) -> String {
        match self {
            Self::Rejected(m) | Self::Unreachable(m) => m.clone(),
        }
    }
}

async fn session_from(response: reqwest::Response) -> Result<Session, TokenError> {
    let status = response.status();
    if !status.is_success() {
        // A captive portal's HTML page reads as `Null`: not a verdict.
        let body: serde_json::Value = response.json().await.unwrap_or_default();
        let text = |k: &str| {
            body.get(k)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        };
        let message = text("error_description")
            .or_else(|| text("msg"))
            .or_else(|| text("message"))
            .or_else(|| text("error"))
            .unwrap_or_else(|| format!("Supabase answered {status}"));
        return Err(if logic::session_gone(status.as_u16(), &body) {
            TokenError::Rejected(message)
        } else {
            TokenError::Unreachable(message)
        });
    }
    let dto: TokenDto = response
        .json()
        .await
        .map_err(|e| TokenError::Unreachable(format!("Unexpected answer from Supabase: {e}")))?;
    Ok(Session {
        expires_at: dto.expires_at.unwrap_or_else(|| now() + dto.expires_in),
        user: logic::user_from(
            &dto.user.id,
            dto.user.email.as_deref(),
            &dto.user.user_metadata,
        ),
        access_token: dto.access_token,
        refresh_token: dto.refresh_token,
    })
}

/// What the person reads when no way to the server works; the cause is logged.
fn unreachable(e: &reqwest::Error) -> String {
    log::warn!("account: no connection: {e:?}");
    "Couldn't reach the sign-in server. Check your internet, or try another Wi-Fi or mobile data."
        .to_owned()
}

/// New tokens from the refresh token. Saves the result.
pub async fn refresh(session: &Session) -> Result<Session, TokenError> {
    let cfg = config().map_err(TokenError::Unreachable)?;
    let response = http()
        .post(format!(
            "{}/auth/v1/token?grant_type=refresh_token",
            cfg.url
        ))
        .header("apikey", &cfg.anon_key)
        .json(&serde_json::json!({ "refresh_token": session.refresh_token }))
        .reach()
        .await
        .map_err(|e| TokenError::Unreachable(unreachable(&e)))?;
    let fresh = session_from(response).await?;
    save_session(&fresh);
    Ok(fresh)
}

/// The newer of `session` and the stored copy (the other process may have
/// refreshed since `session` was read).
fn newest(session: &Session) -> Session {
    match load_session() {
        Some(stored)
            if stored.user.id == session.user.id && stored.expires_at > session.expires_at =>
        {
            stored
        }
        _ => session.clone(),
    }
}

/// The session, refreshed first when it is about to expire.
///
/// Supabase rotates the refresh token on every refresh and treats a second
/// use of an old one as theft, ending the session everywhere. The app and the
/// background job (a separate process per location fix) both refresh, so:
/// one refresh at a time (a lock in this process plus a lock file between
/// processes), the stored copy re-read before refreshing, and before giving
/// up on a rejected token (the other process may have just rotated it).
pub async fn fresh(session: &Session) -> Result<Session, TokenError> {
    static IN_PROCESS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let current = newest(session);
    if !logic::needs_refresh(current.expires_at, now()) {
        return Ok(current);
    }
    let _here = IN_PROCESS.lock().await;
    let _between = RefreshLock::acquire().await;
    // Someone may have refreshed while we waited for the locks.
    let current = newest(&current);
    if !logic::needs_refresh(current.expires_at, now()) {
        return Ok(current);
    }
    match refresh(&current).await {
        Err(TokenError::Rejected(why)) => match load_session() {
            // Rotated by the other process after we read it: use that copy.
            Some(stored)
                if stored.user.id == current.user.id
                    && stored.refresh_token != current.refresh_token =>
            {
                log::info!("account: refresh token was rotated elsewhere; using the stored one");
                if logic::needs_refresh(stored.expires_at, now()) {
                    refresh(&stored).await
                } else {
                    Ok(stored)
                }
            }
            _ => Err(TokenError::Rejected(why)),
        },
        other => other,
    }
}

/// Lock file next to the session, held while one process refreshes. Taken by
/// creating the file (atomic); a lock older than `STALE` is from a process
/// that died mid-refresh and is taken over. Waiting gives up after `WAIT`
/// and refreshes anyway (better than not at all).
struct RefreshLock(Option<PathBuf>);

impl RefreshLock {
    const STALE: Duration = Duration::from_secs(30);
    const WAIT: Duration = Duration::from_secs(20);

    async fn acquire() -> Self {
        let Some(path) = data_dir().map(|d| d.join("google-session.lock")) else {
            return Self(None);
        };
        let deadline = Instant::now() + Self::WAIT;
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Self(Some(path)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                    let stale = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_none_or(|age| age > Self::STALE);
                    if stale {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    if Instant::now() > deadline {
                        log::warn!("account: refresh lock still held; refreshing anyway");
                        return Self(None);
                    }
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                Err(e) => {
                    log::warn!("account: no refresh lock ({e}); refreshing anyway");
                    return Self(None);
                }
            }
        }
    }
}

impl Drop for RefreshLock {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = std::fs::remove_file(path);
        }
    }
}

/// The caller's own `profiles` row, read through RLS with their token. Proves
/// the database trigger and policies work end to end.
pub async fn fetch_profile(session: &Session) -> Result<Option<Profile>, String> {
    if demo::active() {
        return Ok(Some(Profile {
            display_name: session.user.name.clone(),
            sharing: demo::server::sharing(),
        }));
    }
    let cfg = config()?;
    let response = http()
        .get(format!("{}/rest/v1/profiles", cfg.url))
        .query(&[
            ("select", "display_name,sharing"),
            ("id", &format!("eq.{}", session.user.id)),
        ])
        .header("apikey", &cfg.anon_key)
        .bearer_auth(&session.access_token)
        .reach()
        .await
        .map_err(|e| unreachable(&e))?;
    if !response.status().is_success() {
        return Err(format!("Supabase answered {}", response.status()));
    }
    let rows: Vec<Profile> = response
        .json()
        .await
        .map_err(|e| format!("Unexpected answer from Supabase: {e}"))?;
    Ok(rows.into_iter().next())
}

/// Revokes the session on the server (best effort) and forgets it here.
pub async fn sign_out(session: &Session) {
    if demo::active() {
        clear_session();
        return;
    }
    if let Ok(cfg) = config() {
        let result = http()
            .post(format!("{}/auth/v1/logout", cfg.url))
            .header("apikey", &cfg.anon_key)
            .bearer_auth(&session.access_token)
            .reach()
            .await;
        if let Err(e) = result {
            log::warn!("account: server sign-out failed: {e}");
        }
    }
    clear_session();
}

/// Deletes the Supabase account: the Google user, profile, friendships,
/// invites and the reports sent while signed in (`delete_my_account()`).
/// The stored session is left for the caller to clear.
pub async fn delete_account(session: &Session) -> Result<(), String> {
    if demo::active() {
        return Ok(());
    }
    let cfg = config()?;
    let response = http()
        .post(format!("{}/rest/v1/rpc/delete_my_account", cfg.url))
        .header("apikey", &cfg.anon_key)
        .bearer_auth(&session.access_token)
        .json(&serde_json::json!({}))
        .timeout(Duration::from_secs(20))
        .reach()
        .await
        .map_err(|e| {
            log::warn!("account: delete failed: {e}");
            "Couldn't reach the server. Check your internet and try again.".to_owned()
        })?;
    let status = response.status();
    if status.is_success() {
        Ok(())
    } else {
        log::warn!("account: delete answered {status}");
        Err("Couldn't finish deleting your account. Try again in a few minutes.".to_owned())
    }
}

// ── Stored session (sealed by the OS vault) ─────────────────────────────────

#[derive(Serialize, Deserialize)]
struct SealedFile {
    key_alias: String,
    nonce: String,
    ciphertext: String,
}

fn session_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(SESSION_FILE))
}

fn vault() -> Option<Arc<dyn Vault>> {
    if demo::active() {
        return Some(Arc::new(demo::PlainVault));
    }
    os_vault().map(|v| v as Arc<dyn Vault>)
}

fn os_vault() -> Option<Arc<OsVault>> {
    static VAULT: std::sync::OnceLock<Option<Arc<OsVault>>> = std::sync::OnceLock::new();
    VAULT
        .get_or_init(|| {
            let dir = data_dir()?.join("google-vault");
            OsVault::open(VaultConfig {
                service: VAULT_SERVICE.into(),
                account: VAULT_ACCOUNT.into(),
                data_dir: dir,
            })
            .map_err(|e| log::warn!("account: could not open the vault: {e}"))
            .ok()
            .map(Arc::new)
        })
        .clone()
}

/// Reads a file written by [`write_sealed`]. `None` if missing or unreadable.
pub(crate) fn read_sealed(path: &Path) -> Option<Vec<u8>> {
    let text = std::fs::read_to_string(path).ok()?;
    let file: SealedFile = serde_json::from_str(&text).ok()?;
    let sealed = Sealed {
        ciphertext: STANDARD.decode(file.ciphertext).ok()?,
        nonce: STANDARD.decode(file.nonce).ok()?,
        key_alias: file.key_alias,
    };
    vault()?
        .decrypt(&sealed)
        .map_err(|e| log::warn!("vault: {} unreadable: {e}", path.display()))
        .ok()
}

/// Encrypts `plain` with the OS vault (Android Keystore, desktop keyring)
/// and writes it to `path`. Also used for the friends file and friend keys.
pub(crate) fn write_sealed(path: &Path, plain: &[u8]) -> Result<(), String> {
    let vault = vault().ok_or("The secure store is not available on this device.")?;
    let sealed = vault.encrypt(plain).map_err(|e| e.to_string())?;
    let file = SealedFile {
        key_alias: sealed.key_alias,
        nonce: STANDARD.encode(sealed.nonce),
        ciphertext: STANDARD.encode(sealed.ciphertext),
    };
    let text = serde_json::to_string(&file).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, text).map_err(|e| e.to_string())
}

/// The stored session, if any. Unreadable files are treated as signed out.
pub fn load_session() -> Option<Session> {
    let plain = read_sealed(&session_path()?)?;
    serde_json::from_slice(&plain).ok()
}

/// Seals and writes the session. Errors are only logged (the user just signs
/// in again next launch).
pub fn save_session(session: &Session) {
    let Some(path) = session_path() else {
        return;
    };
    let result = serde_json::to_vec(session)
        .map_err(|e| e.to_string())
        .and_then(|plain| write_sealed(&path, &plain));
    if let Err(e) = result {
        log::warn!("account: could not store the session: {e}");
    }
}

pub fn clear_session() {
    if let Some(path) = session_path() {
        if let Err(e) = std::fs::remove_file(path) {
            if e.kind() != ErrorKind::NotFound {
                log::warn!("account: could not delete the session: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(port: u16, target: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let request = format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
        s.write_all(request.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn loopback_ignores_strays_then_hands_over_the_code() {
        let (port, rx) = listen_for_callback().unwrap();
        assert!(get(port, "/favicon.ico").starts_with("HTTP/1.1 404"));
        let page = get(port, "/auth-callback?code=abc123");
        assert!(page.starts_with("HTTP/1.1 200") && page.contains("signed in"));
        assert_eq!(rx.blocking_recv().unwrap(), Callback::Code("abc123".into()));
    }

    #[test]
    fn loopback_waits_for_a_request_sent_in_pieces() {
        let (port, rx) = listen_for_callback().unwrap();
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(b"GET /auth-callback?code=").unwrap();
        s.flush().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(50));
        s.write_all(b"xyz HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        assert!(out.starts_with("HTTP/1.1 200"));
        assert_eq!(rx.blocking_recv().unwrap(), Callback::Code("xyz".into()));
    }

    #[test]
    fn loopback_reports_errors_escaped() {
        let (port, rx) = listen_for_callback().unwrap();
        let page = get(port, "/auth-callback?error_description=%3Cb%3Eno%3C%2Fb%3E");
        assert!(page.contains("&lt;b&gt;no"));
        assert_eq!(
            rx.blocking_recv().unwrap(),
            Callback::Error("<b>no</b>".into())
        );
    }
}
