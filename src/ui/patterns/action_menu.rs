//! Overflow menu: a bottom Sheet of ListRows (screen "⋮" menus, the
//! attendance edit-mode actions). Replaces bespoke popovers.

use crate::ui::primitives::IconName;
use dioxus::prelude::*;

/// One menu entry.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuItem {
    pub key: &'static str,
    pub label: String,
    pub icon: Option<IconName>,
    /// Rendered with a Switch (preview toggles) instead of a chevron.
    pub checked: Option<bool>,
    /// Danger-tone label (e.g. "Log out").
    pub destructive: bool,
    pub disabled: bool,
}

/// - `open`, `on_close`, `title?`.
/// - `items`.
/// - `onselect(key)`: closes the sheet unless the item is a toggle.
#[component]
pub fn ActionMenu(
    open: bool,
    on_close: EventHandler<()>,
    title: Option<String>,
    items: Vec<MenuItem>,
    onselect: EventHandler<&'static str>,
) -> Element {
    todo!()
}
