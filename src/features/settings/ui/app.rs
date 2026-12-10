use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::SettingRow;
use crate::features::app_update::UpdatesRows;
use crate::ui::primitives::{Card, IconName, ListRow, Section};

/// App: update rows, then the spec's developer rows (sync status,
/// notification tests) folded behind "Developer tools".
#[component]
pub fn AppSection(spec: SectionSpec, state: SettingsState) -> Element {
    let mut developer = use_signal(|| false);
    rsx! {
        Section { title: spec.title,
            Card { padded: false,
                UpdatesRows {}
                ListRow {
                    title: "Developer tools",
                    subtitle: "Sync status and notification tests",
                    leading: IconName::Settings,
                    value: if developer() { "Hide" } else { "Show" },
                    chevron: false,
                    onclick: move |_| developer.toggle(),
                }
                if developer() {
                    for row in spec.rows.iter().copied() {
                        SettingRow { key: "{row.title}", spec: row, state }
                    }
                }
            }
        }
    }
}
