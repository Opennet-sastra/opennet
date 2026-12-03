//! The details sheet (opened after sign-in and from Settings) and the
//! Settings row that reopens it.

use dioxus::prelude::*;
use sastrakit::Residence;

use super::logic::{should_prompt, validate, FormErrors};
use super::model::{residence_label, Gender, StudentDetails, RESIDENCES};
use super::service::today;
use super::use_details;
use crate::features::auth::use_auth;
use crate::ui::layout::use_toast;
use crate::ui::primitives::{
    Button, ButtonVariant, Card, FieldKind, IconName, ListRow, Section, Sheet, Stack, Text,
    TextField, TextVariant,
};
use crate::ui::theme::{Space, Tone};

/// Rendered once by the shell. Opens by itself the first time a signed-in
/// account has no details (until answered or skipped), and whenever
/// Settings asks for it.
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
    let mut busy = use_signal(|| false);

    let close = move || {
        if first_time {
            if let Err(e) = details.skip() {
                toast.show(e, Tone::Danger);
            }
        }
        details.close_editor();
    };
    let save = move |_| match validate(residence(), gender(), &dob(), current.dob_saved, today()) {
        Err(e) => errors.set(e),
        Ok(input) => {
            busy.set(true);
            match details.save(&input) {
                Ok(()) => {
                    details.close_editor();
                    toast.show("Details saved.", Tone::Success);
                }
                Err(e) => toast.show(e, Tone::Danger),
            }
            busy.set(false);
        }
    };

    let dob_helper = if current.dob_saved {
        "Saved. Leave empty to keep it."
    } else {
        "Also lets the app use the parent portal as a backup. Stored encrypted on this phone."
    };
    rsx! {
        Sheet {
            open: true,
            title: if first_time { "A few details about you" } else { "Your details" },
            dismissible: !busy(),
            on_close: move |()| close(),
            footer: rsx! {
                Button {
                    label: if first_time { "Skip for now" } else { "Cancel" },
                    variant: ButtonVariant::Ghost,
                    disabled: busy(),
                    onclick: move |_| close(),
                }
                Button { label: "Save", loading: busy(), onclick: save }
            },
            Stack { gap: Space::Lg,
                if first_time {
                    Text {
                        variant: TextVariant::Caption,
                        "Used to pick your mess and for friends features. You can change these any time in Settings."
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
                    error: errors().dob.map(str::to_owned),
                    helper: dob_helper,
                    oninput: move |v| dob.set(v),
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

/// Settings → "Your details": summary row that opens the sheet.
#[component]
pub fn DetailsSection() -> Element {
    let details = use_details();
    let summary = details
        .get()
        .map_or_else(|| "Loading…".to_owned(), |d| d.summary());
    rsx! {
        Section { title: "Your details",
            Card { padded: false,
                ListRow {
                    title: "Hostel, gender & date of birth",
                    subtitle: summary,
                    leading: IconName::User,
                    onclick: move |_| details.open_editor(),
                }
            }
        }
    }
}
