use dioxus::prelude::*;

use super::super::model::{NavTarget, RowKind, SectionSpec};
use super::super::state::SettingsState;
use super::row::SettingRow;
use crate::features::account::ui::GoogleAccountRow;
use crate::features::auth::use_auth;
use crate::features::student_details::ui::DetailsRow;
use crate::ui::layout::Route;
use crate::ui::primitives::{Card, ListRow, Section};

/// Account: profile summary (name, reg no) → Profile, your details (hostel,
/// gender, date of birth), and the Google account used for friends.
#[component]
pub fn AccountSection(spec: SectionSpec, state: SettingsState) -> Element {
    let auth = use_auth();
    let summary = auth
        .kit()
        .and_then(|k| k.profile().ok().flatten())
        .map(|s| {
            let name = s.name.unwrap_or_else(|| "Student".to_owned());
            format!("{name} · {}", s.reg_number)
        });
    rsx! {
        Section { title: spec.title,
            Card { padded: false,
                for row in spec.rows.iter().copied() {
                    if row.kind == RowKind::Nav(NavTarget::Profile) {
                        ListRow {
                            key: "{row.title}",
                            title: row.title,
                            subtitle: summary.clone().or_else(|| row.subtitle.map(str::to_owned)),
                            leading: row.icon,
                            onclick: move |_| {
                                navigator().push(Route::Profile {});
                            },
                        }
                    } else {
                        SettingRow { key: "{row.title}", spec: row, state }
                    }
                }
                DetailsRow {}
                GoogleAccountRow {}
            }
        }
    }
}
