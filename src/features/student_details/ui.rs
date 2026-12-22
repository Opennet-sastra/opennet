//! The details sheet (opened after sign-in and from Settings) and the
//! Settings row that reopens it.

use dioxus::prelude::*;
use sastrakit::Residence;

use super::logic::{should_prompt, validate, FormErrors};
use super::model::{residence_label, Gender, StudentDetails, RESIDENCES};
use super::service::today;
use super::use_details;
use crate::features::auth::use_auth;
use crate::features::friends::identity;
use crate::features::friends::service::{check_dob, DobCheck};
use crate::ui::layout::use_toast;
use crate::ui::primitives::{
    Button, ButtonVariant, FieldKind, IconName, ListRow, Sheet, Stack, Text, TextField, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// Rendered once by the shell. Opens by itself while a signed-in account's
/// details are incomplete (it can't be skipped), and whenever Settings asks.
#[component]
pub fn DetailsPrompt() -> Element {
    let auth = use_auth();
    let details = use_details();
    let current = details.get();
    let first_time = should_prompt(auth.logged_in(), current.as_ref());
    if !(first_time || details.editing()) {
        return rsx! {};
    }
    let Some(current) = current else {
        return rsx! {};
    };
    // Mounted fresh on each opening, so the form starts from the stored values.
    rsx! { DetailsForm { current, first_time } }
}

#[component]
fn DetailsForm(current: StudentDetails, first_time: bool) -> Element {
    let details = use_details();
    let toast = use_toast();
    let mut residence = use_signal(|| current.residence);
    let mut gender = use_signal(|| current.gender);
    let mut dob = use_signal(String::new);
    let mut errors = use_signal(FormErrors::default);
    // The parent portal refused the new DOB.
    let mut dob_refused = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let auth = use_auth();
    let close = move || details.close_editor();
    let save = move |_| match validate(residence(), gender(), &dob(), current.dob_saved, today()) {
        Err(e) => errors.set(e),
        Ok(input) => {
            errors.set(FormErrors::default());
            dob_refused.set(None);
            busy.set(true);
            let active = auth.active_id();
            let reg_no = auth
                .accounts()
                .into_iter()
                .find(|a| a.id == active)
                .map(|a| a.reg_no)
                .filter(|r| !r.is_empty());
            spawn(async move {
                // A new DOB is checked with the parent portal first.
                let checked = match (input.dob, reg_no.as_deref()) {
                    (Some(d), Some(reg)) => match check_dob(reg, d).await {
                        DobCheck::Accepted => Some(true),
                        DobCheck::Refused => {
                            dob_refused.set(Some(DobCheck::refused_message(reg)));
                            busy.set(false);
                            return;
                        }
                        DobCheck::Unsure(_) => Some(false),
                    },
                    _ => None,
                };
                match details.save(&input) {
                    Ok(()) => {
                        if let (Some(d), Some(reg), Some(ok)) =
                            (input.dob, reg_no.as_deref(), checked)
                        {
                            if let Err(e) = identity::update(|i| i.set_dob(reg, d, ok)) {
                                log::warn!("details: friends copy of the DOB: {e}");
                            }
                        }
                        details.close_editor();
                        if checked == Some(false) {
                            toast.show(
                                "Details saved. Couldn't check your date of birth with the parent portal now; Friends checks it before using it.",
                                Tone::Warning,
                            );
                        } else {
                            toast.show("Details saved.", Tone::Success);
                        }
                    }
                    Err(e) => toast.show(e, Tone::Danger),
                }
                busy.set(false);
            });
        }
    };

    let dob_helper = if current.dob_saved {
        "Saved. Leave empty to keep it."
    } else {
        "Checked with the parent portal. Lets the app use it as a backup, and goes in your Friends QR."
    };
    let dob_error = dob_refused().or_else(|| errors().dob.map(str::to_owned));
    rsx! {
        Sheet {
            open: true,
            title: if first_time { "A few details about you" } else { "Your details" },
            dismissible: !first_time && !busy(),
            on_close: move |()| close(),
            footer: rsx! {
                if !first_time {
                    Button {
                        label: "Cancel",
                        variant: ButtonVariant::Ghost,
                        disabled: busy(),
                        onclick: move |_| close(),
                    }
                }
                Button { label: "Save", loading: busy(), onclick: save }
            },
            Stack { gap: Space::Lg,
                if first_time {
                    Text {
                        variant: TextVariant::Caption,
                        "Needed for hostel roll-call reminders, your mess menu and friends features. You can change them any time in Settings."
                    }
                }
                Choice {
                    label: "Where do you stay?",
                    options: RESIDENCES.iter().map(|r| (r.as_str().to_owned(), residence_label(*r).to_owned())).collect::<Vec<_>>(),
                    selected: residence().map(|r: Residence| r.as_str().to_owned()),
                    error: errors().residence.map(str::to_owned),
                    onchange: move |key: String| residence.set(super::model::residence_from_key(&key)),
                }
                Choice {
                    label: "Gender",
                    options: Gender::ALL.iter().map(|g| (g.key().to_owned(), g.label().to_owned())).collect::<Vec<_>>(),
                    selected: gender().map(|g| g.key().to_owned()),
                    error: errors().gender.map(str::to_owned),
                    onchange: move |key: String| gender.set(Gender::from_key(&key)),
                }
                TextField {
                    label: "Date of birth",
                    value: dob(),
                    kind: FieldKind::Date,
                    disabled: busy(),
                    error: dob_error,
                    helper: dob_helper,
                    oninput: move |v| {
                        dob.set(v);
                        dob_refused.set(None);
                    },
                }
            }
        }
    }
}

/// Labelled single-choice pill group (same look as the theme picker).
#[component]
fn Choice(
    label: String,
    options: Vec<(String, String)>,
    selected: Option<String>,
    error: Option<String>,
    onchange: EventHandler<String>,
) -> Element {
    rsx! {
        Stack { gap: Space::Xs,
            Text { "{label}" }
            div { class: "ui-segmented", role: "radiogroup", "aria-label": "{label}",
                for (key, text) in options {
                    button {
                        key: "{key}",
                        r#type: "button",
                        role: "radio",
                        "aria-checked": if selected.as_deref() == Some(key.as_str()) { "true" } else { "false" },
                        class: if selected.as_deref() == Some(key.as_str()) { "ui-segmented__item ui-segmented__item--on" } else { "ui-segmented__item" },
                        onclick: move |_| onchange.call(key.clone()),
                        span { "{text}" }
                    }
                }
            }
            if let Some(e) = error {
                Text { variant: TextVariant::Caption, tone: Tone::Danger, "{e}" }
            }
        }
    }
}

/// Settings → Account: summary row that opens the details sheet.
#[component]
pub fn DetailsRow() -> Element {
    let details = use_details();
    let summary = details
        .get()
        .map_or_else(|| "Loading…".to_owned(), |d| d.summary());
    rsx! {
        ListRow {
            title: "Hostel, gender & date of birth",
            subtitle: summary,
            leading: IconName::Building,
            onclick: move |_| details.open_editor(),
        }
    }
}
