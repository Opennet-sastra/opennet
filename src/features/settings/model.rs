//! Settings as data. Adding a setting = one `RowSpec` line in `SECTIONS`
//! (plus a `PrefKey` variant for a new toggle). No I/O here.

use std::collections::BTreeMap;

use crate::ui::IconName;

/// Top-level groups, rendered in `SECTIONS` order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SectionId {
    /// Profile, your details, Google account.
    Account,
    Notifications,
    Appearance,
    /// Updates, then the developer tools (folded away).
    App,
    /// Google and portal sign-out, last.
    SignOut,
}

/// Device-level boolean preferences. Survive logout.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum PrefKey {
    ClassReminders,
    ShowOnMap,
}

impl PrefKey {
    /// Stable storage key; never rename once shipped.
    pub fn storage_key(self) -> &'static str {
        match self {
            Self::ClassReminders => "class_reminders",
            Self::ShowOnMap => "show_on_map",
        }
    }
    /// Value used when nothing is stored yet.
    pub fn default_value(self) -> bool {
        match self {
            Self::ClassReminders => true,
            Self::ShowOnMap => false,
        }
    }
}

/// In-app destinations a row can open; mapped to `Route` in the UI layer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavTarget {
    Profile,
    About,
    Licenses,
    SyncStatus,
}

/// Side-effecting actions; destructive ones go through `ConfirmDialog`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionId {
    Logout,
    ClearCache,
    /// Developer: run a background job now and always post the result.
    TestRollcall,
    TestDaily,
}

impl ActionId {
    pub fn is_destructive(self) -> bool {
        matches!(self, Self::Logout | Self::ClearCache)
    }
    /// (title, message, confirm_label) for the confirm dialog.
    pub fn confirm_text(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Logout => (
                "Sign out?",
                "This account's cached portal data and saved password will be deleted from this device. Other accounts stay signed in.",
                "Sign out",
            ),
            Self::ClearCache => (
                "Clear cache?",
                "Cached portal and public data will be removed. Your session stays and everything refetches next time.",
                "Clear cache",
            ),
            // Not destructive: never confirmed.
            Self::TestRollcall | Self::TestDaily => ("", "", ""),
        }
    }
}

/// Read-only values shown on the right of a row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InfoKey {
    AppVersion,
    BuiltOn,
    CacheSize,
}

/// The generic row patterns every setting fits into.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RowKind {
    /// ListRow + chevron → navigate.
    Nav(NavTarget),
    /// ListRow + trailing `Switch`.
    Toggle(PrefKey),
    /// ListRow tap → action (confirm first if destructive).
    Action(ActionId),
    /// ListRow with `value` text, no tap.
    Info(InfoKey),
    /// Section-specific widget (e.g. `ThemeModePicker`).
    Custom,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RowSpec {
    pub title: &'static str,
    pub subtitle: Option<&'static str>,
    pub icon: Option<IconName>,
    pub kind: RowKind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SectionSpec {
    pub id: SectionId,
    pub title: &'static str,
    pub rows: &'static [RowSpec],
}

/// The whole settings tree, in display order. Sections with their own
/// widgets add rows around these (see `ui::screen`).
pub fn sections() -> &'static [SectionSpec] {
    static SECTIONS: [SectionSpec; 5] = [
        SectionSpec {
            id: SectionId::Account,
            title: "Account",
            // + your details and the Google account (`ui::account`).
            rows: &[RowSpec {
                title: "Profile",
                subtitle: Some("Your student details"),
                icon: Some(IconName::User),
                kind: RowKind::Nav(NavTarget::Profile),
            }],
        },
        SectionSpec {
            id: SectionId::Notifications,
            title: "Notifications",
            // Renders its own rows (`ui::notifications`).
            rows: &[RowSpec {
                title: "Background notifications",
                subtitle: None,
                icon: None,
                kind: RowKind::Custom,
            }],
        },
        SectionSpec {
            id: SectionId::Appearance,
            title: "Appearance",
            rows: &[RowSpec {
                title: "Theme",
                subtitle: None,
                icon: None,
                kind: RowKind::Custom,
            }],
        },
        SectionSpec {
            id: SectionId::App,
            title: "App",
            // After the update rows, behind "Developer tools" (`ui::app`).
            rows: &[
                RowSpec {
                    title: "Sync status",
                    subtitle: Some("What the last sync stored, per resource"),
                    icon: Some(IconName::Refresh),
                    kind: RowKind::Nav(NavTarget::SyncStatus),
                },
                RowSpec {
                    title: "Test roll-call reminder",
                    subtitle: Some("Checks the hostel log now"),
                    icon: Some(IconName::Bell),
                    kind: RowKind::Action(ActionId::TestRollcall),
                },
                RowSpec {
                    title: "Test daily attendance",
                    subtitle: Some("Sends today's summary now"),
                    icon: Some(IconName::Bell),
                    kind: RowKind::Action(ActionId::TestDaily),
                },
            ],
        },
        SectionSpec {
            id: SectionId::SignOut,
            title: "Sign out",
            // After "Sign out of Google" when signed in (`ui::sign_out`).
            rows: &[RowSpec {
                title: "Sign out of the portal",
                subtitle: Some("Removes this account's data and saved password from this device"),
                icon: Some(IconName::Close),
                kind: RowKind::Action(ActionId::Logout),
            }],
        },
    ];
    &SECTIONS
}

/// Stored toggle values; missing keys fall back to `PrefKey::default_value`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Prefs {
    pub values: BTreeMap<PrefKey, bool>,
}

impl Prefs {
    pub fn get(&self, key: PrefKey) -> bool {
        self.values
            .get(&key)
            .copied()
            .unwrap_or_else(|| key.default_value())
    }
    pub fn set(&mut self, key: PrefKey, value: bool) {
        self.values.insert(key, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_fall_back_to_defaults_then_override() {
        let mut p = Prefs::default();
        assert!(p.get(PrefKey::ClassReminders));
        p.set(PrefKey::ClassReminders, false);
        assert!(!p.get(PrefKey::ClassReminders));
    }

    #[test]
    fn storage_keys_are_unique() {
        assert_ne!(
            PrefKey::ClassReminders.storage_key(),
            PrefKey::ShowOnMap.storage_key()
        );
    }

    #[test]
    fn account_first_sign_out_last() {
        assert_eq!(sections()[0].id, SectionId::Account);
        assert_eq!(sections().last().map(|s| s.id), Some(SectionId::SignOut));
    }
}
