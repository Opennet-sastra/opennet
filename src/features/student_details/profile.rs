//! Profile (`/profile`, also the top of Settings → Account): avatar, name, the
//! student's details and the virtual ID card. Details are read from the local
//! store (cache first, no sync on open). Hostel, gender and date of birth sit
//! in one editable row; the date of birth is write-only: only "DOB saved" /
//! "DOB not set" is ever shown. The ID card is the portal's PDF, saved on the device
//! (`id_card`) so it opens offline.

use dioxus::prelude::*;

use super::id_card;
use super::ui::DetailsRow;
use crate::features::auth::use_auth;
use crate::features::syllabus::ui::viewer::PdfView;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::patterns::{KeyValue, KeyValueList};
use crate::ui::primitives::{
    Align, Avatar, AvatarSize, Banner, Button, ButtonSize, ButtonVariant, Card, EmptyState,
    IconName, Section, Skeleton, Stack, Text, TextVariant,
};
use crate::ui::theme::{Space, Tone};

#[component]
pub fn ProfileScreen() -> Element {
    rsx! {
        Screen { header: rsx! { TopBar { title: "Profile", back: true } },
            ProfileBody {}
        }
    }
}

/// Everything the Profile screen shows, without the screen or top bar, so the
/// Account screen can render it too: avatar, name, details, then the ID card.
/// Under the details is `DetailsRow`: hostel, gender and date of birth, which opens
/// their editor.
#[component]
pub fn ProfileBody() -> Element {
    let auth = use_auth();
    let student = auth.kit().and_then(|k| k.profile().ok().flatten());

    let Some(student) = student else {
        return rsx! {
            EmptyState {
                icon: IconName::User,
                title: "No profile yet",
                message: if auth.logged_in() {
                    "Your details appear after the first sync."
                } else {
                    "Sign in to see your details."
                },
            }
        };
    };

    let name = student.name.clone().unwrap_or_else(|| "Student".to_owned());
    rsx! {
        ProfileDetails { name, details: detail_items(&student) }
        Card { padded: false, DetailsRow {} }
        IdCardSection {}
    }
}

/// The portal's details, leaving out what it doesn't have. A long press
/// copies the register number.
fn detail_items(student: &sastrakit::Student) -> Vec<KeyValue> {
    let item = |label: &str, value: String, copyable| KeyValue {
        label: label.to_owned(),
        value,
        tone: Tone::Neutral,
        copyable,
    };
    let optional = [
        ("Programme", student.program.clone()),
        ("School", student.school.clone()),
        ("Department", student.department.clone()),
        ("Semester", student.current_semester.map(|s| s.to_string())),
    ];
    std::iter::once(item("Register number", student.reg_number.clone(), true))
        .chain(
            optional
                .into_iter()
                .filter_map(|(label, value)| value.map(|v| item(label, v, false))),
        )
        .collect()
}

/// Avatar and name over the label / value list.
#[component]
pub(crate) fn ProfileDetails(name: String, details: Vec<KeyValue>) -> Element {
    rsx! {
        Stack { gap: Space::Sm, align: Align::Center,
            Avatar { name: name.clone(), size: AvatarSize::Lg }
            div { style: "text-align:center;max-width:100%",
                Text { variant: TextVariant::Title, "{name}" }
            }
        }
        KeyValueList { items: details }
    }
}

/// "Saved on this device · updated today" / "· updated 12 days ago".
fn saved_caption(saved_at: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0));
    let when = match now.saturating_sub(saved_at) / 86_400 {
        i64::MIN..=0 => "today".to_owned(),
        1 => "yesterday".to_owned(),
        n => format!("{n} days ago"),
    };
    format!("Saved on this device \u{b7} updated {when}")
}

/// The virtual ID card: downloaded the first time, then shown from the
/// device; "Refresh" downloads it again. A failed refresh keeps the saved
/// card and says why above it.
#[component]
fn IdCardSection() -> Element {
    let auth = use_auth();
    let mut saved = use_signal(|| auth.kit().and_then(|k| id_card::saved(&k)));
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let mut download = move || {
        let Some(kit) = auth.kit() else {
            error.set(Some("Sign in to the portal to get your ID card.".into()));
            return;
        };
        if *busy.peek() {
            return;
        }
        busy.set(true);
        error.set(None);
        spawn(async move {
            match id_card::download(&kit).await {
                Ok(_) => saved.set(id_card::saved(&kit)),
                Err(e) => error.set(Some(e)),
            }
            busy.set(false);
        });
    };
    use_hook(move || {
        if saved.peek().is_none() && auth.logged_in() {
            download();
        }
    });

    let refresh = saved().is_some().then(|| {
        rsx! {
            Button {
                label: if busy() { "Refreshing\u{2026}" } else { "Refresh" },
                icon: IconName::Refresh,
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                loading: busy(),
                onclick: move |_| download(),
            }
        }
    });
    let body = match (saved(), error()) {
        (Some((path, at)), err) => {
            // Keyed by the save time: a refreshed card is drawn again.
            let pdf = rsx! {
                PdfView { key: "{at}", path: path.to_string_lossy().into_owned(), info: saved_caption(at) }
            };
            rsx! {
                if let Some(e) = err {
                    Banner { tone: Tone::Warning, message: format!("Couldn't refresh: {e}") }
                }
                {pdf}
            }
        }
        (None, _) if busy() => rsx! {
            Card {
                Stack { gap: Space::Sm,
                    Text { muted: true, "Downloading your ID card\u{2026}" }
                    Skeleton { height: 120, lines: 1 }
                }
            }
        },
        (None, err) => rsx! {
            EmptyState {
                icon: IconName::User,
                title: "No ID card yet",
                message: err.unwrap_or_else(|| "Download your virtual ID card from the portal to keep it on this device.".into()),
                tone: Tone::Neutral,
                action_label: "Download",
                on_action: move |()| download(),
            }
        },
    };

    rsx! {
        Section { title: "Virtual ID card", action: refresh,
            {body}
        }
    }
}
