use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::GenericSection;

/// About: app version Info row, About / Licenses Nav rows.
#[component]
pub fn AboutSection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        GenericSection { spec, state }
    }
}
