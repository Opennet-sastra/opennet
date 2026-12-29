use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::SettingRow;
use crate::features::account::ui::{DeleteAccountRow, GoogleSignOutRow};
use crate::ui::primitives::{Card, Section};

/// Sign out, last: Google (when signed in), then the portal account.
#[component]
pub fn SignOutSection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        Section { title: spec.title,
            Card { padded: false,
                GoogleSignOutRow {}
                for row in spec.rows.iter().copied() {
                    SettingRow { key: "{row.title}", spec: row, state }
                }
                DeleteAccountRow {}
            }
        }
    }
}
