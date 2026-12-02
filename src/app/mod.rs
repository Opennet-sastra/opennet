//! App root: shared services and state, first loads, and the page layout.
//!
//! - `state`: `AppState`, the signals every screen reads.
//! - `nav`: `Tab` (every screen) and the navigation panels.
//! - `content`: maps the current `Tab` to a feature's view.
//! - `header`: title bar, logout, status lines.
//! - `public_data`: loading the public-website data.
//!
//! Features live in `crate::features`; shared UI in `crate::ui`.

mod content;
mod header;
mod nav;
mod public_data;
mod state;

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

pub use nav::Tab;
pub use state::AppState;

use crate::features::auth::{self, service::CaptchaReason, LoginPanel};
use content::Content;
use header::{Header, PublicStatus, StatusBar};
use nav::{PrivateNav, PublicNav};

#[component]
pub fn App() -> Element {
    let svc = use_context_provider(SyncService::default);
    let app = state::use_app_provider();
    let auth = auth::use_auth_provider();

    // First loads, once: public data and a captcha for the login form.
    use_hook(|| {
        spawn(public_data::load_public(svc.clone(), app, false));
        spawn(auth::service::fetch_captcha(
            svc.clone(),
            auth,
            app,
            CaptchaReason::Initial,
        ));
    });

    let logged_in = (app.logged_in)();
    rsx! {
        div {
            style: "font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; \
                    background: #f1f5f9; min-height: 100vh; padding: 12px; color: #1e293b; box-sizing: border-box;",
            Header {}
            StatusBar {}
            PublicNav {}
            if logged_in {
                PrivateNav {}
                Content {}
            } else {
                // Login and the public page side by side (stacked on phones).
                div {
                    style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 320px), 1fr)); \
                            gap: 14px; align-items: start;",
                    LoginPanel {}
                    Content {}
                }
            }
            PublicStatus {}
        }
    }
}
