//! Fallback rendered by the root ErrorBoundary.

use dioxus::prelude::*;

use crate::ui::primitives::{EmptyState, IconName};
use crate::ui::theme::Tone;

/// Danger-tone `EmptyState` "Something went wrong" with a Retry button that
/// clears the boundary error, plus a collapsed technical detail line.
/// Uses theme tokens (never hard-coded colours) so it matches light/dark.
#[component]
pub fn CrashScreen(error: String, on_retry: EventHandler<()>) -> Element {
    rsx! {
        div { class: "ui-crash",
            EmptyState {
                icon: IconName::Alert,
                title: "Something went wrong",
                message: "This screen hit an error. Your data is safe.",
                tone: Tone::Danger,
                action_label: "Retry",
                on_action: move |()| on_retry.call(()),
            }
            details { class: "ui-crash__detail",
                summary { "Technical details" }
                pre { "{error}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-crash{position:absolute;inset:0;display:flex;flex-direction:column;justify-content:center;padding:var(--safe-top) var(--space-lg) var(--safe-bottom);background:var(--c-bg)}\
.ui-crash__detail{max-width:320px;margin:0 auto;font:var(--type-micro);font-weight:400;line-height:1.45;color:var(--c-text-muted)}\
.ui-crash__detail pre{white-space:pre-wrap;word-break:break-word;user-select:text}";
