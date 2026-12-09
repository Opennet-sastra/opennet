//! Modal surface: bottom sheet (default on phones) or centred dialog.
//! Replaces every bespoke modal (info, settings, permission prompts, captcha).

use std::sync::atomic::{AtomicU64, Ordering};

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

/// Open sheets, innermost last, so Android back can close the topmost one.
/// Provided once by `AppRoot`; each open `Sheet` registers itself while mounted.
#[derive(Clone, Copy)]
pub struct OverlayStack(Signal<Vec<(u64, Option<EventHandler<()>>)>>);

static NEXT_SHEET: AtomicU64 = AtomicU64::new(1);

impl OverlayStack {
    pub fn new() -> Self {
        Self(Signal::new(Vec::new()))
    }

    /// True while any sheet is open.
    pub fn is_open(&self) -> bool {
        !self.0.peek().is_empty()
    }

    /// Closes the topmost sheet (a non-dismissible one swallows the press).
    pub fn close_top(&self) {
        let top = self.0.peek().last().and_then(|(_, h)| *h);
        if let Some(handler) = top {
            handler.call(());
        }
    }
}

impl Default for OverlayStack {
    fn default() -> Self {
        Self::new()
    }
}

/// Registers an open sheet in `OverlayStack` for as long as it is mounted.
#[component]
fn OverlayRegistration(on_close: Option<EventHandler<()>>) -> Element {
    let stack = try_use_context::<OverlayStack>();
    let id = use_hook(move || {
        let id = NEXT_SHEET.fetch_add(1, Ordering::Relaxed);
        if let Some(OverlayStack(mut list)) = stack {
            list.write().push((id, on_close));
        }
        id
    });
    use_drop(move || {
        if let Some(OverlayStack(mut list)) = stack {
            list.write().retain(|(i, _)| *i != id);
        }
    });
    rsx! {}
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
/// Android back closes the topmost dismissible sheet (`OverlayStack`).
/// Not yet implemented: focus trap, body scroll lock.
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
        OverlayRegistration { on_close: dismissible.then_some(on_close) }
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

pub(crate) const CSS: &str = ".ui-sheet__scrim{position:fixed;inset:0;z-index:100;display:flex;background:var(--c-scrim);animation:ui-sheet-fade 200ms ease}.ui-sheet{display:flex;flex-direction:column;background:var(--c-surface);color:var(--c-text);max-height:calc(100% - var(--safe-top) - 24px);min-width:0}.ui-sheet--bottom{align-self:flex-end;width:100%;border-radius:var(--radius-lg) var(--radius-lg) 0 0;padding-bottom:var(--safe-bottom);animation:ui-sheet-up 200ms ease}.ui-sheet--center{margin:auto;width:min(calc(100% - 2 * var(--space-xl)),360px);border-radius:var(--radius-lg)}.ui-sheet__header{display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);padding:var(--space-sm) var(--space-sm) 0 var(--space-xl)}.ui-sheet__title{font-size:var(--fs-lg);font-weight:700}.ui-sheet__body{padding:var(--space-lg) var(--space-xl);overflow-y:auto;min-height:0}.ui-sheet__footer{display:flex;flex-wrap:wrap;justify-content:flex-end;gap:var(--space-sm);padding:var(--space-lg) var(--space-xl) var(--space-xl)}@keyframes ui-sheet-fade{from{opacity:0}to{opacity:1}}@keyframes ui-sheet-up{from{transform:translateY(24px);opacity:0}to{transform:none;opacity:1}}";
