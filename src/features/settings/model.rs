//! Settings as data. Adding a setting = one `RowSpec` line in `SECTIONS`
//! (plus a `PrefKey` variant for a new toggle). No I/O here.

use std::collections::BTreeMap;

use crate::ui::IconName;

/// Top-level groups, rendered in `SECTIONS` order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SectionId {
    Appearance,
    Account,
    Notifications,
    Privacy,
    Data,
    Developer,
    About,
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

/// The whole settings tree, in display order (see the doc for the intended rows).
pub fn sections() -> &'static [SectionSpec] {
    // Notifications, Privacy and Data & storage have no backing yet (no
    // reminders/map-visibility prefs wired, sastrakit has no cache API), so
    // they are not listed. Add a `SectionSpec` here when they get rows.
    static SECTIONS: [SectionSpec; 4] = [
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
            id: SectionId::Account,
            title: "Account",
            rows: &[
                RowSpec {
                    title: "Profile",
                    subtitle: Some("Your student details"),
                    icon: Some(IconName::User),
                    kind: RowKind::Nav(NavTarget::Profile),
                },
                RowSpec {
                    title: "Sign out",
                    subtitle: Some("Removes your data and saved password from this device."),
                    icon: Some(IconName::Close),
                    kind: RowKind::Action(ActionId::Logout),
                },
            ],
        },
        SectionSpec {
            id: SectionId::Developer,
            title: "Developer",
            rows: &[RowSpec {
                title: "Sync status",
                subtitle: Some("What the last sync stored, per resource."),
                icon: Some(IconName::Refresh),
                kind: RowKind::Nav(NavTarget::SyncStatus),
            }],
        },
        SectionSpec {
            id: SectionId::About,
            title: "About",
            rows: &[
                RowSpec {
                    title: "Version",
                    subtitle: None,
                    icon: Some(IconName::Info),
                    kind: RowKind::Info(InfoKey::AppVersion),
                },
                RowSpec {
                    title: "Built on",
                    subtitle: None,
                    icon: Some(IconName::Book),
                    kind: RowKind::Info(InfoKey::BuiltOn),
                },
            ],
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
    fn sections_start_with_appearance() {
        assert_eq!(sections()[0].id, SectionId::Appearance);
    }
}
