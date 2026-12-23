//! Heading row: title (+ optional caption) on the left, action on the right.
//! Used standalone (above a list) and inside `Section`.

use super::text::{Text, TextVariant};
use dioxus::prelude::*;

/// - `title`: heading typeface, Md semibold, or the Title size when `large`.
/// - `caption`: muted text under the title ("5 courses", "Updated 2m ago").
/// - `action`: right element (Ghost Button "See all", Chip, IconButton).
/// - `large`: for top-of-screen sections.
#[component]
pub fn SectionHeader(
    title: String,
    caption: Option<String>,
    action: Option<Element>,
    #[props(default)] large: bool,
) -> Element {
    rsx! {
        div { class: if large { "ui-section-header ui-section-header--large" } else { "ui-section-header" },
            div { class: "ui-section-header__titles",
                Text { variant: TextVariant::Heading, "{title}" }
                if let Some(c) = &caption {
                    Text { variant: TextVariant::Caption, muted: true, "{c}" }
                }
            }
            if let Some(a) = action {
                div { class: "ui-section-header__action", {a} }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-section-header .ui-text--heading{font-size:var(--fs-md);font-weight:600}.ui-section-header--large .ui-text--heading{font-size:var(--fs-title);font-weight:700}.ui-section-header{display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);min-height:24px;padding:0 var(--space-xs)}.ui-section-header__titles{display:flex;flex-direction:column;gap:2px;min-width:0}.ui-section-header__action{flex:none;display:flex;align-items:center}";
