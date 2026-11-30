//! Flex layout helper so features never write `display:flex` inline.

use crate::ui::theme::Space;
use dioxus::prelude::*;

/// Main axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    #[default]
    Vertical,
    Horizontal,
}

/// Cross-axis alignment (and `Between` = space-between on main axis).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Stretch,
    Start,
    Center,
    End,
    Between,
}

/// Row/column with a token gap.
/// - `axis`, `gap` (default `Space::Md`), `align`.
/// - `wrap`: allow wrapping (chip rows, stat grids).
/// - `children`.
#[component]
pub fn Stack(
    #[props(default)] axis: Axis,
    #[props(default)] gap: Space,
    #[props(default)] align: Align,
    #[props(default)] wrap: bool,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
