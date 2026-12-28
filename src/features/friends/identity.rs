//! Who I am in Friends: one of the signed-in portal accounts, and its date of
//! birth. Its register number and DOB go in my QR (so friends can read my
//! timetable from the parent portal) and in the card I send to friends I scan.
//!
//! - With one portal account, that account is used. With several, the user
//!   picks one (and can change it later).
//! - The DOB is the one given in Student details (or on the Friends screen),
//!   accepted by the parent portal before it is used. sastrakit keeps its own
//!   copy write-only, so this plain copy (`friends-identity.json`) is what
//!   Friends reads. Signing an account out deletes its entry.

use chrono::NaiveDate;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::features::auth::accounts::AccountEntry;

const FILE: &str = "friends-identity.json";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    /// Register number of the account chosen for Friends (`None`: not chosen;
    /// fine while there is only one account).
    #[serde(default)]
    pub default_reg: Option<String>,
    #[serde(default)]
    pub dobs: Vec<PortalDob>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortalDob {
    pub reg_no: String,
    /// `YYYY-MM-DD`.
    pub dob: String,
    /// The parent portal accepted it.
    #[serde(default)]
    pub checked: bool,
}

/// Me, ready for a QR or a scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeInFriends {
    pub reg_no: String,
    /// Portal name (may be empty before the first sync).
    pub name: String,
    pub dob: NaiveDate,
}

/// What is still needed before a QR or a scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Missing {
    /// No portal account signed in.
    NoAccount,
    /// Several accounts and none chosen.
    Choose,
    /// The chosen account has no DOB here yet.
    Dob { reg_no: String },
    /// A DOB the parent portal hasn't accepted yet.
    Check { reg_no: String, dob: NaiveDate },
}

fn same(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}

impl Identity {
    /// The account used for Friends: the chosen one if it is still signed
    /// in, else the only one. `None` = nothing signed in, or a choice is due.
    pub fn account<'a>(&self, accounts: &'a [AccountEntry]) -> Option<&'a AccountEntry> {
        let usable: Vec<&AccountEntry> = accounts.iter().filter(|a| !a.reg_no.is_empty()).collect();
        if let Some(reg) = &self.default_reg {
            if let Some(a) = usable.iter().copied().find(|a| same(&a.reg_no, reg)) {
                return Some(a);
            }
        }
        match usable.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    }

    /// Several usable accounts (a choice is offered).
    pub fn can_choose(accounts: &[AccountEntry]) -> bool {
        accounts.iter().filter(|a| !a.reg_no.is_empty()).count() > 1
    }

    pub fn dob_for(&self, reg_no: &str) -> Option<(NaiveDate, bool)> {
        let d = self.dobs.iter().find(|d| same(&d.reg_no, reg_no))?;
        let dob = NaiveDate::parse_from_str(&d.dob, "%Y-%m-%d").ok()?;
        Some((dob, d.checked))
    }

    pub fn set_dob(&mut self, reg_no: &str, dob: NaiveDate, checked: bool) {
        self.dobs.retain(|d| !same(&d.reg_no, reg_no));
        self.dobs.push(PortalDob {
            reg_no: reg_no.trim().to_uppercase(),
            dob: dob.format("%Y-%m-%d").to_string(),
            checked,
        });
    }

    /// Drops everything about `reg_no` (its account was signed out).
    pub fn forget(&mut self, reg_no: &str) {
        self.dobs.retain(|d| !same(&d.reg_no, reg_no));
        if self.default_reg.as_deref().is_some_and(|r| same(r, reg_no)) {
            self.default_reg = None;
        }
    }

    /// Me, or what is missing. `need_dob`: a QR always needs it; a scan
    /// only when my card goes along (signed in with Google).
    pub fn ready(
        &self,
        accounts: &[AccountEntry],
        need_dob: bool,
    ) -> Result<Option<MeInFriends>, Missing> {
        let Some(account) = self.account(accounts) else {
            return Err(if accounts.iter().any(|a| !a.reg_no.is_empty()) {
                Missing::Choose
            } else {
                Missing::NoAccount
            });
        };
        let reg_no = account.reg_no.trim().to_uppercase();
        let name = account.name.clone().unwrap_or_default();
        match self.dob_for(&reg_no) {
            Some((dob, true)) => Ok(Some(MeInFriends { reg_no, name, dob })),
            _ if !need_dob => Ok(None),
            Some((dob, false)) => Err(Missing::Check { reg_no, dob }),
            None => Err(Missing::Dob { reg_no }),
        }
    }
}

/// The identity, loaded once. Written through [`update`] so the file and
/// every screen stay in step.
pub static IDENTITY: GlobalSignal<Identity> = Signal::global(load);

fn path() -> Option<std::path::PathBuf> {
    crate::ui::theme::prefs::data_dir().map(|d| d.join(FILE))
}

fn load() -> Identity {
    path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Reads the file again (the demo starts or ends).
pub(crate) fn reload() {
    *IDENTITY.write() = load();
}

pub(crate) fn save(identity: &Identity) -> Result<(), String> {
    let path = path().ok_or("This device has no writable app folder.")?;
    let text = serde_json::to_vec_pretty(identity).map_err(|e| e.to_string())?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, text).map_err(|e| format!("Couldn't save: {e}"))
}

/// Changes and saves the identity.
pub fn update(change: impl FnOnce(&mut Identity)) -> Result<(), String> {
    let mut next = IDENTITY.peek().clone();
    change(&mut next);
    save(&next)?;
    *IDENTITY.write() = next;
    Ok(())
}

/// Called when an account is signed out.
pub fn forget(reg_no: &str) {
    if let Err(e) = update(|i| i.forget(reg_no)) {
        log::warn!("friends: could not forget a signed-out account: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn acc(id: &str, reg: &str) -> AccountEntry {
        AccountEntry {
            id: id.into(),
            reg_no: reg.into(),
            name: Some(format!("N{id}")),
        }
    }

    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2004, 2, 1).unwrap()
    }

    #[test]
    fn one_account_is_used_without_asking() {
        let i = Identity::default();
        let one = [acc("a", "124003100")];
        assert_eq!(i.account(&one).map(|a| a.id.as_str()), Some("a"));
        assert!(!Identity::can_choose(&one));
        assert_eq!(
            i.ready(&one, true),
            Err(Missing::Dob {
                reg_no: "124003100".into()
            })
        );
        assert_eq!(i.ready(&one, false), Ok(None));
        assert_eq!(i.ready(&[], true), Err(Missing::NoAccount));
    }

    #[test]
    fn several_accounts_need_a_choice_that_can_change() {
        let mut i = Identity::default();
        let two = [acc("a", "124003100"), acc("b", "124003200")];
        assert!(Identity::can_choose(&two));
        assert_eq!(i.ready(&two, false), Err(Missing::Choose));
        i.default_reg = Some("124003200".into());
        assert_eq!(i.account(&two).map(|a| a.id.as_str()), Some("b"));
        i.set_dob("124003200", day(), false);
        assert_eq!(
            i.ready(&two, true),
            Err(Missing::Check {
                reg_no: "124003200".into(),
                dob: day()
            })
        );
        i.set_dob("124003200", day(), true);
        let me = i.ready(&two, true).unwrap().unwrap();
        assert_eq!((me.reg_no.as_str(), me.name.as_str()), ("124003200", "Nb"));
        // The chosen account signed out: ask again, and its DOB is gone.
        i.forget("124003200");
        assert_eq!(i.default_reg, None);
        assert_eq!(i.dob_for("124003200"), None);
        assert_eq!(i.account(&two[..1]).map(|a| a.id.as_str()), Some("a"));
    }

    #[test]
    fn reg_numbers_match_ignoring_case() {
        let mut i = Identity::default();
        i.set_dob("ab12345", day(), true);
        assert_eq!(i.dob_for("AB12345"), Some((day(), true)));
        assert_eq!(i.dobs.len(), 1);
        i.set_dob("AB12345", day(), false);
        assert_eq!(i.dobs.len(), 1);
    }
}
