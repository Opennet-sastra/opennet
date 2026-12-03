//! Settings → Account: the Sign out row and its confirmation.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::ui::layout::{use_toast, Route};
use crate::ui::primitives::{Card, ConfirmDialog, IconName, ListRow, Section};
use crate::ui::theme::Tone;

/// "Sign out" wipes this account's local data and stored password, then
/// shows the next signed-in account, or Login when none is left.
#[component]
pub fn SignOutSection() -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let mut confirming = use_signal(|| false);
    let mut busy = use_signal(|| false);
    rsx! {
        Section { title: "Account",
            Card { padded: false,
                ListRow {
                    title: "Sign out",
                    subtitle: "Removes your data and saved password from this device.",
                    leading: IconName::User,
                    onclick: move |_| confirming.set(true),
                }
            }
        }
        ConfirmDialog {
            open: confirming(),
            title: "Sign out?",
            message: "This account's cached portal data and saved password will be deleted from this device. Other accounts stay signed in.",
            confirm_label: "Sign out",
            destructive: true,
            busy: busy(),
            on_cancel: move |()| confirming.set(false),
            on_confirm: move |()| {
                busy.set(true);
                spawn(async move {
                    match auth.sign_out().await {
                        Ok(()) if auth.logged_in() => {
                            navigator().replace(Route::Home {});
                        }
                        Ok(()) => {
                            navigator().replace(Route::Login {});
                        }
                        Err(e) => toast.show(e, Tone::Danger),
                    }
                    busy.set(false);
                    confirming.set(false);
                });
            },
        }
    }
}
