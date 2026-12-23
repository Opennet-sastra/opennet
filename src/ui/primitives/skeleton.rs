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
    let lines = usize::from(lines.max(1));
    let r = radius.css();
    let widths: Vec<String> = (0..lines)
        .map(|i| {
            if lines > 1 && i + 1 == lines {
                "60%".to_string()
            } else {
                width.clone()
            }
        })
        .collect();
    rsx! {
        div { class: "ui-skel-wrap", "aria-hidden": "true",
            for (i , w) in widths.iter().enumerate() {
                span {
                    key: "{i}",
                    class: "ui-skel",
                    style: "width:{w};height:{height}px;border-radius:{r}",
                }
            }
        }
    }
}

/// Loading list: `count` rows the size of a two-line `ListRow`, so nothing
/// jumps when the real rows arrive. Goes in a `Card { padded: false }`.
/// - `leading`: rows start with a circle (icon, photo or initial).
#[component]
pub fn SkeletonRows(
    #[props(default = 5)] count: u8,
    #[props(default = true)] leading: bool,
) -> Element {
    rsx! {
        for i in 0..count {
            div { key: "{i}", class: if leading { "ui-row ui-row--two-line ui-row--leading" } else { "ui-row ui-row--two-line" }, "aria-hidden": "true",
                if leading {
                    span { class: "ui-skel ui-skel--dot" }
                }
                div { class: "ui-skel-wrap ui-skel-wrap--row",
                    span { class: "ui-skel", style: "width:70%;height:14px" }
                    span { class: "ui-skel", style: "width:45%;height:10px" }
                }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-skel-wrap{display:flex;flex-direction:column;gap:var(--space-sm);min-width:0}.ui-skel-wrap--row{flex:1}.ui-skel.ui-skel--dot{flex:none;width:40px;height:40px;border-radius:var(--radius-full)}.ui-skel{display:block;border-radius:var(--radius-sm);max-width:100%;background:linear-gradient(90deg,var(--c-surface-alt) 0%,var(--c-border) 50%,var(--c-surface-alt) 100%);background-size:200% 100%;animation:ui-skel-shimmer 1.4s ease-in-out infinite}@keyframes ui-skel-shimmer{0%{background-position:200% 0}100%{background-position:-200% 0}}@media (prefers-reduced-motion: reduce){.ui-skel{animation:none;background:var(--c-surface-alt)}}";
