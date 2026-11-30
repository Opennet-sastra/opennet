//! Modal surface: bottom sheet (default on phones) or centred dialog.
//! Replaces every bespoke modal (info, settings, permission prompts, captcha).

use dioxus::prelude::*;

/// Where the sheet appears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetPlacement {
    /// Slides up from the bottom, respects bottom safe-area inset.
    #[default]
    Bottom,
    /// Centred dialog for short confirmations.
    Center,
}

/// Overlay with scrim. Renders nothing when `open` is false.
/// - `open`: visibility (controlled by the caller's signal).
/// - `on_close`: called on scrim tap, close button, or Android back.
/// - `title`: optional header with a close button.
/// - `placement`.
/// - `dismissible`: allow scrim/back to close (default true; false for
///   blocking flows such as captcha entry).
/// - `footer`: optional pinned action row (Buttons).
/// - `children`: scrollable body.
/// Focus is trapped inside while open; body scroll is locked.
#[component]
pub fn Sheet(
    open: bool,
    on_close: EventHandler<()>,
    title: Option<String>,
    #[props(default)] placement: SheetPlacement,
    #[props(default = true)] dismissible: bool,
    footer: Option<Element>,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
