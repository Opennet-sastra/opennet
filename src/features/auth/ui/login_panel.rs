//! The login card: register number, password, captcha and "Sign In".

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

use super::captcha_field::CaptchaField;
use super::field::Field;
use crate::app::AppState;
use crate::features::auth::{service, AuthState};

#[component]
pub fn LoginPanel() -> Element {
    let auth = use_context::<AuthState>();
    let app = use_context::<AppState>();
    let svc = use_context::<SyncService>();
    let busy = (auth.busy)();
    let opacity = if busy { 0.65 } else { 1.0 };

    let on_login = move |_| {
        if !(auth.busy)() {
            spawn(service::login(svc.clone(), auth, app));
        }
    };

    rsx! {
        div {
            style: "background: white; padding: 18px; border-radius: 9px; \
                    border: 1px solid #e2e8f0; box-shadow: 0 1px 3px rgba(0,0,0,0.04);",
            h2 { style: "font-size: 1.1rem; margin: 0 0 5px 0; color: #1e3a8a;", "Student Login" }
            p {
                style: "font-size: 0.8rem; color: #64748b; margin: 0 0 18px 0;",
                "Sign in to access your personal academic records."
            }
            Field {
                label: "Register Number",
                kind: "text",
                placeholder: "Enter register number",
                value: auth.reg_no,
                disabled: busy,
            }
            Field {
                label: "Password",
                kind: "password",
                placeholder: "Enter portal password",
                value: auth.password,
                disabled: busy,
            }
            CaptchaField {}
            button {
                style: "width: 100%; background: #2563eb; color: white; padding: 12px; border: none; \
                        border-radius: 6px; font-size: 0.92rem; font-weight: 700; cursor: pointer; \
                        margin-top: 5px; opacity: {opacity};",
                disabled: busy || (auth.challenge)().is_none(),
                onclick: on_login,
                if busy { "Please wait..." } else { "Sign In" }
            }
            p {
                style: "font-size: 0.72rem; color: #94a3b8; margin: 12px 0 0 0; text-align: center;",
                "Your credentials are used to authenticate with the student portal."
            }
        }
    }
}
