use dioxus::prelude::*;

use super::super::model::SectionSpec;
use super::super::state::SettingsState;
use super::row::GenericSection;

/// Notifications: generic Toggle rows (e.g. class reminders).
#[component]
pub fn NotificationsSection(spec: SectionSpec, state: SettingsState) -> Element {
    rsx! {
        GenericSection { spec, state }
    }
}
