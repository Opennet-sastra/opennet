//! Small numeric dot overlaid on an icon (unread notifications).

use dioxus::prelude::*;

/// Wraps `children` (usually an icon Button) and overlays a Danger dot.
/// - `count`: 0 hides the dot; above `max` shows "{max}+".
/// - `max`: default 9.
#[component]
pub fn CountBadge(count: u32, #[props(default = 9)] max: u32, children: Element) -> Element {
    let label = count_label(count, max);
    rsx! {
        span { class: "ui-countbadge",
            {children}
            if count > 0 {
                span { class: "ui-countbadge__dot", "aria-label": "{count} unread", "{label}" }
            }
        }
    }
}

/// "0".."9" or "9+" (pure).
pub fn count_label(count: u32, max: u32) -> String {
    if count > max {
        format!("{max}+")
    } else {
        count.to_string()
    }
}

pub(crate) const CSS: &str = ".ui-countbadge{position:relative;display:inline-flex}.ui-countbadge__dot{position:absolute;top:-2px;right:-2px;min-width:16px;height:16px;padding:0 var(--space-xs);border-radius:var(--radius-full);background:var(--c-danger);color:var(--c-bg);font:var(--type-micro);font-weight:700;line-height:16px;text-align:center;pointer-events:none}";

#[cfg(test)]
mod tests {
    use super::*;

    /// `.ui-count` belongs to the count-up numbers, whose `::before` prints a
    /// counter: sharing the name put a stray "0" beside the bell.
    #[test]
    fn class_is_not_the_count_up_one() {
        assert!(!CSS.contains(".ui-count{") && !CSS.contains(".ui-count_"));
    }

    #[test]
    fn label_caps_at_max() {
        assert_eq!(count_label(0, 9), "0");
        assert_eq!(count_label(9, 9), "9");
        assert_eq!(count_label(10, 9), "9+");
    }
}
