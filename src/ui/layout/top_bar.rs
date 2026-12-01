//! Screen header.

use dioxus::prelude::*;

use super::route::Route;
use crate::ui::primitives::{Button, ButtonVariant, IconName};

/// Pops the history, or (deep link / fresh start) goes to the parent tab root.
pub(crate) fn go_back() {
    let nav = navigator();
    if nav.can_go_back() {
        nav.go_back();
    } else {
        let route = router().current::<Route>();
        let target = route.tab().map_or(Route::Home {}, |t| t.root());
        nav.replace(target);
    }
}

/// Top bar, padded by the top safe-area inset. `Screen` keeps it fixed above
/// the scrolling body and gives it a surface + hairline once content scrolls.
/// - `title`: screen title (truncated to one line).
/// - `subtitle`: optional second line (e.g. "Updated 5 min ago").
/// - `back`: show a Back button that pops the router (detail screens).
/// - `leading`: custom left element; ignored when `back` is true.
/// - `actions`: right-aligned elements (icon-only `Button`s).
#[component]
pub fn TopBar(
    title: String,
    subtitle: Option<String>,
    #[props(default)] back: bool,
    leading: Option<Element>,
    actions: Option<Element>,
) -> Element {
    let class = if back {
        "ui-topbar ui-topbar--detail"
    } else {
        "ui-topbar"
    };
    rsx! {
        header { class,
            if back {
                div { class: "ui-topbar__leading",
                    Button {
                        icon: IconName::Back,
                        aria_label: "Back",
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| go_back(),
                    }
                }
            } else if let Some(l) = leading {
                div { class: "ui-topbar__leading", {l} }
            }
            div { class: "ui-topbar__titles",
                h1 { class: "ui-topbar__title", "{title}" }
                if let Some(s) = &subtitle {
                    p { class: "ui-topbar__subtitle", "{s}" }
                }
            }
            if let Some(a) = actions {
                div { class: "ui-topbar__actions", {a} }
            }
        }
    }
}

pub(crate) const CSS: &str = ".ui-topbar{display:flex;align-items:center;gap:var(--space-xs);min-height:var(--m-top-bar-h);padding:0 max(var(--space-sm),var(--safe-right)) 0 max(var(--space-lg),var(--safe-left))}\
.ui-topbar--detail{padding-left:max(var(--space-xs),var(--safe-left))}\
.ui-topbar__leading{flex:none;display:flex;align-items:center}\
.ui-topbar__titles{flex:1;min-width:0;display:flex;flex-direction:column;justify-content:center}\
.ui-topbar__title{margin:0;font-size:var(--fs-xl);font-weight:700;line-height:1.25;letter-spacing:-0.01em;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}\
.ui-topbar--detail .ui-topbar__title{font-size:var(--fs-lg);font-weight:600}\
.ui-topbar__subtitle{margin:0;font-size:var(--fs-sm);line-height:1.3;color:var(--c-text-secondary);white-space:nowrap;overflow:hidden;text-overflow:ellipsis}\
.ui-topbar__actions{flex:none;display:flex;align-items:center;gap:var(--space-xs)}";
