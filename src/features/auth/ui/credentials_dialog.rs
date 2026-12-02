//! The only modal in the auth flow: the stored password stopped working.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::ui::layout::{use_toast, Route};
use crate::ui::primitives::ConfirmDialog;
use crate::ui::theme::Tone;

/// Mandatory dialog with a single **Log out** button (docs/features/auth.md,
/// "Hard failure after login"). Rendered by the shell.
#[component]
pub fn CredentialsDialog() -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let mut busy = use_signal(|| false);
    rsx! {
        ConfirmDialog {
            open: auth.credentials_invalid(),
            title: "Please sign in again",
            message: "Your portal password seems to have changed. Log out and sign in with the new one.",
            confirm_label: "Log out",
            dismissible: false,
            hide_cancel: true,
            busy: busy(),
            on_cancel: move |()| {},
            on_confirm: move |()| {
                busy.set(true);
                spawn(async move {
                    match auth.sign_out().await {
                        Ok(()) => { navigator().replace(Route::Login {}); }
                        Err(e) => toast.show(e, Tone::Danger),
                    }
                    busy.set(false);
                });
            },
        }
    }
}
