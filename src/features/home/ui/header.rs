//! Header: refresh button, notification bell with unread badge, menu button.

use dioxus::prelude::*;

/// Top bar actions. Badge shows "9+" above 9.
#[component]
pub fn HomeHeader(
    unread: ReadSignal<u32>,
    refreshing: ReadSignal<bool>,
    on_refresh: EventHandler<()>,
    on_notifications: EventHandler<()>,
    on_menu: EventHandler<()>,
) -> Element {
    todo!()
}
