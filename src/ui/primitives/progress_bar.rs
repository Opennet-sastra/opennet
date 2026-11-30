//! Horizontal progress/percentage bar.

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// Tick on the track.
#[derive(Clone, Debug, PartialEq)]
pub struct BarMarker {
    /// Position 0..=100.
    pub at: f32,
    pub label: Option<String>,
}

/// Linear bar.
/// - `value`: 0.0..=100.0 (clamped).
/// - `tone`: fill colour role (default Primary).
/// - `markers`: ticks at 0..=100 (e.g. 75% rule, CIA dates on a semester bar);
///   a marker with `label` shows it on tap.
/// - `label`: accessible label (rendered as `aria-label`).
#[component]
pub fn ProgressBar(
    value: f32,
    #[props(default = Tone::Primary)] tone: Tone,
    #[props(default)] markers: Vec<BarMarker>,
    label: Option<String>,
) -> Element {
    todo!()
}

pub(crate) const CSS: &str = "";
