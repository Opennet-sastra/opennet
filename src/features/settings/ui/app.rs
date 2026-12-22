use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::SettingRow;
use crate::features::app_update::UpdatesRows;
use crate::features::campus_map::ui::sim_sheet::{set_simulator_enabled, simulator_enabled};
use crate::features::campus_map::{live, presence_server};
use crate::ui::primitives::{Card, IconName, ListRow, Section, Switch, TextField};

/// App: update rows, then the spec's developer rows (sync status,
/// notification tests) and the map's location-simulator switch, folded
/// behind "Developer tools". Developer tools exist only in dev and debug
/// builds (`core::channel`), never in the official app.
#[component]
pub fn AppSection(spec: SectionSpec, state: SettingsState) -> Element {
    let mut developer = use_signal(|| false);
    let mut simulator = use_signal(simulator_enabled);
    let mut samples = use_signal(crate::background::widget_samples_enabled);
    let mut live_url = use_signal(live::saved_text);
    let mut presence_url = use_signal(presence_server::saved_text);
    rsx! {
        Section { title: spec.title,
            Card { padded: false,
                UpdatesRows {}
                if crate::core::channel::DEVELOPER_TOOLS {
                ListRow {
                    title: "Developer tools",
                    subtitle: "Sync status, notification tests, location simulator, widget samples",
                    leading: IconName::Settings,
                    value: if developer() { "Hide" } else { "Show" },
                    chevron: false,
                    onclick: move |_| developer.toggle(),
                }
                if developer() {
                    for row in spec.rows.iter().copied() {
                        SettingRow { key: "{row.title}", spec: row, state }
                    }
                    ListRow {
                        title: "Location simulator on the map",
                        subtitle: "Teleport, walk routes, share a test position with friends",
                        leading: IconName::Map,
                        chevron: false,
                        trailing: rsx! {
                            Switch {
                                checked: simulator(),
                                label: "Location simulator on the map",
                                onchange: move |on: bool| {
                                    simulator.set(on);
                                    set_simulator_enabled(on);
                                },
                            }
                        },
                    }
                    ListRow {
                        title: "Sample data in home widgets",
                        subtitle: "Made-up attendance, classes and menu, to try the widgets",
                        leading: IconName::Grid,
                        chevron: false,
                        trailing: rsx! {
                            Switch {
                                checked: samples(),
                                label: "Sample data in home widgets",
                                onchange: move |on: bool| {
                                    samples.set(on);
                                    crate::background::set_widget_samples_enabled(on);
                                },
                            }
                        },
                    }
                }
                }
            }
            if crate::core::channel::DEVELOPER_TOOLS && developer() {
                Card {
                    TextField {
                        label: "Live map URL",
                        placeholder: "https://…",
                        value: live_url(),
                        error: (!live_url().trim().is_empty() && live::normalize(&live_url()).is_none())
                            .then(|| "Must start with https://".to_string()),
                        helper: "The Map tab loads map.js and campus.geojson from here instead of the built-in map, so map changes show without a new build. Leave empty to use the built-in map.",
                        oninput: move |v: String| {
                            live::set_url(&v);
                            live_url.set(v);
                        },
                    }
                    TextField {
                        label: "Presence server URL",
                        value: presence_url(),
                        placeholder: presence_server::built_in().unwrap_or_else(|| "https://…".to_string()),
                        error: (!presence_url().trim().is_empty()
                            && !presence_url().trim().eq_ignore_ascii_case("off")
                            && live::normalize(&presence_url()).is_none())
                            .then(|| "Must start with https://, or be off".to_string()),
                        helper: if presence_server::built_in().is_some() {
                            "Experiment: friends' places on the map go through the MongoDB presence service shown above (built into this build). Type off to use Supabase, or another URL. Friends must use the same server to see each other."
                        } else {
                            "Experiment: friends' places on the map go through this MongoDB presence service instead of Supabase. Friends must use it too to see each other. Leave empty to use Supabase."
                        },
                        oninput: move |v: String| {
                            presence_server::set_url(&v);
                            presence_url.set(v);
                        },
                    }
                }
            }
        }
    }
}
