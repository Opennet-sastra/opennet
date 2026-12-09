use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::GenericSection;

/// Privacy: generic Toggle rows (e.g. show me on the campus map).
#[component]
pub fn PrivacySection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        GenericSection { spec, state }
    }
}
