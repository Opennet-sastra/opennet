//! Add a friend's timetable: their register number and date of birth (and a
//! nickname). Nothing for the friend to do: this phone reads the timetable
//! from the parent portal, solving the captcha itself, and saves it with the
//! friend.

use dioxus::prelude::*;

use super::{now_unix, FriendsStore};
use crate::features::friends::flow;
use crate::features::friends::limit;
use crate::features::friends::logic::normalize_reg;
use crate::features::friends::model::Friend;
use crate::features::friends::service::fetch_timetable;
use crate::features::student_details::logic::parse_dob;
use crate::ui::layout::use_toast;
use crate::ui::primitives::FieldKind;
use crate::ui::theme::Space;
use crate::ui::{
    Banner, Button, Card, IconName, ListRow, Sheet, Stack, Text, TextField, TextVariant, Tone,
};

/// A friend already in the list (by request) whose timetable is missing: only
/// their date of birth is asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub reg_no: String,
    pub name: String,
    pub account_id: Option<String>,
}

#[component]
pub fn AddFriendSheet(
    store: FriendsStore,
    known: Option<Known>,
    /// The friend's name, once their timetable is saved.
    on_added: Option<EventHandler<String>>,
    on_close: EventHandler<()>,
) -> Element {
    let asks_who = known.is_none();
    let whose = known.as_ref().map(|k| k.name.clone());
    let mut nickname = use_signal(String::new);
    let mut reg_no = use_signal(String::new);
    let mut dob_text = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let submit = move |_| {
        if busy() {
            return;
        }
        let (reg, name, account_id) = match known.clone() {
            Some(k) => (normalize_reg(&k.reg_no), k.name, k.account_id),
            None => (
                normalize_reg(&reg_no.peek()),
                nickname.peek().trim().to_string(),
                None,
            ),
        };
        // First, as the first field: the portal would only refuse it.
        if reg.is_empty() {
            error.set(Some("Enter their register number.".into()));
            return;
        }
        let today = chrono::Local::now().date_naive();
        let dob = match parse_dob(&dob_text.peek(), today) {
            Ok(d) => d,
            Err(e) => {
                error.set(Some(e.to_string()));
                return;
            }
        };
        if flow::blocked(store, &reg) {
            error.set(Some(limit::limit_message(limit::cap())));
            return;
        }
        let name = if name.is_empty() { reg.clone() } else { name };
        busy.set(true);
        error.set(None);
        spawn(async move {
            match fetch_timetable(&reg, dob, now_unix()).await {
                Ok(timetable) => {
                    store.upsert(Friend {
                        reg_no: reg,
                        nickname: name.clone(),
                        dob: dob.format("%Y-%m-%d").to_string(),
                        timetable,
                        account_id,
                    });
                    busy.set(false);
                    if let Some(added) = on_added {
                        added.call(name);
                    }
                    on_close.call(());
                }
                Err(e) => {
                    error.set(Some(e.message()));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        Sheet {
            open: true,
            on_close,
            title: "Add a friend's timetable",
            subtitle: whose,
            dismissible: !busy(),
            unsaved: [nickname(), reg_no(), dob_text()].iter().any(|t| !t.trim().is_empty()),
            footer: rsx! {
                Button {
                    label: if busy() { "Fetching timetable…" } else { "Add timetable" },
                    full_width: true,
                    loading: busy(),
                    onclick: submit,
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "This phone reads their timetable from SASTRA's parent portal and keeps it, with their date of birth, only here. Add only friends who gave you their date of birth."
                }
                if asks_who {
                    TextField {
                        label: "Register number",
                        kind: FieldKind::Number,
                        value: reg_no(),
                        disabled: busy(),
                        oninput: move |v: String| reg_no.set(v),
                    }
                }
                TextField {
                    label: "Date of birth",
                    kind: FieldKind::Date,
                    value: dob_text(),
                    disabled: busy(),
                    oninput: move |v: String| dob_text.set(v),
                }
                if asks_who {
                    TextField {
                        label: "Name (optional)",
                        placeholder: "What you call them",
                        value: nickname(),
                        disabled: busy(),
                        oninput: move |v: String| nickname.set(v),
                    }
                }
                if let Some(e) = error() {
                    Banner { tone: Tone::Danger, message: e }
                }
            }
        }
    }
}

/// The way in from the Friends screen, signed in or not: a row that opens the
/// sheet.
#[component]
pub fn AddTimetableRow(store: FriendsStore) -> Element {
    let toast = use_toast();
    let mut open = use_signal(|| false);
    rsx! {
        Card { padded: false,
            ListRow {
                title: "Add a friend's timetable",
                subtitle: "With their reg no and date of birth. No request needed.",
                leading: IconName::Calendar,
                plain: true,
                chevron: true,
                onclick: move |_| open.set(true),
            }
        }
        if open() {
            AddFriendSheet {
                store,
                on_added: move |name: String| {
                    toast.show(format!("{name}'s timetable added"), Tone::Success);
                },
                on_close: move |()| open.set(false),
            }
        }
    }
}
