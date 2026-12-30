//! The Friends screen when friends live on the MongoDB service (dev builds
//! with a presence server URL; `features::friends::cloud`).
//!
//! You are the reg no in your student email, nothing else. Add a friend by
//! their reg no (typed, or scanned from their QR); they accept, and you see
//! each other on the map.
//!
//! Timetables need no request and no account: with a friend's reg no and DOB
//! this phone reads theirs from the parent portal. Friends whose phones know
//! their own DOB also hand it over (sealed) once they accept, as before.

use dioxus::prelude::*;

use super::add_sheet::AddTimetableRow;
use super::limit_card::LimitCard;
use super::people::FriendRows;
use super::person::PersonSheet;
use super::FriendsStore;
use crate::features::account::state::{use_account, AccountState};
use crate::features::campus_map::presence;
use crate::features::friends::cloud::{self, Requester, CLOUD};
use crate::features::friends::flow;
use crate::features::friends::identity::IDENTITY;
use crate::features::friends::limit;
use crate::features::friends::qr;
use crate::features::friends::scan::{scan, ScanResult};
use crate::features::friends::state::{use_friends, Person};
use crate::features::share::qr_svg;
use crate::ui::layout::{use_toast, Route, Screen, ToastHandle, TopBar};
use crate::ui::theme::{Space, Tone};
use crate::ui::{
    Banner, Button, ButtonSize, ButtonVariant, Card, FieldKind, IconName, ListRow, Section, Sheet,
    Stack, Switch, Text, TextField, TextVariant,
};

/// Reloads everything from the service; toasts friends whose timetable came.
async fn refresh(account: AccountState, mut store: FriendsStore, toast: ToastHandle) {
    match cloud::sync(account, store).await {
        Ok(added) => {
            store.remote_error.set(None);
            for name in added {
                toast.show(format!("{name}'s timetable added"), Tone::Success);
            }
        }
        Err(e) => store.remote_error.set(Some(e.message())),
    }
}

/// "2 min ago" style age of a request.
fn when(at: i64) -> String {
    presence::ago(at, chrono::Utc::now().timestamp())
}

#[derive(Clone, PartialEq)]
enum Open {
    MyQr(String),
    Person(String),
}

#[component]
pub fn CloudFriendsScreen() -> Element {
    let store = use_friends();
    let account = use_account();
    let toast = use_toast();
    let mut open = use_signal(|| None::<Open>);
    let mut scanning = use_signal(|| false);
    let mut reg_input = use_signal(String::new);
    let mut reg_error = use_signal(|| None::<String>);
    let mut sending = use_signal(|| false);
    let mut busy_reg = use_signal(|| None::<String>);
    let mut ghost_busy = use_signal(|| false);

    let user = account.user();
    let my_reg = user.as_ref().and_then(|u| cloud::student_reg(&u.email));

    use_future(move || async move {
        let student = account
            .user()
            .is_some_and(|u| cloud::student_reg(&u.email).is_some());
        if student {
            refresh(account, store, toast).await;
        }
    });

    // A DOB just given: send my card to the friends waiting for it.
    use_effect(move || {
        let ready = account
            .user()
            .and_then(|u| cloud::student_reg(&u.email))
            .and_then(|r| IDENTITY.read().dob_for(&r))
            .is_some_and(|(_, checked)| checked);
        if ready && CLOUD.read().owe_cards > 0 {
            spawn(async move { refresh(account, store, toast).await });
        }
    });

    // Not signed in, or not a student account: nothing else works.
    let Some(user) = user else {
        return rsx! {
            Screen { header: rsx! { TopBar { title: "Friends", back: true } },
                Stack { gap: Space::Md,
                    Banner {
                        tone: Tone::Info,
                        message: "Sign in with your SASTRA student Google account (reg no @sastra.ac.in) to see friends on the map.",
                        action_label: "Account",
                        on_action: move |()| { navigator().push(Route::Account {}); },
                    }
                    TimetableFriends { store }
                }
            }
        };
    };
    let Some(my_reg) = my_reg else {
        return rsx! {
            Screen { header: rsx! { TopBar { title: "Friends", back: true } },
                Stack { gap: Space::Md,
                    Banner { tone: Tone::Warning, message: cloud::STUDENTS_ONLY }
                    TimetableFriends { store }
                    Text { variant: TextVariant::Caption, muted: true, "Signed in as {user.email}" }
                    Button {
                        label: "Sign out",
                        variant: ButtonVariant::Secondary,
                        full_width: true,
                        onclick: move |_| { spawn(async move { account.sign_out().await }); },
                    }
                }
            }
        };
    };

    let send = {
        let my_reg = my_reg.clone();
        move |reg: String| {
            let reg = crate::features::friends::logic::normalize_reg(&reg);
            if reg == my_reg {
                reg_error.set(Some("That's your own reg no.".into()));
                return;
            }
            if !(6..=12).contains(&reg.len()) || !reg.bytes().all(|b| b.is_ascii_digit()) {
                reg_error.set(Some(
                    "A register number is digits only, like 128156078.".into(),
                ));
                return;
            }
            if flow::blocked(store, &reg) {
                reg_error.set(Some(limit::limit_message(limit::cap())));
                return;
            }
            sending.set(true);
            reg_error.set(None);
            spawn(async move {
                match cloud::send_request(account, &reg).await {
                    Ok(sent) => {
                        reg_input.set(String::new());
                        toast.show(
                            if sent.status == "friends" {
                                format!("You and {} are friends", sent.name)
                            } else {
                                format!("Request sent to {}", sent.name)
                            },
                            Tone::Success,
                        );
                        refresh(account, store, toast).await;
                    }
                    Err(e) => reg_error.set(Some(e.message())),
                }
                sending.set(false);
            });
        }
    };

    let start_scan = {
        let send = send.clone();
        move |_| {
            if scanning() {
                return;
            }
            scanning.set(true);
            let mut send = send.clone();
            spawn(async move {
                match scan().await {
                    ScanResult::Text(text) => match qr::student_reg(&text) {
                        Ok(reg) => send(reg),
                        Err(e) => toast.show(e.message(), Tone::Danger),
                    },
                    ScanResult::Cancelled => {}
                    ScanResult::NoCamera => toast.show(
                        "Allow the camera to scan a friend's QR (Settings → Apps → opennet → Permissions).",
                        Tone::Warning,
                    ),
                    ScanResult::Unavailable => {
                        toast.show("No camera scanner here. Type their reg no instead.", Tone::Info);
                    }
                    ScanResult::Failed(e) => toast.show(format!("Scanner error: {e}"), Tone::Danger),
                }
                scanning.set(false);
            });
        }
    };

    // Accept / decline / cancel one request.
    let mut act = move |reg: String, accept: bool| {
        busy_reg.set(Some(reg.clone()));
        spawn(async move {
            let result = if accept {
                cloud::accept(account, &reg).await
            } else {
                cloud::drop_request(account, &reg).await
            };
            match result {
                Ok(()) => refresh(account, store, toast).await,
                Err(e) => toast.show(e.message(), Tone::Danger),
            }
            busy_reg.set(None);
        });
    };

    let cloud_state = CLOUD.read().clone();
    let sharing = cloud_state.me.as_ref().is_none_or(|m| m.sharing);
    let set_ghost = move |share: bool| {
        ghost_busy.set(true);
        spawn(async move {
            match cloud::set_sharing(account, share).await {
                Ok(()) => toast.show(
                    if share {
                        "Friends can see your spot on campus again"
                    } else {
                        "Ghost mode: no friend can see you"
                    },
                    Tone::Success,
                ),
                Err(e) => toast.show(e.message(), Tone::Danger),
            }
            ghost_busy.set(false);
        });
    };

    let people = store.people();
    let at_limit = limit::reached(people.len(), limit::cap());
    let now = chrono::Utc::now().timestamp();
    let display_name = if user.name.is_empty() {
        my_reg.clone()
    } else {
        user.name.clone()
    };

    let sheet = match open() {
        None => rsx! {},
        Some(Open::MyQr(reg)) => rsx! {
            StudentQrSheet { reg, on_close: move |()| open.set(None) }
        },
        Some(Open::Person(key)) => match people.iter().find(|p| p.key == key).cloned() {
            Some(person) => rsx! {
                PersonSheet { store, person, on_close: move |()| {
                    open.set(None);
                    spawn(async move { refresh(account, store, toast).await });
                } }
            },
            None => rsx! {},
        },
    };

    let request_row = move |r: Requester, incoming: bool| {
        let busy = busy_reg().as_deref() == Some(r.reg.as_str());
        let (accept_reg, drop_reg) = (r.reg.clone(), r.reg.clone());
        rsx! {
            ListRow {
                key: "{r.reg}",
                title: r.name.clone(),
                subtitle: format!("{} · {}", r.reg, when(r.at)),
                initial: presence::initial(&r.name),
                trailing: rsx! {
                    div { style: "display:flex;gap:var(--space-xs)",
                        if incoming {
                            Button {
                                label: "Accept",
                                size: ButtonSize::Sm,
                                loading: busy,
                                disabled: busy_reg().is_some() || at_limit,
                                onclick: move |_| act(accept_reg.clone(), true),
                            }
                        }
                        Button {
                            label: if incoming { "Decline" } else { "Cancel" },
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            disabled: busy_reg().is_some(),
                            onclick: move |_| act(drop_reg.clone(), false),
                        }
                    }
                },
            }
        }
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Friends", back: true } },
            Stack { gap: Space::Md,
                if let Some(e) = store.remote_error.read().clone() {
                    Banner {
                        tone: Tone::Warning,
                        message: e,
                        action_label: "Retry",
                        on_action: move |()| { spawn(async move { refresh(account, store, toast).await }); },
                    }
                }
                if let Some(e) = store.error.read().clone() {
                    Banner { tone: Tone::Danger, message: e }
                }

                if !cloud_state.incoming.is_empty() {
                    Section { title: format!("Requests ({})", cloud_state.incoming.len()),
                        Card { padded: false,
                            for r in cloud_state.incoming.iter().cloned() {
                                {request_row(r, true)}
                            }
                        }
                    }
                }

                FriendRows {
                    people: people.clone(),
                    now,
                    empty: if cloud_state.loaded {
                        "No friends yet. Add one below."
                    } else {
                        "Loading…"
                    },
                    onopen: move |key: String| open.set(Some(Open::Person(key))),
                }

                // Me, and the ways to add (or how to get more room).
                if at_limit {
                    LimitCard { cap: limit::cap() }
                    Text { variant: TextVariant::Caption, muted: true, "You: {display_name} · {my_reg}" }
                } else {
                    AddTimetableRow { store }
                    Card {
                        Stack { gap: Space::Md,
                            Text { variant: TextVariant::Heading, "See each other on the map" }
                            div { style: "display:flex;gap:var(--space-sm)",
                                div { style: "flex:1",
                                    Button {
                                        label: if scanning() { "Scanning…" } else { "Scan QR" },
                                        icon: IconName::Qr,
                                        full_width: true,
                                        loading: scanning(),
                                        onclick: start_scan,
                                    }
                                }
                                div { style: "flex:1",
                                    Button {
                                        label: "My QR",
                                        variant: ButtonVariant::Secondary,
                                        full_width: true,
                                        onclick: {
                                            let reg = my_reg.clone();
                                            move |_| open.set(Some(Open::MyQr(reg.clone())))
                                        },
                                    }
                                }
                            }
                            TextField {
                                label: "Send a request by reg no",
                                placeholder: "128156078",
                                kind: FieldKind::Number,
                                value: reg_input(),
                                error: reg_error(),
                                disabled: sending(),
                                oninput: move |v: String| {
                                    reg_input.set(v);
                                    reg_error.set(None);
                                },
                                onsubmit: {
                                    let mut send = send.clone();
                                    move |()| send(reg_input.peek().clone())
                                },
                                trailing: rsx! {
                                    Button {
                                        label: "Send",
                                        size: ButtonSize::Sm,
                                        loading: sending(),
                                        disabled: reg_input.read().trim().is_empty(),
                                        onclick: {
                                            let mut send = send.clone();
                                            move |_| send(reg_input.peek().clone())
                                        },
                                    }
                                },
                            }
                            Text { variant: TextVariant::Caption, muted: true, "You: {display_name} · {my_reg}" }
                        }
                    }
                }

                if !cloud_state.outgoing.is_empty() {
                    Section { title: "Sent",
                        Card { padded: false,
                            for r in cloud_state.outgoing.iter().cloned() {
                                {request_row(r, false)}
                            }
                        }
                    }
                }

                Card { padded: false,
                    ListRow {
                        title: "Share my spot on campus",
                        subtitle: if sharing {
                            "Friends see your approximate location, and your last one for a day. Turn off for ghost mode, which deletes it.".to_owned()
                        } else {
                            "Ghost mode: nobody sees you. You still see friends who share.".to_owned()
                        },
                        trailing: rsx! {
                            Switch {
                                checked: sharing,
                                label: "Share my spot on campus",
                                disabled: ghost_busy() || cloud_state.me.is_none(),
                                onchange: set_ghost,
                            }
                        },
                    }
                }
            }
            {sheet}
        }
    }
}

/// Friends without an opennet account of my own: only their timetables, which
/// need none. Adding one, and the ones already on this phone.
#[component]
fn TimetableFriends(store: FriendsStore) -> Element {
    let mut open = use_signal(|| None::<String>);
    let people: Vec<Person> = store
        .people()
        .into_iter()
        .filter(|p| p.timetable.is_some())
        .collect();
    let full = limit::reached(people.len(), limit::cap());
    let person = open().and_then(|key| people.iter().find(|p| p.key == key).cloned());
    rsx! {
        if !people.is_empty() {
            FriendRows {
                people: people.clone(),
                now: chrono::Utc::now().timestamp(),
                empty: "",
                onopen: move |key: String| open.set(Some(key)),
            }
        }
        if full {
            LimitCard { cap: limit::cap() }
        } else {
            AddTimetableRow { store }
        }
        if let Some(person) = person {
            PersonSheet { store, person, on_close: move |()| open.set(None) }
        }
    }
}

/// My QR: only my reg no. A friend scanning it sends me a request.
#[component]
fn StudentQrSheet(reg: String, on_close: EventHandler<()>) -> Element {
    let svg = qr_svg(&qr::encode_student(&reg));
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "My QR",
            footer: rsx! {
                Button { label: "Done", full_width: true, onclick: move |_| on_close.call(()) }
            },
            Stack { gap: Space::Lg,
                if let Some(svg) = svg {
                    div {
                        class: "ui-qr",
                        style: "--qr:248px",
                        dangerous_inner_html: "{svg}",
                    }
                }
                Text { variant: TextVariant::Heading, "{reg}" }
                Text { variant: TextVariant::Caption,
                    "Your friend opens Friends → Scan QR in opennet, or types your reg no. Accept their request and you'll see each other on the map."
                }
                Text { variant: TextVariant::Caption, muted: true,
                    "The QR holds only your reg no. Your date of birth goes only to friends you accept, sealed so the server can't read it."
                }
            }
        }
    }
}
