//! Overflow menu: a bottom Sheet of ListRows (screen "⋮" menus, the
//! attendance edit-mode actions). Replaces bespoke popovers.

use crate::ui::primitives::{Card, IconName, ListRow, Sheet, Switch};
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

impl MenuItem {
    /// A plain entry that runs an action and closes the menu.
    pub fn new(key: &'static str, label: &str, icon: IconName) -> Self {
        Self {
            key,
            label: label.to_string(),
            icon: Some(icon),
            checked: None,
            destructive: false,
            disabled: false,
        }
    }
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
    rsx! {
        Sheet { open, on_close, title,
            Card { padded: false,
                for item in items.iter() {
                    {
                        let key = item.key;
                        let toggle = item.checked;
                        let disabled = item.disabled;
                        let label = item.label.clone();
                        let select = move |_| {
                            if toggle.is_none() {
                                on_close.call(());
                            }
                            onselect.call(key);
                        };
                        rsx! {
                            div {
                                key: "{item.key}",
                                class: if item.destructive { "ui-menu-item ui-menu-item--danger" } else { "ui-menu-item" },
                                ListRow {
                                    title: item.label.clone(),
                                    leading: item.icon,
                                    plain: true,
                                    disabled,
                                    chevron: false,
                                    trailing: toggle.map(|checked| rsx! {
                                        Switch {
                                            checked,
                                            label,
                                            disabled,
                                            onchange: move |_| onselect.call(key),
                                        }
                                    }),
                                    onclick: select,
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-menu-item--danger .ui-row__title,.ui-menu-item--danger .ui-row__leading{color:var(--c-danger)}";
