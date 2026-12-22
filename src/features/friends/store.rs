//! Friends on this phone, sealed with the OS vault (`friends.sealed`): it
//! holds friends' dates of birth, the parent portal's password. The plain
//! `friends.json` of older versions is moved in once and deleted.
//! sastrakit's storage holds one student, so the app keeps its friends itself.

use std::path::PathBuf;

use super::model::Friend;
use crate::features::account::service::{read_sealed, write_sealed};

const FILE: &str = "friends.sealed";
const OLD_FILE: &str = "friends.json";

fn path(name: &str) -> Option<PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join(name))
}

/// Saved friends, in the order they were added. Missing/corrupt -> empty.
pub fn load() -> Vec<Friend> {
    if let Some(plain) = path(FILE).and_then(|p| read_sealed(&p)) {
        return serde_json::from_slice(&plain).unwrap_or_default();
    }
    // Older versions: plain JSON. Seal it, then remove the plain copy.
    let Some(old) = path(OLD_FILE) else {
        return Vec::new();
    };
    let Ok(text) = std::fs::read_to_string(&old) else {
        return Vec::new();
    };
    let friends: Vec<Friend> = serde_json::from_str(&text).unwrap_or_default();
    if save(&friends).is_ok() {
        if let Err(e) = std::fs::remove_file(&old) {
            log::warn!("friends: could not remove the old file: {e}");
        }
    }
    friends
}

/// Writes all friends. Returns a message for the UI on failure.
pub fn save(friends: &[Friend]) -> Result<(), String> {
    let path = path(FILE).ok_or_else(|| "This device has no writable app folder.".to_string())?;
    let plain = serde_json::to_vec(friends).map_err(|e| e.to_string())?;
    write_sealed(&path, &plain).map_err(|e| format!("Couldn't save friends: {e}"))
}
