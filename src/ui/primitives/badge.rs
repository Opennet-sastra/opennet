//! Small status label (pill shape). Covers both "badge" and "pill" roles.

use super::icon::IconName;
use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Inline tinted pill.
/// - `label`: text.
/// - `tone`: colour role (tinted background + solid text in that role).
/// - `icon`: optional leading icon.
/// - `solid`: filled background with `on-*` text instead of tinted.
#[component]
pub fn Badge(
    label: String,
    #[props(default)] tone: Tone,
    icon: Option<IconName>,
    #[props(default)] solid: bool,
) -> Element {
    let mut class = format!("ui-badge ui-badge--{}", tone.class());
    if solid {
        class.push_str(" ui-badge--solid");
    }
    rsx! {
        span { class, style: "--t:{tone.var()}",
            if let Some(name) = icon {
                super::icon::Icon { name, size: 14 }
            }
            "{label}"
        }
    }
}

pub(crate) const CSS: &str = ".ui-badge{display:inline-flex;align-items:center;gap:var(--space-xs);height:28px;padding:0 var(--space-md);border-radius:var(--radius-full);border:1px solid var(--t);color:var(--t);font-size:var(--fs-sm);font-weight:600;line-height:1;white-space:nowrap}.ui-badge--neutral{--t:var(--c-text-secondary)}.ui-badge--solid{background:var(--t);color:var(--c-bg)}";
