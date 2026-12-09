//! Friends file (`friends.json`) in the app data dir. sastrakit's storage
//! holds one student, so the app keeps its friends itself.

use super::model::Friend;

const FILE: &str = "friends.json";

/// Saved friends, in the order they were added. Missing/corrupt file -> empty.
pub fn load() -> Vec<Friend> {
    crate::ui::theme::prefs::data_dir()
        .and_then(|d| std::fs::read_to_string(d.join(FILE)).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Writes all friends. Returns a message for the UI on failure.
pub fn save(friends: &[Friend]) -> Result<(), String> {
    let dir = crate::ui::theme::prefs::data_dir()
        .ok_or_else(|| "This device has no writable app folder.".to_string())?;
    let text = serde_json::to_string(friends).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(dir.join(FILE), text))
        .map_err(|e| format!("Couldn't save friends: {e}"))
}
