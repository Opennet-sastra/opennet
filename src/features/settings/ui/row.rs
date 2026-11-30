use dioxus::prelude::*;

use super::super::model::RowSpec;
use super::super::state::SettingsState;

/// Generic row: maps `RowKind` to `ListRow` (chevron / `Switch` trailing /
/// value text / onclick). `Custom` rows are rendered by their section instead.
#[component]
pub fn SettingRow(spec: RowSpec, state: SettingsState) -> Element {
    todo!()
}
