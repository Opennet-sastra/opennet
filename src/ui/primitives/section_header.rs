//! Heading row: title (+ optional caption) on the left, action on the right.
//! Used standalone (above a list) and inside `Section`.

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
    todo!()
}

pub(crate) const CSS: &str = "";
