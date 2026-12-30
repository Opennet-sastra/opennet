//! Indeterminate loading indicator (CSS animation, no JS timers).

use dioxus::prelude::*;

/// Spinner with optional caption.
/// - `size`: px (default 24).
/// - `label`: caption under the spinner and `aria-label`.
/// - `centered`: fill the parent and centre (full-screen/section loading).
#[component]
pub fn Spinner(
    #[props(default = 24)] size: u16,
    label: Option<String>,
    #[props(default)] centered: bool,
) -> Element {
    let class = if centered {
        "ui-spinner ui-spinner--centered"
    } else {
        "ui-spinner"
    };
    rsx! {
        div { class, role: "status", "aria-label": label.clone().unwrap_or_else(|| "Loading".into()),
            span { class: "ui-spinner__ring", style: "width:{size}px;height:{size}px" }
            if let Some(l) = &label {
                span { class: "ui-spinner__label", "{l}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-spinner{display:inline-flex;flex-direction:column;align-items:center;gap:var(--space-sm)}.ui-spinner--centered{display:flex;flex:1;width:100%;min-height:160px;justify-content:center}.ui-spinner__ring{display:block;border-radius:50%;border:2.5px solid var(--c-primary-tint);border-top-color:var(--c-accent);animation:ui-spin 0.8s linear infinite}.ui-spinner__label{font:var(--type-caption);color:var(--c-text-secondary)}@keyframes ui-spin{to{transform:rotate(360deg)}}";
