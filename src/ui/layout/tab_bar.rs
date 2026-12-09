//! Bottom navigation bar.

use super::app_tab::AppTab;
use crate::ui::primitives::Icon;
use dioxus::prelude::*;

/// Bottom bar on `surface` with a top hairline border; height 60px +
/// bottom safe-area inset. Sits in flow under the routed screen.
/// - `tabs`: visible tabs (from `TabVisibility::visible_tabs`).
/// - `active`: highlighted tab (from `Route::tab`).
/// - `onselect(tab)`: navigate to `tab.root()`; re-selecting the active tab
///   pops that tab back to its root (and scrolls to top).
#[component]
pub fn TabBar(
    tabs: Vec<AppTab>,
    active: Option<AppTab>,
    onselect: EventHandler<AppTab>,
) -> Element {
    rsx! {
        nav { class: "ui-tabbar", role: "tablist",
            for tab in tabs {
                TabBarItem { key: "{tab:?}", tab, active: active == Some(tab), onselect }
            }
        }
    }
}

/// One tab: icon + caption inside a pill; active = filled primary pill,
/// on-primary text and a short scale pop (CSS, disabled under reduced motion).
#[component]
fn TabBarItem(tab: AppTab, active: bool, onselect: EventHandler<AppTab>) -> Element {
    let class = if active {
        "ui-tabbar__item ui-tabbar__item--active"
    } else {
        "ui-tabbar__item"
    };
    rsx! {
        button {
            class,
            r#type: "button",
            role: "tab",
            "aria-selected": if active { "true" } else { "false" },
            onclick: move |_| onselect.call(tab),
            span { class: "ui-tabbar__pill",
                Icon { name: tab.icon(), size: 22 }
                span { class: "ui-tabbar__label", "{tab.label()}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-tabbar{flex:none;display:flex;background:var(--c-surface);border-top:1px solid var(--c-border);padding:0 var(--safe-right) var(--safe-bottom) var(--safe-left);position:relative;z-index:3}\
.ui-tabbar__item{flex:1;min-width:0;height:var(--m-tab-bar-h);min-height:44px;display:flex;align-items:center;justify-content:center;color:var(--c-text);transition:color 180ms ease}\
.ui-tabbar__pill{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px;min-width:44px;min-height:48px;max-width:100%;padding:4px var(--space-sm);box-sizing:border-box;border-radius:var(--radius-full);transition:background 220ms ease,transform 220ms cubic-bezier(.3,1.6,.5,1)}\
.ui-tabbar__item:active .ui-tabbar__pill{transform:scale(0.94)}\
.ui-tabbar__item--active{color:var(--c-on-primary)}\
.ui-tabbar__item--active .ui-tabbar__pill{background:var(--c-primary);animation:ui-tab-pop 260ms cubic-bezier(.3,1.6,.5,1)}\
.ui-tabbar__label{font-size:var(--fs-xs);font-weight:600;line-height:1;letter-spacing:0.01em;white-space:nowrap}\
@keyframes ui-tab-pop{0%{transform:scale(0.9)}100%{transform:scale(1)}}";
