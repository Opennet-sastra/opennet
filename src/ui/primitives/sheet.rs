//! Modal surface: bottom sheet (default on phones) or centred dialog.
//! Replaces every bespoke modal (info, settings, permission prompts, captcha).

use dioxus::prelude::*;

use super::button::{Button, ButtonVariant};
use super::icon::IconName;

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
/// - `on_close`: called on scrim tap or close button.
/// - `title`: optional header (with a close button when `dismissible`).
/// - `placement`.
/// - `dismissible`: allow scrim/close button to close (default true; false for
///   blocking flows).
/// - `footer`: optional pinned action row (Buttons).
/// - `children`: scrollable body.
/// Not yet implemented: focus trap, body scroll lock, Android back.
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
    if !open {
        return rsx! {};
    }
    let placement_class = match placement {
        SheetPlacement::Bottom => "ui-sheet--bottom",
        SheetPlacement::Center => "ui-sheet--center",
    };
    rsx! {
        div {
            class: "ui-sheet__scrim",
            onclick: move |_| {
                if dismissible {
                    on_close.call(());
                }
            },
            div {
                class: "ui-sheet {placement_class}",
                role: "dialog",
                "aria-modal": "true",
                onclick: move |e| e.stop_propagation(),
                if title.is_some() || dismissible {
                    div { class: "ui-sheet__header",
                        if let Some(t) = &title {
                            span { class: "ui-sheet__title", "{t}" }
                        }
                        if dismissible {
                            Button {
                                icon: IconName::Close,
                                aria_label: "Close",
                                variant: ButtonVariant::Ghost,
                                onclick: move |_| on_close.call(()),
                            }
                        }
                    }
                }
                div { class: "ui-sheet__body", {children} }
                if let Some(f) = footer {
                    div { class: "ui-sheet__footer", {f} }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-sheet__scrim{position:fixed;inset:0;z-index:100;display:flex;background:var(--c-scrim);animation:ui-sheet-fade 200ms ease}.ui-sheet{display:flex;flex-direction:column;background:var(--c-surface);color:var(--c-text);max-height:90vh;min-width:0}.ui-sheet--bottom{align-self:flex-end;width:100%;border-radius:var(--radius-lg) var(--radius-lg) 0 0;padding-bottom:var(--safe-bottom);animation:ui-sheet-up 200ms ease}.ui-sheet--center{margin:auto;width:min(calc(100% - 2 * var(--space-xl)),360px);border-radius:var(--radius-lg)}.ui-sheet__header{display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);padding:var(--space-sm) var(--space-sm) 0 var(--space-xl)}.ui-sheet__title{font-size:var(--fs-lg);font-weight:700}.ui-sheet__body{padding:var(--space-lg) var(--space-xl);overflow-y:auto;min-height:0}.ui-sheet__footer{display:flex;flex-wrap:wrap;justify-content:flex-end;gap:var(--space-sm);padding:var(--space-lg) var(--space-xl) var(--space-xl)}@keyframes ui-sheet-fade{from{opacity:0}to{opacity:1}}@keyframes ui-sheet-up{from{transform:translateY(24px);opacity:0}to{transform:none;opacity:1}}";
