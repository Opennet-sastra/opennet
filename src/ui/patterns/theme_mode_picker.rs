//! Settings control for the three appearance modes.

use dioxus::prelude::*;

use crate::ui::primitives::{Icon, IconName};
use crate::ui::theme::{use_theme, ThemeFamily, ThemeMode};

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

/// Colour family choice: one tile per family with a small swatch of its
/// light and dark palettes (so the preview doesn't depend on the current mode).
#[component]
pub fn ThemeFamilyPicker() -> Element {
    let mut theme = use_theme();
    let current = (theme.family)();
    rsx! {
        div { class: "ui-family", role: "radiogroup", "aria-label": "Colour theme",
            for family in ThemeFamily::ALL {
                {
                    let (l, d) = (family.light(), family.dark());
                    let on = family == current;
                    rsx! {
                        button {
                            key: "{family.attr()}",
                            r#type: "button",
                            role: "radio",
                            "aria-checked": if on { "true" } else { "false" },
                            class: if on { "ui-family__item ui-family__item--on" } else { "ui-family__item" },
                            onclick: move |_| theme.set_family(family),
                            span { class: "ui-family__swatch",
                                span { style: "background:{l.bg}" }
                                span { style: "background:{l.primary}" }
                                span { style: "background:{d.bg}" }
                                span { style: "background:{d.primary}" }
                            }
                            span { "{family.label()}" }
                        }
                    }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-segmented{display:flex;gap:var(--space-xs);padding:var(--space-xs);border-radius:var(--radius-full);background:var(--c-surface-alt)}\
.ui-segmented__item{flex:1;display:flex;align-items:center;justify-content:center;gap:var(--space-xs);height:36px;border-radius:var(--radius-full);font-size:var(--fs-sm);font-weight:600;color:var(--c-text-secondary);transition:background 180ms ease,color 180ms ease}\
.ui-segmented__item--on{background:var(--c-primary-tint);color:var(--c-primary)}\
.ui-family{display:grid;grid-template-columns:1fr 1fr;gap:var(--space-sm)}\
.ui-family__item{display:flex;align-items:center;gap:var(--space-sm);padding:var(--space-sm) var(--space-md);min-height:48px;border-radius:var(--radius-md);border:2px solid var(--c-border);background:var(--c-surface);color:var(--c-text);font-size:var(--fs-md);font-weight:600;transition:border-color 180ms ease}\
.ui-family__item--on{border-color:var(--c-primary)}\
.ui-family__swatch{display:grid;grid-template-columns:repeat(4,10px);height:28px;border-radius:var(--radius-sm);overflow:hidden;border:1px solid var(--c-border);flex:none}";
