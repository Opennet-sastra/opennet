//! Settings I/O: device prefs in local storage, cache stats, logout.
//! Theme mode is persisted by `crate::ui::use_theme()`, not here.

use std::path::PathBuf;

use super::model::{PrefKey, Prefs};
use crate::features::auth::state::AuthState;
use crate::ui::theme::prefs::data_dir;

const PREFS_FILE: &str = "settings-prefs";
const ALL_KEYS: [PrefKey; 2] = [PrefKey::ClassReminders, PrefKey::ShowOnMap];

fn prefs_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(PREFS_FILE))
}

/// One `key=0|1` line per pref; unknown or malformed lines are ignored.
fn parse_prefs(text: &str) -> Prefs {
    let mut prefs = Prefs::default();
    for line in text.lines() {
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let Some(key) = ALL_KEYS.into_iter().find(|p| p.storage_key() == k.trim()) else {
            continue;
        };
        match v.trim() {
            "1" => prefs.set(key, true),
            "0" => prefs.set(key, false),
            _ => {}
        }
    }
    prefs
}

fn render_prefs(prefs: &Prefs) -> String {
    ALL_KEYS
        .into_iter()
        .map(|k| format!("{}={}\n", k.storage_key(), u8::from(prefs.get(k))))
        .collect()
}

/// Load device-level prefs; missing/corrupt storage yields defaults.
pub fn load_prefs() -> Prefs {
    prefs_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| parse_prefs(&t))
        .unwrap_or_default()
}

/// Persist device-level prefs. Not namespaced per user: logout keeps them.
pub fn save_prefs(prefs: &Prefs) -> Result<(), String> {
    let path = prefs_path().ok_or("No place to store settings on this device.")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Could not save settings: {e}"))?;
    }
    std::fs::write(path, render_prefs(prefs)).map_err(|e| format!("Could not save settings: {e}"))
}

/// Bytes used by cached portal/public data (shown in Data & storage).
/// sastrakit exposes no size query yet, so this reports unsupported.
pub async fn cache_size() -> Result<u64, String> {
    Err("Cache size is not available yet.".into())
}

/// Drop cached portal/public data but keep the session; next open refetches.
/// sastrakit has no such call yet.
pub async fn clear_cache() -> Result<(), String> {
    Err("Clearing the cache is not available yet.".into())
}

/// Wipes this account's credentials, session and cached data (sastrakit
/// requirement #5). Device prefs and theme stay.
pub async fn logout(auth: AuthState) -> Result<(), String> {
    auth.sign_out().await
}

/// App version string for About.
pub fn app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Human-readable size, e.g. "4.2 MB".
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    #[allow(clippy::cast_precision_loss)] // display only
    let mut v = bytes as f64 / 1024.0;
    let mut unit = 0;
    while v >= 1024.0 && unit < UNITS.len() - 1 {
        v /= 1024.0;
        unit += 1;
    }
    format!("{v:.1} {}", UNITS[unit])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(4 * 1024 * 1024), "4.0 MB");
    }

    #[test]
    fn prefs_round_trip_and_ignore_garbage() {
        let mut p = Prefs::default();
        p.set(PrefKey::ShowOnMap, true);
        p.set(PrefKey::ClassReminders, false);
        let back = parse_prefs(&render_prefs(&p));
        assert!(back.get(PrefKey::ShowOnMap));
        assert!(!back.get(PrefKey::ClassReminders));
        assert_eq!(
            parse_prefs("junk\nx=1\nshow_on_map=maybe"),
            Prefs::default()
        );
    }
}
