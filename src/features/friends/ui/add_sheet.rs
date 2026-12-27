//! Add friend: nickname, register number, date of birth. The captcha is
//! solved on the device; on success the friend is saved with their timetable.

use dioxus::prelude::*;

use super::{now_unix, FriendsStore};
use crate::features::friends::flow;
use crate::features::friends::limit;
use crate::features::friends::logic::normalize_reg;
use crate::features::friends::model::Friend;
use crate::features::friends::service::fetch_timetable;
use crate::features::student_details::logic::parse_dob;
use crate::ui::primitives::FieldKind;
use crate::ui::theme::Space;
use crate::ui::{Banner, Button, Sheet, Stack, Text, TextField, TextVariant, Tone};

#[component]
pub fn AddFriendSheet(store: FriendsStore, on_close: EventHandler<()>) -> Element {
    let mut nickname = use_signal(String::new);
    let mut reg_no = use_signal(String::new);
    let mut dob_text = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let submit = move |_| {
        if busy() {
            return;
        }
        let reg = normalize_reg(&reg_no.peek());
        let name = nickname.peek().trim().to_string();
        let today = chrono::Local::now().date_naive();
        let dob = match parse_dob(&dob_text.peek(), today) {
            Ok(d) => d,
            Err(e) => {
                error.set(Some(e.to_string()));
                return;
            }
        };
        if reg.is_empty() {
            error.set(Some("Enter their register number.".into()));
            return;
        }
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
                        nickname: name,
                        dob: dob.format("%Y-%m-%d").to_string(),
                        timetable,
                        account_id: None,
                    });
                    busy.set(false);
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
            title: "Add friend",
            dismissible: !busy(),
            unsaved: [nickname(), reg_no(), dob_text()].iter().any(|t| !t.trim().is_empty()),
            footer: rsx! {
                Button {
                    label: if busy() { "Fetching timetable…" } else { "Add friend" },
                    full_width: true,
                    loading: busy(),
                    onclick: submit,
                }
            },
            Stack { gap: Space::Md,
                Text { variant: TextVariant::Caption,
                    "Their timetable is read from SASTRA's parent portal by this phone and stored only here. Their date of birth is kept so you can refresh with one tap."
                }
                TextField {
                    label: "Name (optional)",
                    placeholder: "What you call them",
                    value: nickname(),
                    disabled: busy(),
                    oninput: move |v: String| nickname.set(v),
                }
                TextField {
                    label: "Register number",
                    kind: FieldKind::Number,
                    value: reg_no(),
                    disabled: busy(),
                    oninput: move |v: String| reg_no.set(v),
                }
                TextField {
                    label: "Date of birth",
                    kind: FieldKind::Date,
                    value: dob_text(),
                    disabled: busy(),
                    oninput: move |v: String| dob_text.set(v),
                }
                if let Some(e) = error() {
                    Banner { tone: Tone::Danger, message: e }
                }
            }
        }
    }
}
