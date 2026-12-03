//! Several portal accounts on one device. Each account lives in its own slot:
//! a separate sastrakit store and vault key, so switching never mixes data.
//!
//! The slot list and the active slot are kept in `accounts.json` under the
//! app data dir (register numbers and names only — never secrets). The slot
//! that existed before multi-account support keeps its old paths as
//! [`LEGACY_SLOT`].

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::ui::theme::prefs::data_dir;

/// Id of the pre-multi-account slot (data at `vault/` and `sastrakit/`).
pub const LEGACY_SLOT: &str = "default";
const REGISTRY_FILE: &str = "accounts.json";

/// One signed-in (or being signed-in) account.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountEntry {
    /// Slot id: names the data folder and the vault key.
    pub id: String,
    pub reg_no: String,
    /// Display name from the portal profile, once synced.
    #[serde(default)]
    pub name: Option<String>,
}

impl AccountEntry {
    /// "Name" or the register number when the name is not known yet.
    pub fn label(&self) -> String {
        self.name.clone().unwrap_or_else(|| self.reg_no.clone())
    }

    /// Letter for the avatar.
    pub fn initial(&self) -> String {
        self.label()
            .chars()
            .find(|c| c.is_alphanumeric())
            .map_or_else(|| "?".into(), |c| c.to_uppercase().to_string())
    }
}

/// Persisted registry.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    /// Slot opened at launch.
    pub active: String,
    pub accounts: Vec<AccountEntry>,
    /// While adding an account: the slot to go back to (kept on disk so a
    /// restart mid-way can still reach it).
    #[serde(default)]
    pub return_to: Option<String>,
}

impl Registry {
    /// Records `reg_no` (and `name`, if known) for slot `id`; keeps order.
    pub fn upsert(&mut self, id: &str, reg_no: &str, name: Option<String>) {
        if let Some(entry) = self.accounts.iter_mut().find(|a| a.id == id) {
            reg_no.clone_into(&mut entry.reg_no);
            if name.is_some() {
                entry.name = name;
            }
        } else {
            self.accounts.push(AccountEntry {
                id: id.to_owned(),
                reg_no: reg_no.to_owned(),
                name,
            });
        }
    }

    /// Drops slot `id` from the list.
    pub fn remove(&mut self, id: &str) {
        self.accounts.retain(|a| a.id != id);
    }

    /// Another slot already signed in with this register number.
    pub fn slot_with_reg(&self, reg_no: &str, except: &str) -> Option<&AccountEntry> {
        let reg_no = reg_no.trim();
        self.accounts
            .iter()
            .find(|a| a.id != except && a.reg_no.eq_ignore_ascii_case(reg_no))
    }

    pub fn get(&self, id: &str) -> Option<&AccountEntry> {
        self.accounts.iter().find(|a| a.id == id)
    }
}

/// Where a slot keeps its vault and sastrakit store.
pub fn slot_dirs(base: &Path, id: &str) -> (PathBuf, PathBuf) {
    if id == LEGACY_SLOT {
        (base.join("vault"), base.join("sastrakit"))
    } else {
        let root = base.join("accounts").join(id);
        (root.join("vault"), root.join("sastrakit"))
    }
}

/// Folder to delete when a slot is removed (`None` for the legacy slot, whose
/// folders sit directly in the data dir and are cleared by sastrakit instead).
pub fn slot_root(base: &Path, id: &str) -> Option<PathBuf> {
    (id != LEGACY_SLOT).then(|| base.join("accounts").join(id))
}

/// A fresh, unused slot id.
pub fn new_slot_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    format!("a{nanos:x}")
}

fn registry_path() -> Option<PathBuf> {
    data_dir().map(|d| d.join(REGISTRY_FILE))
}

/// Loads the registry; a missing or unreadable file means the legacy slot.
pub fn load() -> Registry {
    let parsed = registry_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| serde_json::from_str::<Registry>(&text).ok());
    match parsed {
        Some(reg) if !reg.active.is_empty() => reg,
        _ => Registry {
            active: LEGACY_SLOT.into(),
            accounts: Vec::new(),
            return_to: None,
        },
    }
}

/// Saves the registry. Errors are only logged.
pub fn save(registry: &Registry) {
    let Some(path) = registry_path() else { return };
    let result = serde_json::to_string_pretty(registry)
        .map_err(std::io::Error::other)
        .and_then(|text| {
            path.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(&path, text))
        });
    if let Err(e) = result {
        log::warn!("auth: could not save the account list: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_adds_then_updates() {
        let mut r = Registry::default();
        r.upsert("a1", "126001", None);
        r.upsert("a1", "126001", Some("Asha".into()));
        r.upsert("a1", "126001", None);
        assert_eq!(r.accounts.len(), 1);
        assert_eq!(r.accounts[0].name.as_deref(), Some("Asha"));
    }

    #[test]
    fn finds_duplicate_reg_in_other_slot() {
        let mut r = Registry::default();
        r.upsert("a1", "126001", None);
        assert!(r.slot_with_reg(" 126001 ", "a2").is_some());
        assert!(r.slot_with_reg("126001", "a1").is_none());
        r.remove("a1");
        assert_eq!(r.accounts, Vec::new());
    }

    #[test]
    fn legacy_slot_keeps_old_paths() {
        let base = Path::new("/d");
        assert_eq!(
            slot_dirs(base, LEGACY_SLOT).1,
            PathBuf::from("/d/sastrakit")
        );
        assert_eq!(
            slot_dirs(base, "a1").1,
            PathBuf::from("/d/accounts/a1/sastrakit")
        );
        assert!(slot_root(base, LEGACY_SLOT).is_none());
    }

    #[test]
    fn initial_and_label() {
        let e = AccountEntry {
            id: "a".into(),
            reg_no: "126001".into(),
            name: Some("asha r".into()),
        };
        assert_eq!(e.initial(), "A");
        assert_eq!(e.label(), "asha r");
    }
}
