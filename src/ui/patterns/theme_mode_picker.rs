//! Settings control for the three appearance modes.

use dioxus::prelude::*;

use crate::ui::primitives::{Icon, IconName};
use crate::ui::theme::{use_theme, ThemeMode};

const fn icon_for(mode: ThemeMode) -> IconName {
    match mode {
        ThemeMode::Light => IconName::Sun,
        ThemeMode::Dark => IconName::Moon,
        ThemeMode::Auto => IconName::Contrast,
    }
}

/// Segmented pill control over `ThemeMode::ALL` (Light · Dark · Auto),
/// bound to `use_theme()`; applies instantly. (Will sit on `Tabs { variant:
/// Pill, equal_width }` once that primitive exists.)
#[component]
pub fn ThemeModePicker() -> Element {
    let mut theme = use_theme();
    let current = (theme.mode)();
    rsx! {
        div { class: "ui-segmented", role: "radiogroup", "aria-label": "Appearance",
            for mode in ThemeMode::ALL {
                button {
                    key: "{mode.attr()}",
                    r#type: "button",
                    role: "radio",
                    "aria-checked": if mode == current { "true" } else { "false" },
                    class: if mode == current { "ui-segmented__item ui-segmented__item--on" } else { "ui-segmented__item" },
                    onclick: move |_| theme.set(mode),
                    Icon { name: icon_for(mode), size: 16 }
                    span { "{mode.label()}" }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-segmented{display:flex;gap:var(--space-xs);padding:var(--space-xs);border-radius:var(--radius-full);background:var(--c-surface-alt)}\
.ui-segmented__item{flex:1;display:flex;align-items:center;justify-content:center;gap:var(--space-xs);height:36px;border-radius:var(--radius-full);font-size:var(--fs-sm);font-weight:600;color:var(--c-text-secondary);transition:background 180ms ease,color 180ms ease}\
.ui-segmented__item--on{background:var(--c-primary-tint);color:var(--c-primary)}";
