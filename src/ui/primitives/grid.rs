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
    /// With `columns`: drop to fewer columns when one would be narrower than
    /// this many em. Em follows the text size, so large Android font sizes
    /// and narrow phones stack the tiles instead of squeezing them.
    min_col_em: Option<f32>,
    #[props(default)] gap: Space,
    children: Element,
) -> Element {
    let n = columns.max(1);
    let template = match (min_col_w, min_col_em) {
        (Some(w), _) => format!("repeat(auto-fill,minmax({w}px,1fr))"),
        (None, Some(em)) => format!(
            "repeat(auto-fit,minmax(min(100%,max({em}em,calc((100% - {} * {}) / {n}))),1fr))",
            n - 1,
            gap.var()
        ),
        (None, None) => format!("repeat({n},minmax(0,1fr))"),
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
