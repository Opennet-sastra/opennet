//! Stacked percentage bar: several coloured segments in one track
//! (present / OD / absent, attended / remaining / skippable).

use crate::ui::theme::Tone;
use dioxus::prelude::*;

/// One segment.
#[derive(Clone, Debug, PartialEq)]
pub struct BarSegment {
    /// Share of the whole; segments are normalised by their sum.
    pub value: f32,
    pub tone: Tone,
    /// Legend / aria text, e.g. "Present 42".
    pub label: String,
}

/// Track with segments left→right.
/// - `segments`.
/// - `height`: px (default 8).
/// - `legend`: render a wrapped legend row (dot + label) below.
/// - `marker`: optional threshold tick 0..=100 (e.g. 75%).
#[component]
pub fn SegmentedBar(
    segments: Vec<BarSegment>,
    #[props(default = 8)] height: u16,
    #[props(default)] legend: bool,
    marker: Option<f32>,
) -> Element {
    todo!()
}

/// Normalises segment widths to percentages summing to 100 (pure; empty or
/// all-zero input → all zeros).
pub fn widths(segments: &[BarSegment]) -> Vec<f32> {
    todo!()
}

pub(crate) const CSS: &str = "";
