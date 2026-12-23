//! Titled block inside a screen: heading row + content.

use super::section_header::SectionHeader;
use dioxus::prelude::*;

/// Section with a heading and optional trailing action (e.g. "See all").
/// Renders a `SectionHeader` then the body with `Space::Sm` between, and keeps
/// 24px from whatever comes before it (a 12px margin on top of the 12px gap of
/// `Screen` and `Stack`). Cards next to each other inside it stay 12px apart.
/// - `title`, `caption`: forwarded to `SectionHeader`.
/// - `action`: optional element on the right of the heading (usually a Ghost `Button`).
/// - `children`: section body.
#[component]
pub fn Section(
    title: String,
    caption: Option<String>,
    action: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        section { class: "ui-section",
            SectionHeader { title, caption, action }
            {children}
        }
    }
}

pub(crate) const CSS: &str = ".ui-section{display:flex;flex-direction:column;gap:var(--space-sm)}.ui-section>.ui-card+.ui-card{margin-top:var(--space-xs)}*+.ui-section,*+.ui-section-header--large{margin-top:var(--space-md)}";
