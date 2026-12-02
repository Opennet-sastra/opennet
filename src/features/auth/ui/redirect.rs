//! Replaces the current route on mount.

use dioxus::prelude::*;

use crate::ui::layout::Route;

/// Renders nothing and `replace`s the route with `to` (no history entry).
#[component]
pub fn RedirectTo(to: Route) -> Element {
    use_effect(move || {
        navigator().replace(to.clone());
    });
    rsx! {}
}
