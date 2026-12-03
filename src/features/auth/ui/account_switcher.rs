//! The profile button's sheet: switch between signed-in accounts, add one,
//! or open the active account's profile.

use dioxus::prelude::*;

use crate::features::auth::use_auth;
use crate::ui::layout::{use_toast, Route};
use crate::ui::primitives::{Button, ButtonVariant, Card, IconName, ListRow, Sheet, Stack};
use crate::ui::theme::{Space, Tone};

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

/// Lists accounts (active one marked), "Add account" and "View profile".
#[component]
pub fn AccountSheet(open: bool, on_close: EventHandler<()>) -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let active = auth.active_id();
    let accounts = auth.accounts();

    let rows = accounts.into_iter().map(|account| {
        let current = account.id == active;
        let id = account.id.clone();
        let subtitle = if account.name.is_some() {
            account.reg_no.clone()
        } else {
            "Name appears after the first sync".to_string()
        };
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
                    if let Err(e) = auth.switch_to(&id) {
                        toast.show(format!("Couldn't switch account: {e}"), Tone::Danger);
                    }
                },
            }
        }
    });

    rsx! {
        Sheet { open, on_close, title: "Accounts",
            Stack { gap: Space::Md,
                Card { padded: false, {rows} }
                Card { padded: false,
                    ListRow {
                        title: "Add account",
                        subtitle: "Sign in with another register number",
                        leading: IconName::Plus,
                        onclick: move |_| {
                            on_close.call(());
                            if let Err(e) = auth.add_account() {
                                toast.show(format!("Couldn't add an account: {e}"), Tone::Danger);
                            }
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
