//! The profile button's sheet: switch between signed-in accounts, add one,
//! or open the active account's profile.

use dioxus::prelude::*;

use crate::features::auth::accounts::AccountEntry;
use crate::features::auth::state::AuthState;
use crate::features::auth::use_auth;
use crate::ui::layout::{use_toast, Route, ToastHandle};
use crate::ui::primitives::{Button, ButtonVariant, Card, IconName, ListRow, Sheet, Stack};
use crate::ui::theme::{Space, Tone};

/// Signed-in accounts, the active one first and the rest in saved order.
pub fn ordered_accounts(auth: AuthState) -> Vec<AccountEntry> {
    let active = auth.active_id();
    let mut accounts = auth.accounts();
    // Stable sort: the current account first, the rest in saved order.
    accounts.sort_by_key(|a| a.id != active);
    accounts
}

/// Row subtitle for an account: its register number once a name is known.
pub fn account_subtitle(account: &AccountEntry) -> String {
    if account.name.is_some() {
        account.reg_no.clone()
    } else {
        "Name appears after the first sync".to_string()
    }
}

/// Switches to another signed-in account; a failure is shown as a toast.
pub fn switch_account(auth: AuthState, toast: ToastHandle, id: &str) {
    if let Err(e) = auth.switch_to(id) {
        toast.show(format!("Couldn't switch account: {e}"), Tone::Danger);
    }
}

/// Starts signing in another account; a failure is shown as a toast.
pub fn start_add_account(auth: AuthState, toast: ToastHandle) {
    if let Err(e) = auth.add_account() {
        toast.show(format!("Couldn't add an account: {e}"), Tone::Danger);
    }
}

/// Round profile button for a top bar. Render [`AccountSheet`] in the screen
/// body (not inside the header, whose stacking context would trap it).
#[component]
pub fn ProfileButton(on_open: EventHandler<()>) -> Element {
    rsx! {
        Button {
            icon: IconName::User,
            aria_label: "Accounts and profile",
            variant: ButtonVariant::Ghost,
            onclick: move |_| on_open.call(()),
        }
    }
}

/// Lists accounts (active one first and marked), "Add account" and "View
/// profile". Any number of accounts fits: the list scrolls inside a capped
/// area (about five rows) while the two actions stay in view below it.
#[component]
pub fn AccountSheet(open: bool, on_close: EventHandler<()>) -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let active = auth.active_id();
    let accounts = ordered_accounts(auth);
    let count = accounts.len();

    let rows = accounts.into_iter().map(|account| {
        let current = account.id == active;
        let id = account.id.clone();
        let subtitle = account_subtitle(&account);
        rsx! {
            ListRow {
                key: "{account.id}",
                title: account.label(),
                subtitle,
                initial: account.initial(),
                value: current.then(|| "Current".to_string()),
                status_tone: current.then_some(Tone::Success),
                chevron: false,
                onclick: move |_| {
                    if current {
                        on_close.call(());
                        return;
                    }
                    on_close.call(());
                    switch_account(auth, toast, &id);
                },
            }
        }
    });

    rsx! {
        Sheet { open, on_close, title: if count > 1 { format!("Accounts ({count})") } else { "Accounts".to_string() },
            Stack { gap: Space::Md,
                Card { padded: false,
                    div { style: "max-height:min(46vh, 340px);overflow-y:auto;overscroll-behavior:contain;-webkit-overflow-scrolling:touch",
                        {rows}
                    }
                }
                Card { padded: false,
                    ListRow {
                        title: "Add account",
                        subtitle: "Sign in with another register number",
                        leading: IconName::Plus,
                        onclick: move |_| {
                            on_close.call(());
                            start_add_account(auth, toast);
                        },
                    }
                    ListRow {
                        title: "View profile",
                        leading: IconName::User,
                        onclick: move |_| {
                            on_close.call(());
                            navigator().push(Route::Profile {});
                        },
                    }
                }
            }
        }
    }
}
