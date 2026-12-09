//! Floating action button anchored bottom-right above the tab bar.

use super::icon::{Icon, IconName};
use dioxus::prelude::*;

/// - `icon`, `label` (accessible name; shown as text when `extended`).
/// - `extended`: pill with icon + label instead of a circle (e.g. "Done").
/// - `onclick`.
/// Position: right `Space::Lg`, bottom = tab bar height + inset + `Space::Lg`.
#[component]
pub fn Fab(
    icon: IconName,
    label: String,
    #[props(default)] extended: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let class = if extended {
        "ui-fab ui-press ui-fab--ext"
    } else {
        "ui-fab ui-press"
    };
    rsx! {
        button {
            class,
            "aria-label": "{label}",
            onclick: move |e| onclick.call(e),
            Icon { name: icon, size: 22 }
            if extended {
                span { class: "ui-fab__label", "{label}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-fab{position:fixed;right:var(--space-lg);bottom:calc(var(--m-tab-bar-h) + var(--safe-bottom) + var(--space-lg));z-index:20;display:inline-flex;align-items:center;justify-content:center;gap:var(--space-sm);min-width:var(--m-fab-size);height:var(--m-fab-size);border-radius:var(--radius-full);background:var(--c-primary);color:var(--c-on-primary);box-shadow:0 8px 28px rgba(16,20,40,.18)}.ui-fab--ext{padding:0 var(--space-xl);font-size:var(--fs-md);font-weight:600}";
