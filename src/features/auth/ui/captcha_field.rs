//! Captcha image, reload button, text input and OCR debug line.

use dioxus::prelude::*;
use sastrakit_legacy::SyncService;

use super::field::FieldInput;
use crate::app::AppState;
use crate::features::auth::service::{fetch_captcha, CaptchaReason};
use crate::features::auth::AuthState;

#[component]
pub fn CaptchaField() -> Element {
    let auth = use_context::<AuthState>();
    let app = use_context::<AppState>();
    let svc = use_context::<SyncService>();
    let busy = (auth.busy)();

    let reload = move |_| {
        if !(auth.busy)() {
            spawn(fetch_captcha(svc.clone(), auth, app, CaptchaReason::Reload));
        }
    };

    rsx! {
        div { style: "margin-bottom: 13px;",
            label {
                style: "display: block; font-size: 0.82rem; font-weight: 600; margin-bottom: 7px;",
                "Captcha Verification"
            }
            if let Some(ch) = (auth.challenge)() {
                div { style: "display: flex; align-items: center; gap: 10px; margin-bottom: 9px; flex-wrap: wrap;",
                    img {
                        src: "{ch.data_uri}",
                        alt: "Captcha",
                        style: "height: 48px; max-width: 180px; object-fit: contain; \
                                border: 1px solid #cbd5e1; border-radius: 5px;",
                    }
                    button {
                        style: "background: #f1f5f9; border: 1px solid #cbd5e1; padding: 8px 11px; \
                                border-radius: 6px; cursor: pointer; font-size: 0.8rem;",
                        disabled: busy,
                        onclick: reload,
                        "↻ Reload"
                    }
                }
            } else {
                p { style: "font-size: 0.8rem; color: #64748b;", "Captcha image is loading..." }
            }
            FieldInput { kind: "text", placeholder: "Enter captcha", value: auth.captcha_input, disabled: busy }
            if !(auth.ocr_debug)().is_empty() {
                div {
                    style: "margin-top: 6px; padding: 6px 8px; background: #f8fafc; border: 1px solid #e2e8f0; \
                            border-radius: 4px; font-family: monospace; font-size: 0.75rem; color: #475569; \
                            word-break: break-word;",
                    "OCR: {auth.ocr_debug}"
                }
            }
        }
    }
}
