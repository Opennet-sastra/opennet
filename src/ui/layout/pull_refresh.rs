//! Pull-to-refresh scroll container (used by `Screen`; usable standalone for
//! inner scroll areas such as a sheet body).

use dioxus::prelude::*;

/// Distance (px) the user must pull before release triggers a refresh.
pub const PULL_THRESHOLD: u16 = 64;

/// Vertical scroll area. When scrolled to top, a downward drag reveals a
/// Spinner that follows the finger (resisted 0.5×); release past
/// `PULL_THRESHOLD` calls `on_refresh`. While `refreshing` the spinner stays
/// docked at the top; content is never blocked.
/// - `on_refresh`, `refreshing`, `children`.
#[component]
pub fn PullRefresh(on_refresh: EventHandler<()>, refreshing: bool, children: Element) -> Element {
    todo!()
}

/// Pull offset shown for a raw drag distance (pure; applies resistance and caps
/// at 1.5× threshold).
pub fn pull_offset(drag_px: f32) -> f32 {
    todo!()
}

pub(crate) const CSS: &str = "";
