use dioxus::prelude::*;

use super::super::model::{sections, SectionId};
use super::super::state::{run_action, use_settings_state};
use super::account::AccountSection;
use super::app::AppSection;
use super::appearance::AppearanceSection;
use super::notifications::NotificationsSection;
use super::sign_out::SignOutSection;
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
                    SectionId::Account => rsx! { AccountSection { key: "{spec.title}", spec, state } },
                    SectionId::Notifications => rsx! { NotificationsSection { key: "{spec.title}", spec, state } },
                    SectionId::Appearance => rsx! { AppearanceSection { key: "{spec.title}", spec, state } },
                    SectionId::App => rsx! { AppSection { key: "{spec.title}", spec, state } },
                    SectionId::SignOut => rsx! { SignOutSection { key: "{spec.title}", spec, state } },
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
