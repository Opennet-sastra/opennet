//! Grid of navigation tiles (home quick links, "More" tab).

use crate::ui::primitives::IconName;
use dioxus::prelude::*;

/// One tile.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkTile {
    pub key: &'static str,
    pub label: String,
    pub icon: IconName,
    /// Optional count dot (`CountBadge`).
    pub count: Option<u32>,
}

/// Square-ish tiles (icon in tinted circle + 2-line label), `Grid` with
/// `min_col_w = 96` so phones get 3–4 columns.
/// - `tiles`, `onselect(key)`.
/// - `as_list`: render as ListRows instead (accessibility / large text).
#[component]
pub fn LinkGrid(
    tiles: Vec<LinkTile>,
    onselect: EventHandler<&'static str>,
    #[props(default)] as_list: bool,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
