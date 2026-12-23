use dioxus::prelude::*;

use super::super::state::{run_action, SettingsState};
use crate::ui::primitives::ConfirmDialog;

/// The `ConfirmDialog` bound to `state.pending_confirm`. Render it once on
/// every screen whose rows can request a confirmed action.
#[component]
pub fn ConfirmHost(state: SettingsState) -> Element {
    let pending = (state.pending_confirm)();
    let busy = (state.busy)().is_some();
    let (title, message, confirm_label) = pending.map_or(("", "", ""), |a| a.confirm_text());
    rsx! {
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
