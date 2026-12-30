//! Sends a report: `POST /rest/v1/rpc/submit_feedback`. Signed in with
//! Google, the report goes with the user's token (counted per account);
//! otherwise with the anon key.

use super::logic::{hex_id, is_hex_id, platform, Report};
use crate::core::reach::Reach;
use crate::core::supabase::{http, SupabaseConfig};
use crate::features::account::state::AccountState;
use crate::features::campus_map::presence::{self, PresenceError};

const INSTALL_ID_FILE: &str = "install-id";

/// A random id for this install, made once. Only used to limit how many
/// reports one phone can send a day.
fn install_id() -> Result<String, String> {
    let path = crate::ui::theme::prefs::data_dir()
        .ok_or("This device has no writable app folder.")?
        .join(INSTALL_ID_FILE);
    if let Ok(text) = std::fs::read_to_string(&path) {
        let id = text.trim();
        if is_hex_id(id) {
            return Ok(id.to_owned());
        }
    }
    let mut bytes = [0u8; 16];
    getrandom::getrandom(&mut bytes).map_err(|e| format!("No secure random source: {e}"))?;
    let id = hex_id(bytes);
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    std::fs::write(&path, &id).map_err(|e| format!("Couldn't save: {e}"))?;
    Ok(id)
}

/// Words for a failed send.
pub fn message(e: &PresenceError) -> String {
    match e {
        PresenceError::Refused { hint, .. } if hint == "feedback_rate_limited" => {
            "You've sent 5 reports today. Please try again tomorrow.".to_owned()
        }
        PresenceError::Refused { hint, .. } if hint == "feedback_busy" => {
            "We've had a lot of reports today. Please try again tomorrow.".to_owned()
        }
        PresenceError::Server(m) if m.contains("submit_feedback") => {
            "Reports aren't switched on yet. Please try again after the next update.".to_owned()
        }
        other => other.message(),
    }
}

pub async fn submit(account: AccountState, report: &Report) -> Result<(), PresenceError> {
    if crate::features::demo::active() {
        return Err(crate::features::demo::server::refused(
            "The demo doesn't send reports.",
        ));
    }
    let install = install_id().map_err(PresenceError::Server)?;
    let args = serde_json::json!({
        "p_kind": report.kind.key(),
        "p_title": report.title,
        "p_body": report.body,
        "p_contact": report.contact,
        "p_app_version": env!("CARGO_PKG_VERSION"),
        "p_platform": platform(),
        "p_install_id": install,
    });
    if account.signed_in() {
        match presence::rpc(account, "submit_feedback", args.clone()).await {
            // An expired Google session shouldn't stop a report.
            Err(PresenceError::SignedOut) => {}
            other => return other.map(drop),
        }
    }
    let cfg = SupabaseConfig::from_build_env().ok_or(PresenceError::NotConfigured)?;
    let response = http()
        .post(format!("{}/rest/v1/rpc/submit_feedback", cfg.url))
        .header("apikey", &cfg.anon_key)
        .bearer_auth(&cfg.anon_key)
        .json(&args)
        .reach()
        .await
        .map_err(|e| PresenceError::Network(e.to_string()))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| PresenceError::Network(e.to_string()))?;
    if status.is_success() {
        Ok(())
    } else {
        Err(presence::error_from(status, &body))
    }
}
