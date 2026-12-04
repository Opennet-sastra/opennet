//! Card with an always-visible summary and a collapsible detail area
//! (attendance course row, hour-wise day card, exam detail).

use crate::ui::primitives::{Card, Icon, IconName};
use dioxus::prelude::*;

/// - `summary`: collapsed content (tap target, `aria-expanded`).
/// - `children`: detail, mounted only while expanded.
/// - `expanded`: controlled state; `ontoggle` flips it. Uncontrolled when
///   `expanded` is `None` (internal signal).
/// - `chevron`: show a rotating chevron at the summary's right (default true).
#[component]
pub fn ExpandableCard(
    summary: Element,
    expanded: Option<bool>,
    ontoggle: Option<EventHandler<bool>>,
    #[props(default = true)] chevron: bool,
    children: Element,
) -> Element {
    let mut internal = use_signal(|| false);
    let open = expanded.unwrap_or_else(|| internal());
    let toggle = move |_| {
        let next = !open;
        if expanded.is_none() {
            internal.set(next);
        }
        if let Some(h) = &ontoggle {
            h.call(next);
        }
    };
    rsx! {
        Card { padded: false,
            div {
                class: "ui-xcard__summary ui-press",
                role: "button",
                "aria-expanded": if open { "true" } else { "false" },
                onclick: toggle,
                div { class: "ui-xcard__content", {summary} }
                if chevron {
                    span { class: if open { "ui-xcard__chev ui-xcard__chev--open" } else { "ui-xcard__chev" },
                        Icon { name: IconName::ChevronDown, size: 18 }
                    }
                }
            }
            if open {
                div { class: "ui-xcard__detail", {children} }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-xcard__summary{display:flex;align-items:center;gap:var(--space-md);padding:var(--space-lg);cursor:pointer}.ui-xcard__content{flex:1;min-width:0}.ui-xcard__chev{flex:none;color:var(--c-text-muted);transition:transform 200ms ease}.ui-xcard__chev--open{transform:rotate(180deg)}.ui-xcard__detail{padding:0 var(--space-lg) var(--space-lg)}";
