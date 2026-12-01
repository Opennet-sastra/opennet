//! Equal-column CSS grid (stat grids, link tiles, week cells).

use crate::ui::theme::Space;
use dioxus::prelude::*;

/// - `columns`: fixed column count (default 2).
/// - `min_col_w`: when set, auto-fit columns at least this many px wide
///   instead of a fixed count (responsive tiles).
/// - `gap`: token gap (default `Space::Md`).
/// - `children`: grid items.
#[component]
pub fn Grid(
    #[props(default = 2)] columns: u8,
    min_col_w: Option<u16>,
    #[props(default)] gap: Space,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
