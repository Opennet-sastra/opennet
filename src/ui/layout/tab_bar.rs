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

/// One tab: icon + caption. The open tab has no pill or line: its icon and
/// caption take the accent colour, and the icon springs up a little and
/// stays raised (cubic fallback where `linear()` is unsupported).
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
                span { class: "ui-tabbar__label ui-fit", "{tab.label()}" }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-tabbar{flex:none;display:flex;background:var(--c-surface);border-top:1px solid var(--c-border);padding:0 var(--safe-right) var(--safe-bottom) var(--safe-left);position:relative;z-index:3}\
.ui-tabbar__item{position:relative;flex:1;min-width:0;height:var(--m-tab-bar-h);min-height:44px;display:flex;align-items:center;justify-content:center;color:var(--c-text-secondary);transition:color 300ms var(--ease-std)}\
.ui-tabbar__pill{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--space-xxs);min-width:44px;min-height:48px;max-width:100%;padding:var(--space-xs);box-sizing:border-box;border-radius:var(--radius-full);transition:transform 160ms var(--ease-std)}\
.ui-tabbar__item:active .ui-tabbar__pill{transform:scale(0.9)}\
.ui-tabbar__item--active{color:var(--c-accent)}\
.ui-tabbar__pill .ui-icon{transition:transform 520ms var(--ease-out);transition-timing-function:linear(0,.22 6%,.85 16%,1.4 27%,1.55 34%,1.4 43%,1.05 56%,.88 66%,.94 77%,1.03 89%,1)}\
.ui-tabbar__item--active .ui-icon{transform:translateY(-2px) scale(1.18)}\
.ui-tabbar__label{font:var(--type-micro);font-size:calc(var(--fs-xs) * var(--fit,1));line-height:1.1;letter-spacing:0}";
