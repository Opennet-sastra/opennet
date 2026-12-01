//! Surface container for grouped content.

use dioxus::prelude::*;

/// Card look.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardVariant {
    /// `surface` fill, no border.
    #[default]
    Plain,
    /// Transparent with a `border` outline.
    Outlined,
    /// `surface` + low elevation shadow.
    Elevated,
}

/// Rounded surface with standard padding.
/// - `variant`: look.
/// - `padded`: apply `Space::Lg` padding (default true; false for edge-to-edge
///   lists of `ListRow`).
/// - `onclick`: makes the whole card pressable (adds pressed state + role=button).
/// - `children`: content.
#[component]
pub fn Card(
    #[props(default)] variant: CardVariant,
    #[props(default = true)] padded: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
