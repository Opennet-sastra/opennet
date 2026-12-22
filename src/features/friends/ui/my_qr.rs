//! My QR: what a friend scans to add me. It carries the register number and
//! date of birth of the portal account I chose for Friends (friends' phones
//! read my timetable from the parent portal with them).
//! While it is open, it checks every few seconds for friends who scanned it,
//! and makes a new QR once one has (each code works once).

use std::time::Duration;

use dioxus::prelude::*;

use super::FriendsStore;
use crate::features::account::state::{use_account, AccountState};
use crate::features::campus_map::presence::{display_code, invite_message};
use crate::features::friends::flow;
use crate::features::friends::identity::MeInFriends;
use crate::features::friends::qr;
use crate::features::friends::remote::{self, Invite};
use crate::features::share::{copy_to_clipboard, qr_svg, whatsapp_url};
use crate::ui::layout::use_toast;
use crate::ui::theme::{Space, Tone};
use crate::ui::{Banner, Button, ButtonVariant, IconName, Sheet, Stack, Text, TextVariant};

/// How often the open QR checks for friends who scanned it.
const POLL: Duration = Duration::from_secs(4);

/// Friends now on the server, for spotting a new one while the QR is up.
pub(super) async fn refresh_remote(account: AccountState, mut store: FriendsStore) -> usize {
    match remote::overview(account).await {
        Ok(list) => {
            let n = list.len();
            store.remote.set(list);
            store.remote_error.set(None);
            store.remote_loaded.set(true);
            n
        }
        Err(e) => {
            store.remote_error.set(Some(e.message()));
            store.remote.peek().len()
        }
    }
}

#[derive(Clone, PartialEq)]
enum Phase {
    Loading,
    Ready {
        text: String,
        invite: Option<Invite>,
    },
    Failed(String),
}

/// `on_change`: offered when there are several portal accounts.
#[component]
pub fn MyQrSheet(
    store: FriendsStore,
    me: MeInFriends,
    on_change: Option<EventHandler<()>>,
    on_close: EventHandler<()>,
) -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut phase = use_signal(|| Phase::Loading);
    // Bumped to make a new QR: 1 = first show (reuses a still-valid code),
    // more = after a friend used it or after an error (always a new code).
    let mut round = use_signal(|| 1u32);

    let (reg, dob) = (me.reg_no.clone(), me.dob);
    use_effect(move || {
        let fresh = round() > 1;
        let reg = reg.clone();
        phase.set(Phase::Loading);
        spawn(async move {
            phase.set(
                match flow::make_qr(account, store, &reg, dob, fresh).await {
                    Ok((q, invite)) => Phase::Ready {
                        text: qr::encode(&q),
                        invite,
                    },
                    Err(e) => Phase::Failed(e),
                },
            );
        });
    });

    // Friends who scanned it: their cards (timetable) and the new friendship.
    use_future(move || async move {
        if !account.signed_in() {
            return;
        }
        let mut known = refresh_remote(account, store).await;
        loop {
            tokio::time::sleep(POLL).await;
            for name in flow::collect_replies(account, store).await {
                toast.show(format!("{name} added you"), Tone::Success);
            }
            let now = refresh_remote(account, store).await;
            if now > known {
                round += 1;
            }
            known = now;
        }
    });

    let who = if me.name.is_empty() {
        me.reg_no.clone()
    } else {
        format!("{} · {}", me.name, me.reg_no)
    };
    let body = match phase() {
        Phase::Loading => rsx! {
            div { style: "height:min(248px,70vw);display:flex;align-items:center;justify-content:center",
                Text { variant: TextVariant::Caption, muted: true, "Making your QR…" }
            }
        },
        Phase::Failed(e) => rsx! {
            Banner {
                tone: Tone::Danger,
                message: e,
                action_label: "Try again",
                on_action: move |()| round += 1,
            }
        },
        Phase::Ready { text, invite } => rsx! {
            QrCard {
                text,
                invite,
                signed_in: account.signed_in(),
                on_new: move |()| round += 1,
            }
        },
    };

    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "My QR",
            footer: rsx! {
                Button {
                    label: "Done",
                    variant: ButtonVariant::Secondary,
                    full_width: true,
                    onclick: move |_| on_close.call(()),
                }
            },
            Stack { gap: Space::Md,
                div { style: "display:flex;align-items:center;gap:var(--space-sm)",
                    div { style: "flex:1;min-width:0",
                        Text { variant: TextVariant::Caption, muted: true, "As {who}" }
                    }
                    if let Some(change) = on_change {
                        Button {
                            label: "Change",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| change.call(()),
                        }
                    }
                }
                {body}
            }
        }
    }
}

/// The QR itself, what it does, and the code for friends who are far away.
#[component]
fn QrCard(
    text: String,
    invite: Option<Invite>,
    signed_in: bool,
    on_new: EventHandler<()>,
) -> Element {
    let toast = use_toast();
    let svg = qr_svg(&text);
    rsx! {
        if let Some(svg) = svg {
            div {
                class: "ui-qr",
                style: "--qr:248px",
                dangerous_inner_html: "{svg}",
            }
        }
        Text { variant: TextVariant::Body,
            if signed_in {
                "Your friend opens Friends → Scan QR in opennet. You'll see each other on the map and in timetables."
            } else {
                "Your friend opens Friends → Scan QR in opennet to see your timetable. Sign in with Google to also be friends on the map."
            }
        }
        Text { variant: TextVariant::Caption, muted: true,
            "It has your register number and date of birth: show it only to friends. Each QR works once; a new one appears after it is used."
        }
        if invite.is_some() {
            Button {
                label: "Friend says it's used? Make a new QR",
                icon: IconName::Refresh,
                variant: ButtonVariant::Ghost,
                full_width: true,
                onclick: move |_| on_new.call(()),
            }
        }
        if let Some(i) = invite {
            Stack { gap: Space::Xs,
                Text { variant: TextVariant::Label, muted: true, "Far away? Send this code (map only)" }
                Text { variant: TextVariant::Heading, "{display_code(&i.code)}" }
                div { style: "display:flex;gap:var(--space-sm)",
                    Button {
                        label: "WhatsApp",
                        icon: IconName::Share,
                        variant: ButtonVariant::Secondary,
                        onclick: {
                            let url = whatsapp_url(&invite_message(&i.code));
                            move |_| {
                                if webbrowser::open(&url).is_err() {
                                    toast.show("Couldn't open WhatsApp", Tone::Danger);
                                }
                            }
                        },
                    }
                    Button {
                        label: "Copy",
                        icon: IconName::FileText,
                        variant: ButtonVariant::Ghost,
                        onclick: {
                            let msg = invite_message(&i.code);
                            move |_| {
                                copy_to_clipboard(&msg);
                                toast.show("Copied. Paste it in any chat.", Tone::Success);
                            }
                        },
                    }
                }
            }
        }
    }
}
