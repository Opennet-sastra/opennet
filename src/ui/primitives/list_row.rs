//! Standard row for lists and menus (settings, feature links, key/value info).
//! Replaces separate "list card", "info row" and "menu item" components.

use super::icon::IconName;
use dioxus::prelude::*;

/// A single row: [leading icon] title/subtitle … [trailing] [chevron].
/// - `title`: primary text.
/// - `subtitle`: secondary line.
/// - `value`: right-aligned value text (key/value rows, e.g. "Hostel: A-Block").
/// - `leading`: icon in a tinted circle.
/// - `trailing`: custom right element (Badge, Switch); overrides `value`.
/// - `chevron`: show a ›; defaults to `true` when `onclick` is set.
/// - `disabled`.
/// - `onclick`: makes the row pressable.
/// Rows placed in a `Card { padded: false }` get hairline dividers between them.
#[component]
pub fn ListRow(
    title: String,
    subtitle: Option<String>,
    value: Option<String>,
    leading: Option<IconName>,
    trailing: Option<Element>,
    chevron: Option<bool>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
