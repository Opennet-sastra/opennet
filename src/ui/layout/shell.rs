//! Router layout wrapping every in-app route.

use dioxus::prelude::*;

use super::app_tab::{AppTab, TabVisibility};
use super::offline_banner::{use_online, OfflineBanner};
use super::route::Route;
use super::tab_bar::TabBar;
use super::toast_host::ToastHost;

/// Smoothly scrolls the visible screen body back to the top.
fn scroll_to_top() {
    document::eval(
        "document.querySelector('.ui-screen__body')?.scrollTo({top:0,behavior:'smooth'})",
    );
}

/// Persistent chrome around `Outlet::<Route>`:
/// - `OfflineBanner` at the top (only when offline).
/// - the routed screen.
/// - `TabBar` at the bottom, shown only on tab-root routes.
/// - `ToastHost` overlay.
///
/// Not wired yet (each lands with the feature that needs it): the redirect to
/// `Route::Login` when no session exists, Android back via
/// `back_nav::resolve_back`, and foreground `RefreshRegistry::refresh_all`.
#[component]
pub fn AppShell() -> Element {
    let route = use_route::<Route>();
    let online = use_online();
    // Until portal data is wired in, every tab is shown.
    let visibility = TabVisibility {
        has_attendance: true,
    };
    let is_root = route.is_tab_root();
    let active = route.tab();

    let onselect = move |tab: AppTab| {
        let nav = navigator();
        if Some(tab) != active {
            nav.replace(tab.root());
        } else if is_root {
            scroll_to_top();
        } else if nav.can_go_back() {
            nav.go_back();
        } else {
            nav.replace(tab.root());
        }
    };

    let mut class = String::from("ui-shell");
    if !is_root {
        class.push_str(" ui-shell--detail");
    }
    if !online() {
        class.push_str(" ui-shell--offline");
    }

    rsx! {
        div { class,
            OfflineBanner {}
            main { class: "ui-shell__main",
                Outlet::<Route> {}
                ToastHost {}
            }
            if is_root {
                TabBar { tabs: visibility.visible_tabs(), active, onselect }
            }
        }
    }
}

pub(crate) const CSS: &str =
    ".ui-shell{position:absolute;inset:0;display:flex;flex-direction:column;overflow:hidden}\
.ui-shell__main{flex:1;min-height:0;position:relative;display:flex;flex-direction:column}";
