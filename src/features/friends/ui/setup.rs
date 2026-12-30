//! Before the first QR or scan: which portal account is me (asked only when
//! there are several; changeable later) and its date of birth, accepted by
//! the parent portal. Usually the DOB is already there from Student details.

use dioxus::prelude::*;

use crate::features::account::state::use_account;
use crate::features::auth::use_auth;
use crate::features::campus_map::presence;
use crate::features::friends::identity::{self, Identity, MeInFriends, Missing, IDENTITY};
use crate::features::friends::remote;
use crate::features::friends::service::{check_dob, DobCheck};
use crate::features::student_details::logic::parse_dob;
use crate::features::student_details::use_details;
use crate::ui::primitives::FieldKind;
use crate::ui::theme::{Space, Tone};
use crate::ui::{
    Banner, Button, ButtonVariant, Card, ListRow, Sheet, Stack, Text, TextField, TextVariant,
};

#[derive(Clone, PartialEq)]
enum Checking {
    Idle,
    Running,
    Failed(String),
}

/// Walks through what is missing, then calls `on_ready` once. `choose`
/// starts with the account list even when one is already chosen ("Change").
/// `need_dob`: see [`Identity::ready`].
#[component]
pub(super) fn SetupSheet(
    need_dob: bool,
    choose: bool,
    on_ready: EventHandler<Option<MeInFriends>>,
    on_close: EventHandler<()>,
) -> Element {
    let auth = use_auth();
    let mut choosing = use_signal(|| choose);
    let mut fired = use_signal(|| false);
    let mut checking = use_signal(|| Checking::Idle);
    // The portal refused the saved DOB, or the user wants to type it again.
    let mut refused = use_signal(|| None::<String>);
    let mut retype = use_signal(|| false);

    // Ready: hand over, once.
    use_effect(move || {
        if choosing() || *fired.peek() {
            return;
        }
        let state = IDENTITY.read().ready(&auth.accounts(), need_dob);
        if let Ok(me) = state {
            fired.set(true);
            on_ready.call(me);
        }
    });

    // A DOB the parent portal hasn't accepted yet: check it now.
    use_effect(move || {
        if choosing() || retype() || refused.read().is_some() {
            return;
        }
        let Err(Missing::Check { reg_no, dob }) = IDENTITY.read().ready(&auth.accounts(), need_dob)
        else {
            return;
        };
        if *checking.peek() != Checking::Idle {
            return;
        }
        checking.set(Checking::Running);
        spawn(async move {
            match check_dob(&reg_no, dob).await {
                DobCheck::Accepted => {
                    checking.set(Checking::Idle);
                    if let Err(e) = identity::update(|i| i.set_dob(&reg_no, dob, true)) {
                        checking.set(Checking::Failed(e));
                    }
                }
                DobCheck::Refused => {
                    checking.set(Checking::Idle);
                    refused.set(Some(format!(
                        "The parent portal didn't accept the saved date of birth for {reg_no}. Enter it again."
                    )));
                }
                DobCheck::Unsure(e) => checking.set(Checking::Failed(e)),
            }
        });
    });

    let accounts = auth.accounts();
    let state = IDENTITY.read().ready(&accounts, need_dob);
    let (title, body) = if choosing() || state == Err(Missing::Choose) {
        (
            "Which account is you?",
            rsx! {
                ChooseAccount { on_chosen: move |()| choosing.set(false) }
            },
        )
    } else {
        match state {
            Ok(_) => ("Friends", rsx! {}),
            Err(Missing::NoAccount | Missing::Choose) => (
                "Friends",
                rsx! {
                    Banner { tone: Tone::Warning, message: "Log in to the SASTRA portal first: your QR carries your register number." }
                },
            ),
            Err(Missing::Dob { reg_no }) => (
                "Your date of birth",
                rsx! {
                    DobForm {
                        reg_no,
                        intro: "Friends need it to read your timetable from the parent portal. It goes in your QR, so show your QR only to friends.",
                        error: None,
                    }
                },
            ),
            Err(Missing::Check { reg_no, .. }) => {
                let error = refused();
                if retype() || error.is_some() {
                    (
                        "Your date of birth",
                        rsx! {
                            DobForm {
                                reg_no,
                                intro: "Friends need it to read your timetable from the parent portal.",
                                error,
                            }
                        },
                    )
                } else {
                    (
                        "Checking",
                        match checking() {
                            Checking::Failed(e) => rsx! {
                                Banner {
                                    tone: Tone::Danger,
                                    message: format!("Couldn't check your date of birth with the parent portal. {e}"),
                                    action_label: "Try again",
                                    on_action: move |()| checking.set(Checking::Idle),
                                }
                                Button {
                                    label: "Enter it again",
                                    variant: ButtonVariant::Ghost,
                                    full_width: true,
                                    onclick: move |_| retype.set(true),
                                }
                            },
                            _ => rsx! {
                                Text { variant: TextVariant::Caption,
                                    "Checking your date of birth for {reg_no} with the parent portal…"
                                }
                            },
                        },
                    )
                }
            }
        }
    };

    rsx! {
        Sheet {
            open: true,
            on_close,
            title: title.to_owned(),
            Stack { gap: Space::Lg, {body} }
        }
    }
}

/// The signed-in portal accounts; tapping one makes it me in Friends.
#[component]
fn ChooseAccount(on_chosen: EventHandler<()>) -> Element {
    let auth = use_auth();
    let account = use_account();
    let mut error = use_signal(|| None::<String>);
    let accounts: Vec<_> = auth
        .accounts()
        .into_iter()
        .filter(|a| !a.reg_no.is_empty())
        .collect();
    let current = IDENTITY.read().account(&accounts).map(|a| a.id.clone());
    rsx! {
        Text { variant: TextVariant::Caption,
            "Pick the portal account friends should get: its register number and timetable go with your QR. You can change it later."
        }
        if let Some(e) = error() {
            Banner { tone: Tone::Danger, message: e }
        }
        Card { padded: false,
            for a in accounts {
                {
                    let on = current.as_deref() == Some(a.id.as_str());
                    let reg = a.reg_no.clone();
                    rsx! {
                        ListRow {
                            key: "{a.id}",
                            title: a.label(),
                            subtitle: a.reg_no.clone(),
                            initial: presence::initial(&a.label()),
                            value: if on { "You".to_owned() } else { String::new() },
                            chevron: true,
                            onclick: move |_| {
                                let reg = reg.trim().to_uppercase();
                                match identity::update(|i| i.default_reg = Some(reg.clone())) {
                                    Ok(()) => {
                                        if account.signed_in() {
                                            spawn(async move {
                                                if let Err(e) = remote::set_my_reg_no(account, &reg).await {
                                                    log::warn!("friends: set reg no: {}", e.message());
                                                }
                                            });
                                        }
                                        on_chosen.call(());
                                    }
                                    Err(e) => error.set(Some(e)),
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

/// Asks for the DOB of `reg_no`, checks it with the parent portal and keeps
/// it. For the active account it also becomes Student details' DOB.
#[component]
pub(super) fn DobForm(reg_no: String, intro: String, error: Option<String>) -> Element {
    let auth = use_auth();
    let details = use_details();
    let mut text = use_signal(String::new);
    let mut message = use_signal(|| error.clone());
    let mut busy = use_signal(|| false);
    // A signal, so `save` stays `Copy` (it is used twice below).
    let reg = use_signal(|| reg_no.clone());
    let mut save = move |()| {
        if busy() {
            return;
        }
        let today = chrono::Local::now().date_naive();
        let dob = match parse_dob(&text.peek(), today) {
            Ok(d) => d,
            Err(e) => {
                message.set(Some(e.to_string()));
                return;
            }
        };
        busy.set(true);
        message.set(None);
        let reg = reg.peek().clone();
        spawn(async move {
            match check_dob(&reg, dob).await {
                DobCheck::Accepted => {
                    if let Err(e) = identity::update(|i| i.set_dob(&reg, dob, true)) {
                        message.set(Some(e));
                    } else {
                        let active = auth.active_id();
                        let is_active = auth
                            .accounts()
                            .iter()
                            .any(|a| a.id == active && a.reg_no.eq_ignore_ascii_case(&reg));
                        if is_active {
                            if let Err(e) = details.save_dob(dob) {
                                log::warn!("friends: Student details DOB: {e}");
                            }
                        }
                    }
                }
                DobCheck::Refused => message.set(Some(DobCheck::refused_message(&reg))),
                DobCheck::Unsure(e) => message.set(Some(format!(
                    "Couldn't check it with the parent portal. {e}"
                ))),
            }
            busy.set(false);
        });
    };
    rsx! {
        Stack { gap: Space::Lg,
            Text { variant: TextVariant::Caption, "{intro}" }
            TextField {
                label: format!("Date of birth for {reg_no}"),
                kind: FieldKind::Date,
                value: text(),
                error: message(),
                disabled: busy(),
                oninput: move |v: String| {
                    text.set(v);
                    message.set(None);
                },
                onsubmit: save,
            }
            Button {
                label: if busy() { "Checking with the parent portal…" } else { "Check and save" },
                full_width: true,
                loading: busy(),
                disabled: text.read().trim().is_empty(),
                onclick: move |_| save(()),
            }
        }
    }
}

/// "You in Friends: Name · reg no", with Change when there are several.
#[component]
pub(super) fn WhoAmI(on_change: EventHandler<()>) -> Element {
    let auth = use_auth();
    let accounts = auth.accounts();
    let chosen = IDENTITY.read().account(&accounts).cloned();
    let several = Identity::can_choose(&accounts);
    let line = match &chosen {
        Some(a) if a.name.is_some() => format!("You: {} · {}", a.label(), a.reg_no),
        Some(a) => format!("You: {}", a.reg_no),
        None if several => "Choose which portal account is you".to_owned(),
        None => return rsx! {},
    };
    rsx! {
        div { style: "display:flex;align-items:center;gap:var(--space-sm)",
            div { style: "flex:1;min-width:0",
                Text { variant: TextVariant::Caption, muted: true, "{line}" }
            }
            if several {
                Button {
                    label: if chosen.is_some() { "Change" } else { "Choose" },
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| on_change.call(()),
                }
            }
        }
    }
}
