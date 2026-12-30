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
    let w = widths(&segments);
    let summary = segments
        .iter()
        .map(|s| s.label.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    rsx! {
        div { class: "ui-segbar",
            div {
                class: "ui-segbar__track",
                style: "height:{height}px",
                role: "img",
                "aria-label": "{summary}",
                for (i , (seg , pct)) in segments.iter().zip(w.iter()).enumerate() {
                    if *pct > 0.0 {
                        span {
                            key: "{i}",
                            class: "ui-segbar__seg",
                            style: "width:{pct}%;background:{seg_colour(seg.tone)}",
                        }
                    }
                }
                if let Some(m) = marker {
                    span {
                        class: "ui-segbar__marker",
                        style: "left:{m.clamp(0.0, 100.0)}%",
                    }
                }
            }
            if legend {
                div { class: "ui-segbar__legend",
                    for (i , seg) in segments.iter().enumerate() {
                        span { key: "{i}", class: "ui-segbar__key",
                            span {
                                class: "ui-segbar__dot",
                                style: "background:{seg_colour(seg.tone)}",
                            }
                            "{seg.label}"
                        }
                    }
                }
            }
        }
    }
}

/// Normalises segment widths to percentages summing to 100 (pure; empty or
/// all-zero input → all zeros).
pub fn widths(segments: &[BarSegment]) -> Vec<f32> {
    let total: f32 = segments.iter().map(|s| s.value.max(0.0)).sum();
    if total <= 0.0 || !total.is_finite() {
        return vec![0.0; segments.len()];
    }
    segments
        .iter()
        .map(|s| s.value.max(0.0) / total * 100.0)
        .collect()
}

/// Fill colour for a tone (neutral uses the muted text role, not full text).
fn seg_colour(tone: Tone) -> &'static str {
    if tone == Tone::Neutral {
        "var(--c-text-muted)"
    } else {
        tone.var()
    }
}

pub(crate) const CSS: &str = ".ui-segbar{display:flex;flex-direction:column;gap:var(--space-sm);min-width:0}.ui-segbar__track{position:relative;display:flex;overflow:hidden;border-radius:var(--radius-full);background:var(--c-surface-alt)}.ui-segbar__seg{height:100%}.ui-segbar__marker{position:absolute;top:0;bottom:0;width:2px;margin-left:-1px;background:var(--c-text)}.ui-segbar__legend{display:flex;flex-wrap:wrap;gap:var(--space-xs) var(--space-md);font:var(--type-caption);color:var(--c-text-secondary)}.ui-segbar__key{display:inline-flex;align-items:center;gap:var(--space-xs)}.ui-segbar__dot{width:8px;height:8px;border-radius:50%}";

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(v: f32) -> BarSegment {
        BarSegment {
            value: v,
            tone: Tone::Primary,
            label: String::new(),
        }
    }

    #[test]
    fn widths_normalise() {
        assert_eq!(widths(&[seg(1.0), seg(3.0)]), vec![25.0, 75.0]);
    }

    #[test]
    fn widths_zero_and_empty() {
        assert_eq!(widths(&[seg(0.0), seg(0.0)]), vec![0.0, 0.0]);
        assert!(widths(&[]).is_empty());
    }
}
