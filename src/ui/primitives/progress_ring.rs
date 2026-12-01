//! Circular percentage indicator (SVG stroke-dasharray).

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Ring with centred content.
/// - `value`: 0.0..=100.0 (clamped).
/// - `size`: px diameter (default 64).
/// - `tone`: stroke colour role.
/// - `children`: centre content (usually a `Text` with the percentage);
///   when empty, the rounded percentage is shown.
#[component]
pub fn ProgressRing(
    value: f32,
    #[props(default = 64)] size: u16,
    #[props(default = Tone::Primary)] tone: Tone,
    children: Element,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
