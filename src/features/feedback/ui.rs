//! The Report a problem screen (`/feedback`).

use dioxus::prelude::*;

use super::logic::{platform, validate, Errors, Kind, BODY_MAX};
use super::service::{message, submit};
use crate::features::account::state::use_account;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Banner, Button, EmptyState, IconName, Stack, Text, TextField, TextVariant,
};
use crate::ui::theme::{Space, Tone};

#[component]
pub fn FeedbackScreen() -> Element {
    let account = use_account();
    let mut kind = use_signal(|| Kind::Bug);
    let mut title = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut contact = use_signal(String::new);
    let mut errors = use_signal(Errors::default);
    let mut failed = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut sent = use_signal(|| false);

    let send = move |_| {
        if busy() {
            return;
        }
        let report = match validate(kind(), &title.peek(), &body.peek(), &contact.peek()) {
            Ok(r) => r,
            Err(e) => {
                errors.set(e);
                return;
            }
        };
        errors.set(Errors::default());
        failed.set(None);
        busy.set(true);
        spawn(async move {
            match submit(account, &report).await {
                Ok(()) => sent.set(true),
                Err(e) => failed.set(Some(message(&e))),
            }
            busy.set(false);
        });
    };

    let content = if sent() {
        rsx! {
            EmptyState {
                icon: IconName::Check,
                title: "Thanks, it's sent",
                message: "It becomes an issue on opennet's GitHub page within a few hours, where you can follow the fix. Fixes come with the next update.",
                action_label: "Done",
                on_action: move |()| { navigator().go_back(); },
            }
        }
    } else {
        let count = body.read().chars().count();
        let version = env!("CARGO_PKG_VERSION");
        let plat = platform();
        rsx! {
            Stack { gap: Space::Lg,
                Text { variant: TextVariant::Body,
                    "Something broken, or an idea? Your report becomes a public issue on opennet's GitHub page, so everyone can see it and follow the fix. You don't need a GitHub account."
                }
                Stack { gap: Space::Xs,
                    Text { "What is it?" }
                    div { class: "ui-segmented", role: "radiogroup", "aria-label": "What is it?",
                        for k in Kind::ALL {
                            button {
                                key: "{k.key()}",
                                r#type: "button",
                                role: "radio",
                                "aria-checked": if kind() == k { "true" } else { "false" },
                                class: if kind() == k { "ui-segmented__item ui-segmented__item--on" } else { "ui-segmented__item" },
                                onclick: move |_| kind.set(k),
                                span { "{k.label()}" }
                            }
                        }
                    }
                }
                TextField {
                    label: "Title",
                    placeholder: if kind() == Kind::Idea { "Show bus timings".to_owned() } else { "Map is blank after login".to_owned() },
                    value: title(),
                    error: errors().title.map(str::to_owned),
                    disabled: busy(),
                    oninput: move |v: String| title.set(v),
                }
                label { class: "ui-field",
                    span { class: "ui-field__label", "Details" }
                    span {
                        class: if errors().body.is_some() { "ui-field__box ui-field__box--invalid" } else { "ui-field__box" },
                        style: "align-items:stretch;padding:var(--space-sm) var(--space-md)",
                        textarea {
                            class: "ui-field__input",
                            style: "height:auto;min-height:150px;resize:vertical;font:inherit;line-height:1.4",
                            placeholder: if kind() == Kind::Bug {
                                "What did you do, what happened, and what did you expect?"
                            } else {
                                "Tell us more"
                            },
                            maxlength: "{BODY_MAX}",
                            value: body(),
                            disabled: busy(),
                            oninput: move |e| body.set(e.value()),
                        }
                    }
                    if let Some(e) = errors().body {
                        span { class: "ui-field__error", role: "alert", "{e}" }
                    } else {
                        span { class: "ui-field__helper", "{count} / {BODY_MAX}" }
                    }
                }
                TextField {
                    label: "How can we reach you? (optional, kept private)",
                    placeholder: "Email or Instagram, if you'd like a reply",
                    value: contact(),
                    error: errors().contact.map(str::to_owned),
                    disabled: busy(),
                    oninput: move |v: String| contact.set(v),
                }
                Text { variant: TextVariant::Caption, muted: true,
                    "Also sent: app version {version} and {plat}. Nothing else: no register number, no marks. The title and details are public; don't write your name, password or date of birth there."
                }
                if let Some(e) = failed() {
                    Banner { tone: Tone::Danger, message: e }
                }
                Button {
                    label: if busy() { "Sending…" } else { "Send" },
                    icon: IconName::Check,
                    full_width: true,
                    loading: busy(),
                    onclick: send,
                }
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Report a problem", back: true } },
            {content}
        }
    }
}
