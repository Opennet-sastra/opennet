use dioxus::prelude::*;

use crate::features::account::ui::GoogleAccountRow;
use crate::features::auth::ui::{
    account_subtitle, ordered_accounts, start_add_account, switch_account,
};
use crate::features::auth::use_auth;
use crate::features::student_details::ProfileBody;
use crate::ui::layout::use_toast;
use crate::ui::primitives::{Card, Icon, IconName, ListRow, Section};
use crate::ui::theme::Tone;

/// The profile, as on the Profile screen (details and virtual ID card).
#[component]
pub fn ProfileSection() -> Element {
    rsx! { ProfileBody {} }
}

/// Signed-in portal accounts: the active one is checked, tapping another
/// switches to it, and "Add account" signs in one more. Same actions as the
/// profile button's sheet.
#[component]
pub fn PortalAccountsSection() -> Element {
    let auth = use_auth();
    let toast = use_toast();
    let active = auth.active_id();
    let accounts = ordered_accounts(auth);

    rsx! {
        Section { title: "Portal accounts",
            Card { padded: false,
                for account in accounts {
                    {
                        let current = account.id == active;
                        let id = account.id.clone();
                        rsx! {
                            ListRow {
                                key: "{account.id}",
                                title: account.label(),
                                subtitle: account_subtitle(&account),
                                initial: account.initial(),
                                trailing: current.then(|| rsx! {
                                    Icon { name: IconName::Check, tone: Tone::Success, label: "Current account" }
                                }),
                                chevron: false,
                                onclick: move |_| {
                                    if !current {
                                        switch_account(auth, toast, &id);
                                    }
                                },
                            }
                        }
                    }
                }
                ListRow {
                    title: "Add account",
                    subtitle: "Sign in with another register number",
                    leading: IconName::Plus,
                    onclick: move |_| start_add_account(auth, toast),
                }
            }
        }
    }
}

/// The Google account used for friends.
#[component]
pub fn GoogleSection() -> Element {
    rsx! {
        Section { title: "Google account",
            Card { padded: false, GoogleAccountRow {} }
        }
    }
}
