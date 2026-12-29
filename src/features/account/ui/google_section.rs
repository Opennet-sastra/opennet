//! Settings rows for the Google account: who is signed in (or a sign-in
//! row) under Account, then "Sign out of Google" and "Delete opennet account"
//! at the bottom of Settings.

use dioxus::prelude::*;

use crate::features::account::use_account;
use crate::ui::layout::use_toast;
use crate::ui::primitives::{ConfirmDialog, IconName, ListRow};
use crate::ui::theme::Tone;

/// The signed-in Google account, or a row that signs in. Shows the friends
/// profile check only when it failed.
#[component]
pub fn GoogleAccountRow() -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut busy = use_signal(|| false);
    let Some(user) = account.user() else {
        return rsx! {
            ListRow {
                title: if busy() { "Waiting for Google…" } else { "Sign in with Google" },
                subtitle: "For friends on the campus map",
                leading: IconName::Users,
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
        };
    };
    let subtitle = account
        .profile_error()
        .unwrap_or_else(|| user.email.clone());
    rsx! {
        ListRow {
            title: user.name.clone(),
            subtitle,
            leading: IconName::Users,
            value: "Google",
        }
    }
}

/// "Sign out of Google" (confirmed); nothing when not signed in.
#[component]
pub fn GoogleSignOutRow() -> Element {
    let account = use_account();
    let mut busy = use_signal(|| false);
    let mut confirming = use_signal(|| false);
    if account.user().is_none() {
        return rsx! {};
    }
    rsx! {
        ListRow {
            title: "Sign out of Google",
            subtitle: "Friends will no longer see you",
            leading: IconName::Users,
            onclick: move |_| confirming.set(true),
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

/// "Delete opennet account" (confirmed): everything our servers keep about
/// me. Google Play requires it in the app. Nothing when not signed in.
#[component]
pub fn DeleteAccountRow() -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut busy = use_signal(|| false);
    let mut confirming = use_signal(|| false);
    if account.user().is_none() {
        return rsx! {};
    }
    rsx! {
        ListRow {
            title: "Delete opennet account",
            subtitle: "Your Google profile, friends and location on our servers",
            leading: IconName::Close,
            onclick: move |_| confirming.set(true),
        }
        ConfirmDialog {
            open: confirming(),
            title: "Delete your account?",
            message: "This deletes your name, photo, friends, requests and last location from our servers. It can't be undone. Your portal data stays on this phone.",
            confirm_label: "Delete account",
            destructive: true,
            busy: busy(),
            on_cancel: move |()| confirming.set(false),
            on_confirm: move |()| {
                busy.set(true);
                spawn(async move {
                    match account.delete_account().await {
                        Ok(()) => toast.show("Your opennet account is deleted.", Tone::Success),
                        Err(e) => toast.show(e, Tone::Danger),
                    }
                    busy.set(false);
                    confirming.set(false);
                });
            },
        }
    }
}
