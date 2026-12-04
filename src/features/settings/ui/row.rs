use dioxus::prelude::*;

use super::super::model::{InfoKey, NavTarget, RowKind, RowSpec, SectionSpec};
use super::super::service::{app_version, format_bytes};
use super::super::state::{request_action, set_toggle, SettingsState};
use crate::ui::layout::Route;
use crate::ui::primitives::{Card, ListRow, Section, Switch};

fn route_for(target: NavTarget) -> Route {
    match target {
        NavTarget::Profile => Route::Profile {},
        NavTarget::SyncStatus => Route::SyncStatus {},
        // No screens for these yet; Settings itself is the closest anchor.
        NavTarget::About | NavTarget::Licenses => Route::Settings {},
    }
}

fn info_value(state: SettingsState, key: InfoKey) -> String {
    match key {
        InfoKey::AppVersion => app_version().to_owned(),
        InfoKey::BuiltOn => "sastrakit".to_owned(),
        InfoKey::CacheSize => (state.cache_bytes)().map_or_else(|| "-".to_owned(), format_bytes),
    }
}

/// Titled section whose rows are all generic (`SettingRow`).
#[component]
pub fn GenericSection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        Section { title: spec.title,
            Card { padded: false,
                for row in spec.rows.iter().copied() {
                    SettingRow { key: "{row.title}", spec: row, state }
                }
            }
        }
    }
}

/// Generic row: maps `RowKind` to `ListRow` (chevron / `Switch` trailing /
/// value text / onclick). `Custom` rows are rendered by their section instead.
#[component]
pub fn SettingRow(spec: RowSpec, state: SettingsState) -> Element {
    let title = spec.title.to_owned();
    let subtitle = spec.subtitle.map(str::to_owned);
    let leading = spec.icon;
    let busy = (state.busy)().is_some();
    match spec.kind {
        RowKind::Custom => rsx! {},
        RowKind::Nav(target) => rsx! {
            ListRow {
                title,
                subtitle,
                leading,
                onclick: move |_| {
                    navigator().push(route_for(target));
                },
            }
        },
        RowKind::Action(action) => rsx! {
            ListRow {
                title,
                subtitle,
                leading,
                disabled: busy,
                onclick: move |_| request_action(state, action),
            }
        },
        RowKind::Info(key) => rsx! {
            ListRow {
                title,
                subtitle,
                leading,
                value: info_value(state, key),
            }
        },
        RowKind::Toggle(key) => {
            let checked = (state.prefs)().get(key);
            let label = spec.title.to_owned();
            rsx! {
                ListRow {
                    title,
                    subtitle,
                    leading,
                    trailing: rsx! {
                        Switch {
                            checked,
                            label,
                            onchange: move |v| set_toggle(state, key, v),
                        }
                    },
                }
            }
        }
    }
}
