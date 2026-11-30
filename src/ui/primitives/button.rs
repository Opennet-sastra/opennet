//! Button. Covers primary/secondary/ghost/danger actions and icon-only buttons.

use super::icon::IconName;
use dioxus::prelude::*;

/// Visual emphasis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled with `primary`.
    #[default]
    Primary,
    /// Filled with `surface-alt`, normal text.
    Secondary,
    /// Transparent, primary-coloured text (toolbar/inline actions).
    Ghost,
    /// Filled with `danger` (logout, delete).
    Danger,
}

/// Height/padding preset. `Md` meets the 44px touch target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// Pressable button.
/// - `label`: text; `None` + `icon` = icon-only (then `aria_label` is required).
/// - `icon`: leading icon.
/// - `loading`: shows a Spinner in place of the icon and blocks presses.
/// - `disabled`, `full_width`.
/// - `onclick`: press handler (not called while loading/disabled).
#[component]
pub fn Button(
    label: Option<String>,
    icon: Option<IconName>,
    aria_label: Option<String>,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(default)] loading: bool,
    #[props(default)] disabled: bool,
    #[props(default)] full_width: bool,
    onclick: Option<EventHandler<MouseEvent>>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
