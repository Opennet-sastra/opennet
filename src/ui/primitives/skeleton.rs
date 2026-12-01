//! Shimmer placeholder used while first-load data is pending. Preferred over
//! a Spinner when the final layout shape is known (lists, cards).

use crate::ui::theme::Radius;
use dioxus::prelude::*;

/// Grey shimmering block(s).
/// - `width`: CSS length (default `"100%"`).
/// - `height`: px (default 16).
/// - `radius`: corner token.
/// - `lines`: repeat N blocks stacked (last one 60% wide) for text paragraphs.
/// Respects `prefers-reduced-motion` (no shimmer).
#[component]
pub fn Skeleton(
    #[props(default = "100%".to_string())] width: String,
    #[props(default = 16)] height: u16,
    #[props(default = Radius::Sm)] radius: Radius,
    #[props(default = 1)] lines: u8,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
