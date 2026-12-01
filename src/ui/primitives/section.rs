//! Titled block inside a screen: heading row + content.

use dioxus::prelude::*;

/// Section with a heading and optional trailing action (e.g. "See all").
/// Renders a `SectionHeader` then the body with `Space::Sm` between.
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
    todo!()
}

pub(crate) const CSS: &str = "";
