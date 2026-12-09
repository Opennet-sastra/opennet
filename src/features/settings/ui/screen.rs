use dioxus::prelude::*;

use super::super::model::{sections, SectionId};
use super::super::state::{run_action, use_settings_state};
use super::about::AboutSection;
use super::account::AccountSection;
use super::appearance::AppearanceSection;
use super::data_storage::DataStorageSection;
use super::notifications::NotificationsSection;
use super::privacy::PrivacySection;
use super::row::GenericSection;
use crate::features::account::ui::GoogleAccountSection;
use crate::features::student_details::ui::DetailsSection;
use crate::ui::layout::{Screen, TopBar};
use crate::ui::primitives::ConfirmDialog;

/// `Screen` + `TopBar("Settings")`; renders each `SectionSpec` by `SectionId`
/// dispatch, plus one shared `ConfirmDialog` bound to `pending_confirm`.
#[component]
pub fn SettingsScreen() -> Element {
    let state = use_settings_state();
    let pending = (state.pending_confirm)();
    let busy = (state.busy)().is_some();
    let (title, message, confirm_label) = pending.map_or(("", "", ""), |a| a.confirm_text());
    rsx! {
        Screen {
            header: rsx! { TopBar { title: "Settings", back: true } },
            for spec in sections().iter().copied() {
                match spec.id {
                    SectionId::Appearance => rsx! {
                        AppearanceSection { key: "{spec.title}", spec, state }
                        // Existing sections with their own state, shown after Appearance.
                        GoogleAccountSection {}
                        DetailsSection {}
                        crate::features::app_update::UpdatesSection {}
                    },
                    SectionId::Account => rsx! { AccountSection { key: "{spec.title}", spec, state } },
                    SectionId::Notifications => rsx! { NotificationsSection { key: "{spec.title}", spec, state } },
                    SectionId::Privacy => rsx! { PrivacySection { key: "{spec.title}", spec, state } },
                    SectionId::Data => rsx! { DataStorageSection { key: "{spec.title}", spec, state } },
                    SectionId::Developer => rsx! { GenericSection { key: "{spec.title}", spec, state } },
                    SectionId::About => rsx! { AboutSection { key: "{spec.title}", spec, state } },
                }
            }
        }
        ConfirmDialog {
            open: pending.is_some(),
            title,
            message,
            confirm_label,
            destructive: pending.is_some_and(|a| a.is_destructive()),
            busy,
            on_cancel: move |()| {
                let mut p = state.pending_confirm;
                p.set(None);
            },
            on_confirm: move |()| {
                if let Some(action) = (state.pending_confirm)() {
                    spawn(run_action(state, action));
                }
            },
        }
    }
}
