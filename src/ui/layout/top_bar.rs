//! Screen header.

use dioxus::prelude::*;

/// Sticky top bar, padded by the top safe-area inset.
/// - `title`: screen title (truncated to one line).
/// - `subtitle`: optional second line (e.g. "Updated 5 min ago").
/// - `back`: show a Back button that pops the router (detail screens).
/// - `leading`: custom left element; ignored when `back` is true.
/// - `actions`: right-aligned elements (icon-only `Button`s).
#[component]
pub fn TopBar(
    title: String,
    subtitle: Option<String>,
    #[props(default)] back: bool,
    leading: Option<Element>,
    actions: Option<Element>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
