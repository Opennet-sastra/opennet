use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::GenericSection;

/// Data & storage: cache size Info row + Clear cache Action row.
#[component]
pub fn DataStorageSection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        GenericSection { spec, state }
    }
}
