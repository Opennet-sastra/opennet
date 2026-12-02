//! App header (title, sync indicator, logout) and the status lines.

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

use super::AppState;
use crate::features::auth::{service::logout, AuthState};

#[component]
pub fn Header() -> Element {
    let app = use_context::<AppState>();
    let auth = use_context::<AuthState>();
    let svc = use_context::<SyncService>();
    rsx! {
        div {
            style: "background: #172f68; color: white; padding: 16px 20px; border-radius: 10px; display: flex; \
                    justify-content: space-between; align-items: center; flex-wrap: wrap; gap: 12px; margin-bottom: 14px;",
            div {
                h1 { style: "font-size: 1.35rem; margin: 0; font-weight: 750;", "NUTS" }
                p { style: "font-size: 0.78rem; color: #bfdbfe; margin: 4px 0 0 0;", "SASTRA Student Portal" }
            }
            div { style: "display: flex; align-items: center; gap: 10px;",
                if (app.public_loading)() {
                    span { style: "font-size: 0.8rem; color: #bfdbfe;", "↻ Syncing..." }
                }
                if (app.logged_in)() {
                    div {
                        style: "background: #1e40af; padding: 6px 10px; border-radius: 6px; font-size: 0.8rem;",
                        "Student"
                    }
                    button {
                        style: "background: #dc2626; color: white; border: none; padding: 8px 14px; \
                                border-radius: 6px; font-weight: 600; cursor: pointer;",
                        onclick: move |_| logout(&svc, auth, app),
                        "Logout"
                    }
                }
            }
        }
    }
}

/// Login/sync progress and errors, under the header.
#[component]
pub fn StatusBar() -> Element {
    let app = use_context::<AppState>();
    rsx! {
        div {
            style: "background: white; border: 1px solid #e2e8f0; padding: 9px 13px; border-radius: 7px; \
                    font-size: 0.82rem; margin-bottom: 14px; color: #475569;",
            "{app.status}"
        }
    }
}

/// Public data load status, at the bottom of the page.
#[component]
pub fn PublicStatus() -> Element {
    let app = use_context::<AppState>();
    rsx! {
        div {
            style: "font-size: 0.72rem; color: #94a3b8; text-align: center; padding: 14px 0 4px 0;",
            "{app.public_status}"
        }
    }
}
