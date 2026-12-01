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
    let template = match min_col_w {
        Some(w) => format!("repeat(auto-fill,minmax({w}px,1fr))"),
        None => format!("repeat({},minmax(0,1fr))", columns.max(1)),
    };
    rsx! {
        div {
            class: "ui-grid",
            style: "grid-template-columns:{template};gap:{gap.var()}",
            {children}
        }
    }
}

pub(crate) const CSS: &str = ".ui-grid{display:grid}";
