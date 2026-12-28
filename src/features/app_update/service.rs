//! Update prefs on disk (`<data dir>/update.json`) and the GitHub check.

use serde::{Deserialize, Serialize};

use super::logic::{pick_release, Installer, ReleaseDto, UpdateInfo};
use super::releases_api;

/// Persisted update settings and the last check's result.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePrefs {
    /// Unix seconds of the last successful check.
    #[serde(default)]
    pub last_check: Option<i64>,
    /// Newest release seen by the last check.
    #[serde(default)]
    pub latest: Option<UpdateInfo>,
    /// Version whose banner the user closed ("Later").
    #[serde(default)]
    pub dismissed: Option<String>,
}

fn path() -> Option<std::path::PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join("update.json"))
}

/// Saved prefs, or the defaults when missing or unreadable.
pub fn load() -> UpdatePrefs {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save(prefs: &UpdatePrefs) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    match serde_json::to_vec(prefs) {
        Ok(bytes) => {
            if let Err(e) = std::fs::write(path, bytes) {
                log::warn!("update: cannot save prefs: {e}");
            }
        }
        Err(e) => log::warn!("update: cannot encode prefs: {e}"),
    }
}

pub fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Asks GitHub for the update repo's recent releases (`core::channel`) and
/// returns the newest one (whether or not it is newer than this build).
pub async fn fetch_latest() -> Result<Option<UpdateInfo>, String> {
    if crate::core::demo::active() {
        return Err("The demo doesn't check for updates.".into());
    }
    let api = releases_api().ok_or("This dev build doesn't check for updates.")?;
    let response = reqwest::Client::new()
        .get(api)
        .header(reqwest::header::USER_AGENT, "opennet-app")
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await
        .map_err(|e| format!("Couldn't reach GitHub ({e})."))?;
    if !response.status().is_success() {
        return Err(format!("GitHub answered {}.", response.status()));
    }
    let releases: Vec<ReleaseDto> = response
        .json()
        .await
        .map_err(|e| format!("Couldn't read the release list ({e})."))?;
    Ok(pick_release(&releases, Installer::HERE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_prefs_with_enabled_false_still_load_and_are_ignored() {
        let json = r#"{"enabled": false, "last_check": 42, "dismissed": "1.0.0"}"#;
        let prefs: UpdatePrefs = serde_json::from_str(json).expect("old prefs file loads");
        assert_eq!(prefs.last_check, Some(42));
        assert_eq!(prefs.dismissed.as_deref(), Some("1.0.0"));
        // Nothing turns checking off: a stale last check is still due.
        assert!(super::super::logic::check_due(
            prefs.last_check,
            42 + 10 * 24 * 3600
        ));
        // Saving drops the old field.
        assert!(!serde_json::to_string(&prefs).unwrap().contains("enabled"));
    }
}
