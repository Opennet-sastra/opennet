//! Settings → Google account: who is signed in, the Supabase profile check,
//! and sign in / sign out.

use dioxus::prelude::*;

use crate::features::account::use_account;
use crate::ui::layout::use_toast;
use crate::ui::primitives::{Card, ConfirmDialog, IconName, ListRow, Section};
use crate::ui::theme::Tone;

#[component]
pub fn GoogleAccountSection() -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut busy = use_signal(|| false);
    let mut confirming = use_signal(|| false);

    let Some(user) = account.user() else {
        return rsx! {
            Section { title: "Google account",
                Card { padded: false,
                    ListRow {
                        title: if busy() { "Waiting for Google…" } else { "Sign in with Google" },
                        subtitle: "Needed for friends on the campus map.",
                        leading: IconName::User,
                        disabled: busy(),
                        onclick: move |_| {
                            busy.set(true);
                            spawn(async move {
                                if let Err(e) = account.sign_in().await {
                                    toast.show(e, Tone::Danger);
                                }
                                busy.set(false);
                            });
                        },
                    }
                }
            }
        };
    };

    let profile_value = match (account.profile(), account.profile_error()) {
        (Some(p), _) => format!("{} ✓", p.display_name),
        (None, Some(e)) => e,
        (None, None) => "Checking…".to_owned(),
    };
    rsx! {
        Section { title: "Google account",
            Card { padded: false,
                ListRow { title: user.name.clone(), subtitle: user.email.clone(), leading: IconName::User }
                ListRow { title: "Supabase profile", value: profile_value }
                ListRow {
                    title: "Sign out of Google",
                    subtitle: "Friends will no longer see you.",
                    onclick: move |_| confirming.set(true),
                }
            }
        }
        ConfirmDialog {
            open: confirming(),
            title: "Sign out of Google?",
            message: "Your portal data stays. You can sign in again any time.",
            confirm_label: "Sign out",
            destructive: true,
            busy: busy(),
            on_cancel: move |()| confirming.set(false),
            on_confirm: move |()| {
                busy.set(true);
                spawn(async move {
                    account.sign_out().await;
                    busy.set(false);
                    confirming.set(false);
                });
            },
        }
    }
}
