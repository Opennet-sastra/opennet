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
        todo!()
    }
    /// Value used when nothing is stored yet.
    pub fn default_value(self) -> bool {
        todo!()
    }
}

/// In-app destinations a row can open; mapped to `Route` in the UI layer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NavTarget {
    Profile,
    About,
    Licenses,
}

/// Side-effecting actions; destructive ones go through `ConfirmDialog`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActionId {
    Logout,
    ClearCache,
}

impl ActionId {
    pub fn is_destructive(self) -> bool {
        todo!()
    }
    /// (title, message, confirm_label) for the confirm dialog.
    pub fn confirm_text(self) -> (&'static str, &'static str, &'static str) {
        todo!()
    }
}

/// Read-only values shown on the right of a row.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InfoKey {
    AppVersion,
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
    todo!()
}

/// Stored toggle values; missing keys fall back to `PrefKey::default_value`.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Prefs {
    pub values: BTreeMap<PrefKey, bool>,
}

impl Prefs {
    pub fn get(&self, _key: PrefKey) -> bool {
        todo!()
    }
    pub fn set(&mut self, _key: PrefKey, _value: bool) {
        todo!()
    }
}
