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
    let axis_class = match axis {
        Axis::Vertical => "ui-stack--v",
        Axis::Horizontal => "ui-stack--h",
    };
    let align_class = match align {
        Align::Stretch => "",
        Align::Start => " ui-stack--start",
        Align::Center => " ui-stack--center",
        Align::End => " ui-stack--end",
        Align::Between => " ui-stack--between",
    };
    let wrap_class = if wrap { " ui-stack--wrap" } else { "" };
    rsx! {
        div {
            class: "ui-stack {axis_class}{align_class}{wrap_class}",
            style: "gap:{gap.var()}",
            {children}
        }
    }
}

pub(crate) const CSS: &str = ".ui-stack{display:flex;min-width:0}.ui-stack--v{flex-direction:column}.ui-stack--h{flex-direction:row}.ui-stack--start{align-items:flex-start}.ui-stack--center{align-items:center}.ui-stack--end{align-items:flex-end}.ui-stack--between{align-items:center;justify-content:space-between}.ui-stack--between>.ui-text:last-child:not(:first-child){flex:none;max-width:60%;white-space:nowrap}.ui-stack--wrap{flex-wrap:wrap}.ui-stack--h:has(>.ui-btn--full){flex-wrap:wrap}.ui-stack--h.ui-stack--wrap>.ui-stack--v{flex:1 1 9em}.ui-stack--h>.ui-btn--full{width:auto;flex:1 1 8em}";
