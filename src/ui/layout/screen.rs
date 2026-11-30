//! Screen scaffold every feature screen renders as its root.

use dioxus::prelude::*;

/// Full-height column on `bg`:
/// - `header`: usually a `TopBar`; stays fixed while content scrolls.
/// - `scroll`: content scrolls (default true); false for full-bleed screens (map).
/// - `padded`: horizontal gutter `Space::Lg` (default true).
/// - `on_refresh`: wraps the body in `PullRefresh`; `refreshing` shows the indicator.
/// - `children`: body; gets bottom padding so the TabBar never covers it.
#[component]
pub fn Screen(
    header: Option<Element>,
    #[props(default = true)] scroll: bool,
    #[props(default = true)] padded: bool,
    on_refresh: Option<EventHandler<()>>,
    #[props(default)] refreshing: bool,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
