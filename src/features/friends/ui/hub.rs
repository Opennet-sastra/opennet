//! The Friends screen (`/friends`): every friend in one list, and the ways to
//! add one. Scan QR is the main way (map + timetable, both ways); My QR is
//! what the friend scans. Reg no + DOB (timetable only) and a typed code
//! (map only) are the other ways.

use dioxus::prelude::*;

use super::add_sheet::AddFriendSheet;
use super::limit_card::LimitCard;
use super::my_qr::{refresh_remote, MyQrSheet};
use super::person::{spot_line, PersonSheet};
use super::setup::{SetupSheet, WhoAmI};
use super::FriendsStore;
use crate::features::account::state::use_account;
use crate::features::auth::use_auth;
use crate::features::campus_map::presence;
use crate::features::friends::card::Card as MyCard;
use crate::features::friends::flow::{self, Added};
use crate::features::friends::identity::{Identity, MeInFriends, Missing, IDENTITY};
use crate::features::friends::limit;
use crate::features::friends::qr;
use crate::features::friends::remote;
use crate::features::friends::scan::{scan, ScanResult};
use crate::features::friends::state::{use_friends, Person};
use crate::ui::layout::{use_toast, Route, Screen, TopBar};
use crate::ui::theme::{Space, Tone};
use crate::ui::{
    Banner, Button, ButtonVariant, Card, IconName, ListRow, Section, Sheet, Stack, Switch, Text,
    TextField, TextVariant,
};

#[derive(Clone, PartialEq)]
enum Open {
    MyQr(MeInFriends),
    Code,
    RegDob,
    /// Choose my account / give my DOB, then do `then`.
    Setup {
        then: Then,
        choose: bool,
    },
    Person(String),
    Result(Added),
}

/// What to do once setup is done.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Scan,
    MyQr,
    Nothing,
}

/// "Map · Timetable", "Timetable", "Map".
fn halves(p: &Person) -> &'static str {
    match (p.account.is_some(), p.timetable.is_some()) {
        (true, true) => "Map · Timetable",
        (true, false) => "Map",
        _ => "Timetable",
    }
}

/// Friends on the MongoDB service (dev builds with a presence server URL),
/// else the Supabase screen below.
#[component]
pub fn FriendsScreen() -> Element {
    if crate::features::friends::cloud::active() {
        rsx! { super::cloud_hub::CloudFriendsScreen {} }
    } else {
        rsx! { SupabaseFriendsScreen {} }
    }
}

#[component]
fn SupabaseFriendsScreen() -> Element {
    let store = use_friends();
    let account = use_account();
    let auth = use_auth();
    let toast = use_toast();
    let mut open = use_signal(|| None::<Open>);
    let mut scanning = use_signal(|| false);
    let mut ghost_busy = use_signal(|| false);

    // On open: my reg no on my profile, the server list, cards friends left.
    use_future(move || async move {
        if !account.signed_in() {
            return;
        }
        let my_reg = IDENTITY
            .peek()
            .account(&auth.accounts())
            .map(|a| a.reg_no.trim().to_uppercase());
        if let Some(reg) = my_reg {
            if let Err(e) = remote::set_my_reg_no(account, &reg).await {
                log::warn!("friends: set reg no: {}", e.message());
            }
        }
        refresh_remote(account, store).await;
        for name in flow::collect_replies(account, store).await {
            toast.show(format!("{name} added you"), Tone::Success);
        }
    });

    let google_name = account
        .profile()
        .map(|p| p.display_name)
        .filter(|n| !n.is_empty());
    // `me`: my reg no + DOB, sent (sealed) to the friend I scan.
    let start_scan = move |me: Option<MeInFriends>| {
        if scanning() {
            return;
        }
        let mine = me.map(|m| MyCard {
            name: google_name.clone().unwrap_or(m.name),
            reg_no: m.reg_no,
            dob: m.dob,
        });
        let my_regs: Vec<String> = auth.accounts().into_iter().map(|a| a.reg_no).collect();
        scanning.set(true);
        spawn(async move {
            match scan().await {
                ScanResult::Text(text) => match qr::parse(&text) {
                    Ok(q) if flow::is_mine(&q, &my_regs) => {
                        toast.show("That's your own QR. Scan your friend's.", Tone::Info);
                    }
                    Ok(q) if flow::blocked(store, &q.reg_no) => {
                        toast.show(limit::LIMIT_MESSAGE, Tone::Warning);
                    }
                    Ok(q) => {
                        let added = flow::add_from_qr(account, store, q, mine).await;
                        if account.signed_in() {
                            refresh_remote(account, store).await;
                        }
                        open.set(Some(Open::Result(added)));
                    }
                    Err(e) => toast.show(e.message(), Tone::Danger),
                },
                ScanResult::Cancelled => {}
                ScanResult::NoCamera => toast.show(
                    "Allow the camera to scan a friend's QR (Settings → Apps → opennet → Permissions).",
                    Tone::Warning,
                ),
                ScanResult::Unavailable => {
                    toast.show("No camera scanner here. Type their code instead.", Tone::Info);
                    open.set(Some(Open::Code));
                }
                ScanResult::Failed(e) => toast.show(format!("Scanner error: {e}"), Tone::Danger),
            }
            scanning.set(false);
        });
    };
    // Scan and My QR first make sure I'm set up (account, checked DOB).
    // A scan needs my DOB only when my card goes along (Google sign-in).
    let go = {
        let mut start_scan = start_scan.clone();
        move |then: Then| {
            let need_dob = then == Then::MyQr || account.signed_in();
            let state = IDENTITY.peek().ready(&auth.accounts(), need_dob);
            match state {
                Ok(me) => match then {
                    Then::Scan => start_scan(me),
                    Then::MyQr => {
                        if let Some(me) = me {
                            open.set(Some(Open::MyQr(me)));
                        }
                    }
                    Then::Nothing => {}
                },
                Err(Missing::NoAccount) => toast.show(
                    "Log in to the SASTRA portal first: friends get your register number.",
                    Tone::Warning,
                ),
                Err(_) => open.set(Some(Open::Setup {
                    then,
                    choose: false,
                })),
            }
        }
    };
    let several = Identity::can_choose(&auth.accounts());

    let people = store.people();
    let at_limit = limit::reached(people.len());
    let now = chrono::Utc::now().timestamp();
    let signed_in = account.signed_in();
    let sharing = account.profile().is_none_or(|p| p.sharing);
    let set_ghost = move |share: bool| {
        ghost_busy.set(true);
        spawn(async move {
            match remote::set_sharing(account, share).await {
                Ok(()) => {
                    account.reload_profile().await;
                    toast.show(
                        if share {
                            "Friends can see your spot on campus again"
                        } else {
                            "Ghost mode: no friend can see you"
                        },
                        Tone::Success,
                    );
                }
                Err(e) => toast.show(e.message(), Tone::Danger),
            }
            ghost_busy.set(false);
        });
    };

    let sheet = match open() {
        None => rsx! {},
        Some(Open::MyQr(me)) => rsx! {
            MyQrSheet {
                store,
                me,
                on_change: several.then_some(EventHandler::new(move |()| open.set(Some(Open::Setup { then: Then::MyQr, choose: true })))),
                on_close: move |()| open.set(None),
            }
        },
        Some(Open::Code) => rsx! {
            CodeSheet { store, on_close: move |()| open.set(None) }
        },
        Some(Open::RegDob) => rsx! {
            AddFriendSheet { store, on_close: move |()| open.set(None) }
        },
        Some(Open::Setup { then, choose }) => {
            let mut start_scan = start_scan.clone();
            rsx! {
                SetupSheet {
                    need_dob: then == Then::MyQr || account.signed_in(),
                    choose,
                    on_ready: move |me: Option<MeInFriends>| match (then, me) {
                        (Then::MyQr, Some(me)) => open.set(Some(Open::MyQr(me))),
                        (Then::Scan, me) => {
                            open.set(None);
                            start_scan(me);
                        }
                        _ => open.set(None),
                    },
                    on_close: move |()| open.set(None),
                }
            }
        }
        Some(Open::Person(key)) => match people.iter().find(|p| p.key == key).cloned() {
            Some(person) => rsx! {
                PersonSheet { store, person, on_close: move |()| open.set(None) }
            },
            None => rsx! {},
        },
        Some(Open::Result(added)) => rsx! {
            AddedSheet { added, on_close: move |()| open.set(None) }
        },
    };

    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Friends", back: true } },
            Stack { gap: Space::Lg,
                if at_limit {
                    LimitCard {}
                    WhoAmI {
                        on_change: move |()| open.set(Some(Open::Setup { then: Then::Nothing, choose: true })),
                    }
                } else {
                    Card {
                        Stack { gap: Space::Md,
                            Text { variant: TextVariant::Body,
                                "Scan each other's QR once: you'll see each other on the campus map and in timetables."
                            }
                            div { style: "display:flex;gap:var(--space-sm)",
                                div { style: "flex:1",
                                    Button {
                                        label: if scanning() { "Adding…" } else { "Scan QR" },
                                        icon: IconName::Qr,
                                        full_width: true,
                                        loading: scanning(),
                                        onclick: {
                                    let mut go = go.clone();
                                    move |_| go(Then::Scan)
                                },
                                    }
                                }
                                div { style: "flex:1",
                                    Button {
                                        label: "My QR",
                                        variant: ButtonVariant::Secondary,
                                        full_width: true,
                                        onclick: {
                                    let mut go = go.clone();
                                    move |_| go(Then::MyQr)
                                },
                                    }
                                }
                            }
                            WhoAmI {
                                on_change: move |()| open.set(Some(Open::Setup { then: Then::Nothing, choose: true })),
                            }
                        }
                    }
                }

                if !signed_in {
                    Banner {
                        tone: Tone::Info,
                        message: "Sign in with Google to see friends on the map. Timetable friends work without it.",
                        action_label: "Account",
                        on_action: move |()| { navigator().push(Route::Account {}); },
                    }
                }
                if let Some(e) = store.remote_error.read().clone() {
                    Text { variant: TextVariant::Caption, tone: Tone::Warning, "{e}" }
                }
                if let Some(e) = store.error.read().clone() {
                    Banner { tone: Tone::Danger, message: e }
                }

                Section { title: "Other ways to add",
                    Card { padded: false,
                        if signed_in {
                            ListRow {
                                title: "Enter a friend's code",
                                subtitle: "For friends who aren't nearby (map only)",
                                leading: IconName::Pencil,
                                disabled: at_limit,
                                onclick: move |_| open.set(Some(Open::Code)),
                            }
                        }
                        ListRow {
                            title: "Reg no and date of birth",
                            subtitle: "Their timetable only, no account needed",
                            leading: IconName::Clock,
                            disabled: at_limit,
                            onclick: move |_| open.set(Some(Open::RegDob)),
                        }
                    }
                }

                if signed_in {
                    Card { padded: false,
                        ListRow {
                            title: "Share my spot on campus",
                            subtitle: if sharing {
                                "Friends see the 30 m square you're in. Turn off for ghost mode.".to_owned()
                            } else {
                                "Ghost mode: nobody sees you. You still see friends who share.".to_owned()
                            },
                            trailing: rsx! {
                                Switch {
                                    checked: sharing,
                                    label: "Share my spot on campus",
                                    disabled: ghost_busy(),
                                    onchange: set_ghost,
                                }
                            },
                        }
                    }
                }

                Section { title: limit::section_title(people.len()),
                    if people.is_empty() {
                        Text { variant: TextVariant::Caption, muted: true,
                            "No friends yet. Scan a friend's QR, or show them yours."
                        }
                    } else {
                        Card { padded: false,
                            for p in people.iter().cloned() {
                                {
                                    let subtitle = match &p.account {
                                        Some(a) => spot_line(a, now),
                                        None => "Timetable only".to_owned(),
                                    };
                                    let key = p.key.clone();
                                    rsx! {
                                        ListRow {
                                            key: "{p.key}",
                                            title: p.name.clone(),
                                            subtitle,
                                            initial: presence::initial(&p.name),
                                            value: halves(&p).to_owned(),
                                            chevron: true,
                                            onclick: move |_| open.set(Some(Open::Person(key.clone()))),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            {sheet}
        }
    }
}

/// What a scan did.
#[component]
fn AddedSheet(added: Added, on_close: EventHandler<()>) -> Element {
    let ok = added.timetable.is_ok() || matches!(added.map, Some(Ok(())));
    let title = if ok {
        format!("You and {} are friends", added.name)
    } else {
        "Couldn't add your friend".to_owned()
    };
    let map_line = match &added.map {
        Some(Ok(())) => Some((Tone::Success, "On the map: you see each other".to_owned())),
        Some(Err(e)) => Some((Tone::Danger, format!("Map: {e}"))),
        None => None,
    };
    let tt_line = match &added.timetable {
        Ok(()) if added.sent_mine => (Tone::Success, "Timetables: you see each other's".to_owned()),
        Ok(()) => (Tone::Success, "Timetable: you see theirs".to_owned()),
        Err(e) => (Tone::Danger, format!("Timetable: {e}")),
    };
    rsx! {
        Sheet {
            open: true,
            on_close,
            title,
            footer: rsx! {
                Button { label: "Done", full_width: true, onclick: move |_| on_close.call(()) }
            },
            Stack { gap: Space::Sm,
                if let Some((tone, line)) = map_line {
                    Banner { tone, message: line }
                }
                Banner { tone: tt_line.0, message: tt_line.1 }
            }
        }
    }
}

/// Type a friend's 8-letter code (map only).
#[component]
fn CodeSheet(store: FriendsStore, on_close: EventHandler<()>) -> Element {
    let account = use_account();
    let toast = use_toast();
    let mut input = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut submit = move |()| {
        let Some(code) = presence::normalize_code(&input.peek()) else {
            error.set(Some(
                "Codes are 8 letters and digits, like K7QX 2M9P.".into(),
            ));
            return;
        };
        busy.set(true);
        spawn(async move {
            match remote::redeem(account, &code, None).await {
                Ok(Some(r)) => {
                    let who = if r.name.is_empty() {
                        "your friend".to_owned()
                    } else {
                        r.name
                    };
                    toast.show(format!("You and {who} are now friends"), Tone::Success);
                    refresh_remote(account, store).await;
                    on_close.call(());
                }
                Ok(None) => error.set(Some(
                    "That code is wrong, already used or expired. Ask for a new one.".into(),
                )),
                Err(e) => error.set(Some(e.message())),
            }
            busy.set(false);
        });
    };
    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Enter a code",
            dismissible: !busy(),
            footer: rsx! {
                Button {
                    label: "Add friend",
                    full_width: true,
                    loading: busy(),
                    disabled: input.read().trim().is_empty(),
                    onclick: move |_| submit(()),
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "Your friend finds their code under Friends → My QR. A code adds you on the map only; scan their QR in person for timetables too."
                }
                TextField {
                    label: "Friend's code",
                    placeholder: "K7QX 2M9P",
                    value: input(),
                    error: error(),
                    disabled: busy(),
                    oninput: move |v: String| {
                        input.set(v);
                        error.set(None);
                    },
                    onsubmit: submit,
                }
            }
        }
    }
}
