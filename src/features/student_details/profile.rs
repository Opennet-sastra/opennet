//! Profile screen (`/profile`): avatar, name and the student's details,
//! read from the local store (cache first, no sync on open). The date of
//! birth is write-only: only "Saved" / "Not set" is ever shown.

use dioxus::prelude::*;

use super::model::{residence_label, Gender};
use super::use_details;
use crate::features::auth::use_auth;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::{
    Align, Avatar, AvatarSize, Card, EmptyState, IconName, ListRow, Stack, Text, TextVariant,
};
use crate::ui::theme::Space;

/// One labelled detail row.
#[derive(Clone, PartialEq)]
struct Detail {
    label: &'static str,
    value: String,
    icon: IconName,
}

#[component]
pub fn ProfileScreen() -> Element {
    let auth = use_auth();
    let details = use_details();
    let student = auth.kit().and_then(|k| k.profile().ok().flatten());
    let header = rsx! { TopBar { title: "Profile", back: true } };

    let Some(student) = student else {
        return rsx! {
            Screen { header,
                EmptyState {
                    icon: IconName::User,
                    title: "No profile yet",
                    message: if auth.logged_in() {
                        "Your details appear after the first sync."
                    } else {
                        "Sign in to see your details."
                    },
                }
            }
        };
    };

    let stored = details.get();
    let name = student.name.clone().unwrap_or_else(|| "Student".to_owned());
    let residence = stored
        .as_ref()
        .and_then(|d| d.residence)
        .or(student.residence)
        .map(|r| residence_label(r).to_owned());
    let mut rows = vec![Detail {
        label: "Register number",
        value: student.reg_number.clone(),
        icon: IconName::User,
    }];
    let optional = [
        ("Programme", student.program.clone(), IconName::Book),
        ("School", student.school.clone(), IconName::Building),
        ("Department", student.department.clone(), IconName::Building),
        (
            "Semester",
            student.current_semester.map(|s| s.to_string()),
            IconName::Calendar,
        ),
        ("Residence", residence, IconName::Building),
        (
            "Gender",
            stored
                .as_ref()
                .and_then(|d| d.gender)
                .map(|g: Gender| g.label().to_owned()),
            IconName::Users,
        ),
    ];
    rows.extend(
        optional
            .into_iter()
            .filter_map(|(label, value, icon)| value.map(|value| Detail { label, value, icon })),
    );
    let dob = if stored.as_ref().is_some_and(|d| d.dob_saved) {
        "Saved, never shown"
    } else {
        "Not set"
    };
    rows.push(Detail {
        label: "Date of birth",
        value: dob.to_owned(),
        icon: IconName::Calendar,
    });

    rsx! {
        Screen { header,
            Stack { gap: Space::Md, align: Align::Center,
                Avatar { name: name.clone(), size: AvatarSize::Lg }
                Text { variant: TextVariant::Heading, "{name}" }
            }
            Card { padded: false,
                for d in rows {
                    ListRow {
                        key: "{d.label}",
                        title: d.label,
                        subtitle: d.value,
                        leading: d.icon,
                    }
                }
            }
        }
    }
}
