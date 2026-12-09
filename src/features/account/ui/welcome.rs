//! First screen: continue with Google. Shown until the app has a Google
//! account (or the user skips it for this run).

use dioxus::prelude::*;

use crate::features::account::use_account;
use crate::features::auth::logic::session_redirect;
use crate::features::auth::ui::RedirectTo;
use crate::features::auth::use_auth;
use crate::ui::layout::{Route, Screen};
use crate::ui::primitives::{Align, Banner, Button, ButtonVariant, Stack, Text, TextVariant};
use crate::ui::theme::{Space, Tone};

/// "Continue with Google" opens Google's account sheet (Android) or the
/// browser; the screen waits until it
/// comes back (or Cancel). Then the redirect moves on to the portal
/// login, or Home when that is already signed in.
#[component]
pub fn Welcome() -> Element {
    let account = use_account();
    let auth = use_auth();
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    // Bumped by Cancel, so a sign-in that finishes later is ignored.
    let mut attempt = use_signal(|| 0u32);

    if let Some(to) = session_redirect(
        &Route::Welcome {},
        account.passed_welcome(),
        auth.logged_in(),
    ) {
        return rsx! { RedirectTo { to } };
    }

    let start = move |_| {
        busy.set(true);
        error.set(None);
        let mine = attempt() + 1;
        attempt.set(mine);
        spawn(async move {
            let result = account.sign_in().await;
            if attempt() != mine {
                return;
            }
            if let Err(e) = result {
                error.set(Some(e));
            }
            busy.set(false);
        });
    };

    rsx! {
        Screen {
            Stack { gap: Space::Xl,
                Stack { gap: Space::Xs,
                    Text { variant: TextVariant::Title, "Welcome to opennet" }
                    Text { variant: TextVariant::Caption,
                        "Sign in with Google so your friends can find you on the campus map. "
                        "Your student portal login stays on this device."
                    }
                }
                if let Some(message) = error() {
                    Banner { tone: Tone::Danger, message }
                }
                Stack { gap: Space::Sm, align: Align::Center,
                    Button {
                        label: if busy() { "Waiting for Google…" } else { "Continue with Google" },
                        full_width: true,
                        loading: busy(),
                        disabled: busy(),
                        onclick: start,
                    }
                    if busy() {
                        Text { variant: TextVariant::Caption,
                            "Pick your Google account. If a browser opens instead, finish there and come back."
                        }
                        Button {
                            label: "Cancel",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| {
                                attempt += 1;
                                busy.set(false);
                            },
                        }
                    } else {
                        Button {
                            label: "Skip for now",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| account.skip(),
                        }
                    }
                }
            }
        }
    }
}
