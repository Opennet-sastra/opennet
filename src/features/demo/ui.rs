//! "Try the demo" on the sign-in screens and the bar shown while it runs.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::ui::primitives::{Badge, Banner, Button, ButtonSize, ButtonVariant};
use crate::ui::theme::Tone;

/// Starts the demo: for people without a SASTRA login.
#[component]
pub fn TryDemo() -> Element {
    let mut error = use_signal(|| None::<String>);
    rsx! {
        if let Some(message) = error() {
            div { class: "ob-pop",
                Banner { tone: Tone::Danger, message }
            }
        }
        Button {
            label: "Try the demo",
            variant: ButtonVariant::Ghost,
            onclick: move |_| {
                if let Err(e) = super::enter() {
                    error.set(Some(e));
                }
            },
        }
        p { class: "ob__hint", "No account needed. The demo uses made-up data." }
    }
}

/// Above every screen while the demo runs: says so, and ends it.
#[component]
pub fn DemoBar() -> Element {
    let auth = use_auth();
    if !super::active() {
        return rsx! {};
    }
    rsx! {
        div { class: "ui-demo",
            Badge { label: "Demo data", tone: Tone::Warning }
            Button {
                label: "Exit demo",
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| auth.leave_demo(),
            }
        }
    }
}

/// The bar takes the status-bar inset, so the screen's header below drops its
/// own (like the offline banner).
pub(crate) const CSS: &str = ".ui-demo{flex:none;display:flex;align-items:center;justify-content:space-between;gap:var(--space-md);padding:calc(var(--safe-top) + var(--space-xs)) max(var(--space-lg),var(--safe-right)) var(--space-xs) max(var(--space-lg),var(--safe-left));background:var(--c-bg);border-bottom:1px solid var(--c-border)}\
.ui-shell--demo .ui-screen__header{padding-top:0}\
.ui-shell--demo .ui-offline{padding-top:var(--space-xs)}";
