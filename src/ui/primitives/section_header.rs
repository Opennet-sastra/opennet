//! Heading row: title (+ optional caption) on the left, action on the right.
//! Used standalone (above a list) and inside `Section`.

use super::text::{Text, TextVariant};
use dioxus::prelude::*;

/// - `title`: Label-variant text (uppercase micro) or Heading when `large`.
/// - `caption`: muted text after the title ("5 courses", "Updated 2m ago").
/// - `action`: right element (Ghost Button "See all", Chip, IconButton).
/// - `large`: Heading size for top-of-screen sections.
#[component]
pub fn SectionHeader(
    title: String,
    caption: Option<String>,
    action: Option<Element>,
    #[props(default)] large: bool,
) -> Element {
    let variant = if large {
        TextVariant::Heading
    } else {
        TextVariant::Label
    };
    rsx! {
        div { class: if large { "ui-section-header ui-section-header--large" } else { "ui-section-header" },
            div { class: "ui-section-header__titles",
                Text { variant, "{title}" }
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

pub(crate) const CSS: &str = ".ui-section-header{display:flex;align-items:center;justify-content:space-between;gap:var(--space-sm);min-height:24px;padding:0 var(--space-xs)}.ui-section-header__titles{display:flex;flex-wrap:wrap;align-items:baseline;gap:0 var(--space-sm);min-width:0}.ui-section-header__titles>:first-child{flex:none;max-width:100%}.ui-section-header__titles>:nth-child(2){flex:1 1 10em}.ui-section-header__action{flex:none;display:flex;align-items:center}";
